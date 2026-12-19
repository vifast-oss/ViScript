// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1418 (0.15-2B)** — handle đồng bộ xuyên luồng cho `std/sync` MVP.
//!
//! Chỉ dùng `std::sync::{Arc, Mutex, Condvar}` + atomic; **0 `unsafe`**, không `Value` bên
//! trong nên `Send + Sync` thật (gửi được qua `SendValue::Sync` sang worker). Khoá mutex
//! **không poison** (recover `into_inner`) và phát hiện tái nhập cùng thread thay vì treo.

use std::sync::atomic::{AtomicBool, AtomicI64};
use std::sync::{Condvar, Mutex};
use std::thread::ThreadId;

/// Handle đồng bộ chia sẻ qua `Arc<SyncHandle>` (`Value::Sync`).
#[derive(Debug)]
pub enum SyncHandle {
    /// `AtomicInt` — số nguyên 64-bit có dấu, wrap hai bù theo atomic.
    AtomicInt(AtomicI64),
    /// `AtomicBool`.
    AtomicBool(AtomicBool),
    /// `Mutex` rỗng closure-scoped.
    Mutex(SyncMutex),
}

impl SyncHandle {
    /// Tên hiển thị ngắn cho `Show`/chẩn đoán.
    pub fn ten(&self) -> &'static str {
        match self {
            Self::AtomicInt(_) => "atomic_int",
            Self::AtomicBool(_) => "atomic_bool",
            Self::Mutex(_) => "mutex",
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
    fn mutex_khoa_nha_va_tai_nhap() {
        let m = SyncMutex::new();
        {
            let _g = m.lock().expect("khoá");
            assert_eq!(m.lock().err(), Some(SyncLockReentrant));
        }
        let _g = m.lock().expect("nhả rồi khoá lại");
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
