// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1418 (0.15-2B)** — handle đồng bộ xuyên luồng cho `std/sync` MVP.
//!
//! Chỉ dùng `std::sync::{Arc, Mutex, Condvar}` + atomic; **0 `unsafe`**, không `Value` bên
//! trong nên `Send + Sync` thật (gửi được qua `SendValue::Sync` sang worker). Khoá mutex
//! **không poison** (recover `into_inner`) và phát hiện tái nhập cùng thread thay vì treo.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicI64};
use std::sync::{Condvar, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

/// Handle đồng bộ chia sẻ qua `Arc<SyncHandle>` (`Value::Sync`).
#[derive(Debug)]
pub enum SyncHandle {
    /// `AtomicInt` — số nguyên 64-bit có dấu, wrap hai bù theo atomic.
    AtomicInt(AtomicI64),
    /// `AtomicBool`.
    AtomicBool(AtomicBool),
    /// `Mutex` rỗng closure-scoped.
    Mutex(SyncMutex),
    /// `RwLock` closure-scoped (nhiều reader khác thread hoặc một writer).
    RwLock(SyncRwLock),
    /// `Once` closure-scoped.
    Once(SyncOnce),
    /// `WaitGroup` với `wait(timeout_ms)` không chặn vô hạn.
    WaitGroup(SyncWaitGroup),
    /// `Semaphore` closure-scoped RAII, timeout không treo vô hạn, không tái nhập cùng thread.
    Semaphore(SyncSemaphore),
}

impl SyncHandle {
    /// Tên hiển thị ngắn cho `Show`/chẩn đoán.
    pub fn ten(&self) -> &'static str {
        match self {
            Self::AtomicInt(_) => "atomic_int",
            Self::AtomicBool(_) => "atomic_bool",
            Self::Mutex(_) => "mutex",
            Self::RwLock(_) => "rwlock",
            Self::Once(_) => "once",
            Self::WaitGroup(_) => "waitgroup",
            Self::Semaphore(_) => "semaphore",
        }
    }
    pub fn atomic_int(&self) -> Option<&AtomicI64> {
        match self {
            Self::AtomicInt(a) => Some(a),
            _ => None,
        }
    }
    pub fn atomic_bool(&self) -> Option<&AtomicBool> {
        match self {
            Self::AtomicBool(a) => Some(a),
            _ => None,
        }
    }
    pub fn mutex(&self) -> Option<&SyncMutex> {
        match self {
            Self::Mutex(m) => Some(m),
            _ => None,
        }
    }
    pub fn rwlock(&self) -> Option<&SyncRwLock> {
        match self {
            Self::RwLock(r) => Some(r),
            _ => None,
        }
    }
    pub fn once(&self) -> Option<&SyncOnce> {
        match self {
            Self::Once(o) => Some(o),
            _ => None,
        }
    }
    pub fn waitgroup(&self) -> Option<&SyncWaitGroup> {
        match self {
            Self::WaitGroup(w) => Some(w),
            _ => None,
        }
    }
    pub fn semaphore(&self) -> Option<&SyncSemaphore> {
        match self {
            Self::Semaphore(s) => Some(s),
            _ => None,
        }
    }
}

/// Mutex không poison, phát hiện tái nhập cùng thread.
#[derive(Debug)]
pub struct SyncMutex {
    owner: Mutex<Option<ThreadId>>,
    cv: Condvar,
}

/// Lỗi khoá mutex (tái nhập cùng thread).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncLockReentrant;

/// RAII guard: `Drop` luôn nhả khoá (kể cả khi callback trap).
pub struct SyncMutexGuard<'a> {
    m: &'a SyncMutex,
}

impl SyncMutex {
    pub fn new() -> Self {
        Self {
            owner: Mutex::new(None),
            cv: Condvar::new(),
        }
    }

    /// Khoá; thread khác chờ Condvar, cùng thread hiện giữ khoá ⇒ `Err(Reentrant)`.
    pub fn lock(&self) -> Result<SyncMutexGuard<'_>, SyncLockReentrant> {
        let me = std::thread::current().id();
        let mut g = self.owner.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            match *g {
                None => {
                    *g = Some(me);
                    return Ok(SyncMutexGuard { m: self });
                }
                Some(o) if o == me => return Err(SyncLockReentrant),
                Some(_) => {
                    g = self.cv.wait(g).unwrap_or_else(|e| e.into_inner());
                }
            }
        }
    }
}

/// RwLock không poison, phát hiện tái nhập cùng thread (kể cả read→read).
#[derive(Debug)]
pub struct SyncRwLock {
    state: Mutex<RwState>,
    cv: Condvar,
}

#[derive(Debug)]
struct RwState {
    readers: HashSet<ThreadId>,
    writer: Option<ThreadId>,
}

/// RAII guard đọc/ghi của [`SyncRwLock`].
pub struct SyncRwLockGuard<'a> {
    m: &'a SyncRwLock,
    write: bool,
}

impl SyncRwLock {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(RwState {
                readers: HashSet::new(),
                writer: None,
            }),
            cv: Condvar::new(),
        }
    }

    /// Khoá đọc; cùng thread đang giữ read/write ⇒ `Err(Reentrant)`.
    pub fn read(&self) -> Result<SyncRwLockGuard<'_>, SyncLockReentrant> {
        let me = std::thread::current().id();
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if g.writer == Some(me) || g.readers.contains(&me) {
                return Err(SyncLockReentrant);
            }
            if g.writer.is_none() {
                g.readers.insert(me);
                return Ok(SyncRwLockGuard {
                    m: self,
                    write: false,
                });
            }
            g = self.cv.wait(g).unwrap_or_else(|e| e.into_inner());
        }
    }

    /// Khoá ghi; cùng thread đang giữ read/write ⇒ `Err(Reentrant)`.
    pub fn write(&self) -> Result<SyncRwLockGuard<'_>, SyncLockReentrant> {
        let me = std::thread::current().id();
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if g.writer == Some(me) || g.readers.contains(&me) {
                return Err(SyncLockReentrant);
            }
            if g.writer.is_none() && g.readers.is_empty() {
                g.writer = Some(me);
                return Ok(SyncRwLockGuard {
                    m: self,
                    write: true,
                });
            }
            g = self.cv.wait(g).unwrap_or_else(|e| e.into_inner());
        }
    }
}

impl Default for SyncRwLock {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SyncRwLockGuard<'_> {
    fn drop(&mut self) {
        let me = std::thread::current().id();
        let mut g = self.m.state.lock().unwrap_or_else(|e| e.into_inner());
        if self.write {
            if g.writer == Some(me) {
                g.writer = None;
            }
        } else {
            g.readers.remove(&me);
        }
        self.m.cv.notify_all();
    }
}

/// `Once` không poison: chạy closure một lần; lỗi/trap reset về Idle để lần sau thử lại.
#[derive(Debug)]
pub struct SyncOnce {
    state: Mutex<OncePhase>,
    cv: Condvar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OncePhase {
    Idle,
    Running(ThreadId),
    Done,
}

/// Guard của lần chạy `Once`: quên `commit` (lỗi/trap) sẽ reset về Idle khi Drop.
pub struct SyncOnceGuard<'a> {
    once: &'a SyncOnce,
    me: ThreadId,
    committed: bool,
}

impl SyncOnce {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(OncePhase::Idle),
            cv: Condvar::new(),
        }
    }

    /// `Ok(Some(guard))` nếu thread này là người chạy closure; `Ok(None)` nếu đã Done;
    /// `Err(Reentrant)` nếu chính thread đang chạy closure (gọi `once_with` lồng nhau).
    pub fn enter(&self) -> Result<Option<SyncOnceGuard<'_>>, SyncLockReentrant> {
        let me = std::thread::current().id();
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let phase = *g;
            match phase {
                OncePhase::Done => return Ok(None),
                OncePhase::Running(o) if o == me => return Err(SyncLockReentrant),
                OncePhase::Running(_) => {
                    g = self.cv.wait(g).unwrap_or_else(|e| e.into_inner());
                }
                OncePhase::Idle => {
                    *g = OncePhase::Running(me);
                    return Ok(Some(SyncOnceGuard {
                        once: self,
                        me,
                        committed: false,
                    }));
                }
            }
        }
    }
}

impl Drop for SyncOnceGuard<'_> {
    fn drop(&mut self) {
        let mut g = self.once.state.lock().unwrap_or_else(|e| e.into_inner());
        if self.committed {
            *g = OncePhase::Done;
        } else if *g == OncePhase::Running(self.me) {
            *g = OncePhase::Idle;
        }
        self.once.cv.notify_all();
    }
}

impl SyncOnceGuard<'_> {
    /// Đánh dấu closure đã chạy xong thành công; Drop sẽ đặt `Done`.
    pub fn commit(&mut self) {
        self.committed = true;
    }
}

/// `WaitGroup` không poison: `add(n)`/`done()` trả số đếm mới (Err khi âm/tràn/underflow),
/// `wait(timeout_ms)` trả `true` khi về 0, `false` khi hết hạn (không treo vô hạn).
#[derive(Debug)]
pub struct SyncWaitGroup {
    count: Mutex<usize>,
    cv: Condvar,
}

impl SyncWaitGroup {
    pub fn new() -> Self {
        Self {
            count: Mutex::new(0),
            cv: Condvar::new(),
        }
    }

    pub fn add(&self, n: i64) -> Option<usize> {
        if n < 0 {
            return None;
        }
        let n = usize::try_from(n).ok()?;
        let mut g = self.count.lock().unwrap_or_else(|e| e.into_inner());
        *g = g.checked_add(n)?;
        let moi = *g;
        if moi == 0 {
            self.cv.notify_all();
        }
        Some(moi)
    }

    pub fn done(&self) -> Option<usize> {
        let mut g = self.count.lock().unwrap_or_else(|e| e.into_inner());
        if *g == 0 {
            return None;
        }
        *g -= 1;
        let moi = *g;
        if moi == 0 {
            self.cv.notify_all();
        }
        Some(moi)
    }

    pub fn wait(&self, timeout_ms: u64) -> bool {
        let mut g = self.count.lock().unwrap_or_else(|e| e.into_inner());
        if *g == 0 {
            return true;
        }
        if timeout_ms == 0 {
            return false;
        }
        let han = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            let Some(con) = han.checked_duration_since(Instant::now()) else {
                return *g == 0;
            };
            if con.is_zero() {
                return *g == 0;
            }
            let (g2, kq) = self
                .cv
                .wait_timeout(g, con)
                .unwrap_or_else(|e| e.into_inner());
            g = g2;
            if *g == 0 {
                return true;
            }
            if kq.timed_out() {
                return false;
            }
        }
    }
}

/// `Semaphore` không poison: `available` permits hiện có; `acquire(timeout_ms)` lấy 1 permit
/// (RAII guard nhả khi drop kể cả trap), tái nhập cùng thread trên cùng semaphore ⇒ `Reentrant`
/// (không treo), hết hạn ⇒ `Timeout` (không treo vô hạn).
#[derive(Debug)]
pub struct SyncSemaphore {
    state: Mutex<SemState>,
    cv: Condvar,
}

#[derive(Debug)]
struct SemState {
    available: usize,
    holders: HashSet<ThreadId>,
}

/// Lỗi lấy permit của [`SyncSemaphore`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncSemaphoreError {
    Reentrant,
    Timeout,
}

/// RAII guard: `Drop` luôn trả permit (kể cả callback trap/trả `Err`).
pub struct SyncSemaphoreGuard<'a> {
    s: &'a SyncSemaphore,
}

impl SyncSemaphore {
    pub fn new(permits: usize) -> Self {
        Self {
            state: Mutex::new(SemState {
                available: permits,
                holders: HashSet::new(),
            }),
            cv: Condvar::new(),
        }
    }

    /// Số permit còn trống (không gồm permit đang giữ).
    pub fn available(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .available
    }

    /// Lấy 1 permit trong tối đa `timeout_ms` (0 = thử ngay). Cùng thread đã giữ permit của
    /// semaphore này ⇒ `Reentrant` (kể cả còn permit trống) để tránh treo.
    pub fn acquire(&self, timeout_ms: u64) -> Result<SyncSemaphoreGuard<'_>, SyncSemaphoreError> {
        let me = std::thread::current().id();
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if g.holders.contains(&me) {
            return Err(SyncSemaphoreError::Reentrant);
        }
        if g.available > 0 {
            g.available -= 1;
            g.holders.insert(me);
            return Ok(SyncSemaphoreGuard { s: self });
        }
        if timeout_ms == 0 {
            return Err(SyncSemaphoreError::Timeout);
        }
        let bat_dau = Instant::now();
        let tong = Duration::from_millis(timeout_ms);
        let mut con = tong;
        loop {
            let (g2, kq) = self
                .cv
                .wait_timeout(g, con)
                .unwrap_or_else(|e| e.into_inner());
            g = g2;
            if g.available > 0 {
                g.available -= 1;
                g.holders.insert(me);
                return Ok(SyncSemaphoreGuard { s: self });
            }
            if kq.timed_out() {
                return Err(SyncSemaphoreError::Timeout);
            }
            let con_lai = tong.saturating_sub(bat_dau.elapsed());
            if con_lai.is_zero() {
                return Err(SyncSemaphoreError::Timeout);
            }
            con = con_lai;
        }
    }
}

impl Default for SyncSemaphore {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Drop for SyncSemaphoreGuard<'_> {
    fn drop(&mut self) {
        let me = std::thread::current().id();
        let mut g = self.s.state.lock().unwrap_or_else(|e| e.into_inner());
        if g.holders.remove(&me) {
            g.available = g.available.saturating_add(1);
        }
        self.s.cv.notify_one();
    }
}

impl Default for SyncWaitGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for SyncOnce {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for SyncMutex {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SyncMutexGuard<'_> {
    fn drop(&mut self) {
        let mut g = self.m.owner.lock().unwrap_or_else(|e| e.into_inner());
        *g = None;
        self.m.cv.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;
    use std::sync::Arc;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn sync_handle_send_sync_va_atomic() {
        assert_send_sync::<SyncHandle>();
        assert_send_sync::<Arc<SyncHandle>>();
        let h = Arc::new(SyncHandle::AtomicInt(AtomicI64::new(5)));
        assert_eq!(
            h.atomic_int()
                .expect("atomic")
                .fetch_add(2, Ordering::SeqCst),
            5
        );
        assert_eq!(h.atomic_int().expect("atomic").load(Ordering::SeqCst), 7);
        let b = SyncHandle::AtomicBool(AtomicBool::new(false));
        assert!(b.atomic_bool().is_some());
        assert_eq!(b.ten(), "atomic_bool");
    }

    #[test]
    fn send_value_sync_giu_danh_tinh_arc() {
        let h = Arc::new(SyncHandle::AtomicInt(AtomicI64::new(1)));
        let sv = crate::value::SendValue::Sync(Arc::clone(&h));
        match sv.to_value() {
            crate::value::Value::Sync(h2) => assert!(Arc::ptr_eq(&h, &h2)),
            other => panic!("phải là Sync, được {}", other.show()),
        }
    }

    #[test]
    fn waitgroup_dem_va_timeout() {
        let w = SyncWaitGroup::new();
        assert_eq!(w.add(2), Some(2));
        assert_eq!(w.add(-1), None);
        assert!(!w.wait(0));
        assert_eq!(w.done(), Some(1));
        assert_eq!(w.done(), Some(0));
        assert!(w.wait(0));
        assert_eq!(w.done(), None);
        assert_eq!(w.add(1), Some(1));
        assert!(!w.wait(5));
        assert_eq!(w.done(), Some(0));
        assert!(w.wait(5));
    }

    #[test]
    fn semaphore_permits_timeout_va_tai_nhap() {
        let s = SyncSemaphore::new(2);
        assert_eq!(s.available(), 2);
        {
            let _g = s.acquire(0).expect("permit 1");
            assert_eq!(s.available(), 1);
            assert_eq!(
                s.acquire(0).err(),
                Some(SyncSemaphoreError::Reentrant),
                "tái nhập cùng thread kể cả còn permit trống"
            );
        }
        assert_eq!(s.available(), 2);
        let khong = SyncSemaphore::new(0);
        assert_eq!(khong.acquire(0).err(), Some(SyncSemaphoreError::Timeout));
        assert_eq!(khong.acquire(5).err(), Some(SyncSemaphoreError::Timeout));
        let shared = Arc::new(SyncSemaphore::new(1));
        let g = shared.acquire(0).expect("permit chính");
        let s2 = Arc::clone(&shared);
        let h = std::thread::spawn(move || s2.acquire(5).err());
        assert_eq!(h.join().expect("join"), Some(SyncSemaphoreError::Timeout));
        let s3 = Arc::clone(&shared);
        let h2 = std::thread::spawn(move || {
            let g = s3.acquire(1000).expect("permit sau khi nhả");
            drop(g);
            s3.available()
        });
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(shared.available(), 0);
        drop(g);
        assert_eq!(h2.join().expect("join 2"), 1);
        assert_eq!(shared.available(), 1);
    }

    #[test]
    fn mutex_khoa_nha_va_tai_nhap() {
        let m = SyncMutex::new();
        {
            let _g = m.lock().expect("khoá");
            assert_eq!(m.lock().err(), Some(SyncLockReentrant));
        }
        let _g = m.lock().expect("nhả rồi khoá lại");
    }

    #[test]
    fn rwlock_read_write_va_tai_nhap() {
        let r = SyncRwLock::new();
        {
            let _rd = r.read().expect("read");
            assert_eq!(r.read().err(), Some(SyncLockReentrant));
            assert_eq!(r.write().err(), Some(SyncLockReentrant));
        }
        {
            let _wr = r.write().expect("write");
            assert_eq!(r.read().err(), Some(SyncLockReentrant));
            assert_eq!(r.write().err(), Some(SyncLockReentrant));
        }
        let _rd = r.read().expect("read sau write");
    }

    #[test]
    fn once_chay_mot_lan_reset_khi_loi() {
        let o = SyncOnce::new();
        {
            let g = o.enter().expect("idle").expect("first");
            assert_eq!(o.enter().err(), Some(SyncLockReentrant));
            drop(g); // không commit ⇒ reset Idle
        }
        {
            let mut g = o.enter().expect("idle lại").expect("first2");
            g.commit();
        }
        assert!(o.enter().expect("done").is_none());
    }

    #[test]
    fn mutex_xuyen_thread_khong_deadlock() {
        let m = Arc::new(SyncMutex::new());
        let m2 = Arc::clone(&m);
        let (tx, rx) = std::sync::mpsc::channel();
        let t = std::thread::spawn(move || {
            let _g = m2.lock().expect("thread con");
            tx.send(()).expect("báo đã khoá");
            std::thread::sleep(std::time::Duration::from_millis(10));
        });
        rx.recv().expect("chờ con khoá");
        // Con đang giữ khoá ⇒ main chờ Condvar tới khi guard con Drop nhả.
        let _g = m.lock().expect("main chờ");
        drop(_g);
        t.join().expect("join");
    }
}
