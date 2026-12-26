// SPDX-License-Identifier: MIT OR Apache-2.0
// **ST-276 / VD-256**: module nội bộ của `vis-interp` dùng **cùng một nguồn định nghĩa sự kiện**
// với `vis-bytecode`. Dùng `include!` để giữ Cargo.toml/Cargo.lock không đổi (một file, một định
// nghĩa — compiler và interpreter không tự định nghĩa riêng rồi "hy vọng trùng").
include!("../../../vis-bytecode/src/fee_shared.rs");

// ---------------------------------------------------------------------------
// Ngân sách ngữ nghĩa. **ST-290 (VD-273)**: chạy **mặc định** `BUDGET_DEFAULT = 40M` cho mỗi
// phiên (CLI đặt `--max-budget`/`--unlimited-budget`); test-hook VD-256/VD-257 vẫn giữ để đo
// biên/trace và **thắng** chính sách mặc định. Thread-local để CLI bật/lấy số đo mà không đổi
// chữ ký API công khai.
// ---------------------------------------------------------------------------
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Default)]
struct Budget {
    enabled: bool,
    remaining: i64,
    trace: Vec<FeeEntry>,
    hit: bool,
    /// Chế độ đo (không lưu trace, chỉ đếm theo kind) — tránh cấp phát khổng lồ cho workload lớn.
    measure: bool,
    counts: [u64; 8],
    // -----------------------------------------------------------------------
    // **ST-290 (VD-273)** — ngân sách **mặc định** bật cho mỗi phiên chạy. `explicit`
    // đánh dấu trạng thái do test-hook tự đặt ⇒ `bat_dau_phien` **không** ghi đè để
    // các ca VD-256/VD-257 giữ nguyên ngân sách nhỏ của chúng.
    // -----------------------------------------------------------------------
    explicit: bool,
    /// Ngân sách ban đầu của phiên (để tính `da_dung_phien`). `0` khi tắt.
    limit: i64,
    /// Bản chạy thường **không** lưu trace từng sự kiện (40M sự kiện sẽ ngốn hàng trăm MB).
    trace_on: bool,
    // -----------------------------------------------------------------------
    // VD-257 / stream D — hạn ngạch lượt (quota) THỬ NGHIỆM, CHỈ test-hook.
    // `quota_*` là bộ đếm RIÊNG, reset mỗi turn, hết ⇒ yield (KHÔNG trap). Nó
    // KHÔNG thay `remaining` (ngân sách tổng vẫn trap VS0510 như cũ).
    // -----------------------------------------------------------------------
    /// Bật phát sự kiện trên **đường frame** (test-only). Tắt (mặc định) ⇒ frame
    /// path vẫn KHÔNG charge, nên test `f2_interp_frame_path_khong_tu_charge` của
    /// stream A vẫn đúng. Chỉ hook `*_for_test` mới bật; không CLI/API công.
    frame_emit: bool,
    /// Hạn ngạch có bật hay không. `false` ⇒ mọi thao tác quota là no-op.
    quota_enabled: bool,
    /// Giá trị reset mỗi turn (đơn vị chi phí chuẩn hoá `standard_weight`).
    quota_limit: i64,
    /// Phần còn lại **trong turn hiện tại**.
    quota_remaining: i64,
    /// Cờ "đã vượt quota trong turn này" — chỉ đọc tại continuation point.
    quota_hit: bool,
    /// Số lần yield do quota (để test/đo).
    quota_yields: u64,
}

thread_local! {
    static BUDGET: RefCell<Budget> = RefCell::new(Budget::default());
    /// **ST-1577 (v0.48.0)** — bản sao nhanh `Budget.enabled` để `charge` trả `None` không
    /// cần `borrow_mut` khi ngân sách tắt (`--unlimited-budget`/test-hook tắt).
    static BUDGET_ON: Cell<bool> = const { Cell::new(false) };
}

/// **ST-1598 (v0.55.0)** — trạng thái nhanh của ngân sách phiên (không `borrow` thread-local).
#[inline]
pub fn budget_enabled() -> bool {
    BUDGET_ON.with(|c| c.get())
}

/// **ST-290 (VD-273)** — giới hạn ngân sách của phiên chạy hiện tại (`None` = không giới hạn).
/// Một nguồn cho **cả** interp và VM: CLI đặt một lần từ `--max-budget`/`--unlimited-budget`.
/// Giá trị mặc định là [`BUDGET_DEFAULT`] (40M).
static GIOI_HAN_PHIEN: AtomicU64 = AtomicU64::new(BUDGET_DEFAULT);

/// Giá trị gửi riêng cho "không giới hạn" — không thể trùng một ngân sách hợp lệ vì parser CLI
/// chặn giá trị `u64::MAX` và ngân sách luôn được kẹp theo `i64`.
const KHONG_GIOI_HAN: u64 = u64::MAX;

/// Đặt ngân sách phiên (CLI `--max-budget <N>`). Giá trị `0` được kẹp thành `1`; giá trị lớn
/// được kẹp theo `i64` (ngân sách luôn dương).
pub fn dat_gioi_han(n: u64) {
    GIOI_HAN_PHIEN.store(n.min(i64::MAX as u64).max(1), Ordering::Relaxed);
}

/// Bỏ giới hạn ngân sách phiên (CLI `--unlimited-budget`).
pub fn bo_gioi_han() {
    GIOI_HAN_PHIEN.store(KHONG_GIOI_HAN, Ordering::Relaxed);
}

/// Ngân sách phiên hiện tại; `None` = không giới hạn.
pub fn gioi_han_phien() -> Option<u64> {
    let v = GIOI_HAN_PHIEN.load(Ordering::Relaxed);
    (v != KHONG_GIOI_HAN).then_some(v)
}

/// Khởi động ngân sách cho **một lần chạy**: copy `GIOI_HAN_PHIEN` vào thread-local trừ khi
/// test-hook đã đặt trạng thái tường minh. Gọi ở cửa vào runtime interp (đồng bộ lẫn frame).
pub fn bat_dau_phien() {
    let Some(limit) = gioi_han_phien() else {
        // `--unlimited-budget`: tắt charge (nhanh) nhưng **không** đè test-hook tường minh.
        BUDGET.with(|b| {
            let mut b = b.borrow_mut();
            if !b.explicit {
                *b = Budget::default();
                BUDGET_ON.with(|c| c.set(false));
            }
        });
        return;
    };
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        if b.explicit {
            return;
        }
        b.enabled = true;
        BUDGET_ON.with(|c| c.set(true));
        b.limit = i64_sat(limit);
        b.remaining = b.limit;
        b.trace.clear();
        b.hit = false;
        b.measure = false;
        b.trace_on = false;
        b.counts = [0; 8];
        // Frame path phải charge cùng ngân sách — nếu không, chương trình `async` né phí.
        b.frame_emit = true;
    });
}

/// Số đơn vị ngân sách đã dùng trong phiên gần nhất (0 khi tắt/không giới hạn).
pub fn da_dung_phien() -> u64 {
    BUDGET.with(|b| {
        let b = b.borrow();
        if !b.enabled {
            return 0;
        }
        (b.limit - b.remaining).max(0) as u64
    })
}

/// Tắt ngân sách **tường minh** cho các ca cần chứng minh "hook tắt" (VD-257/stream A).
/// Khác [`disable_for_test`]: trạng thái này **không** bị `bat_dau_phien` ghi đè.
#[doc(hidden)]
pub fn tat_ngan_sach_phien_for_test() {
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        *b = Budget::default();
        BUDGET_ON.with(|c| c.set(false));
        b.explicit = true;
    });
}

/// Trần `u64 → i64` an toàn: giá trị lớn hơn `i64::MAX` được **bão hoà**, không quay âm.
fn i64_sat(limit: u64) -> i64 {
    limit.min(i64::MAX as u64) as i64
}

/// Bật instrumentation + ngưỡng (internal test hook). Mặc định `false` ⇒ mọi `charge` là no-op.
/// **ST-290**: hook tự đặt `explicit` ⇒ `bat_dau_phien` không ghi đè ngân sách nhỏ của ca test.
pub fn enable_for_test(limit: u64) {
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        b.enabled = true;
        BUDGET_ON.with(|c| c.set(true));
        b.explicit = true;
        b.limit = i64_sat(limit);
        b.remaining = b.limit;
        b.trace.clear();
        b.hit = false;
        b.measure = false;
        b.trace_on = true;
    });
}

/// Tắt instrumentation — trả trạng thái về mặc định (kể cả quota/frame-emit). Trạng thái
/// **không** tường minh ⇒ lần chạy kế tiếp lại nhận ngân sách mặc định của phiên.
pub fn disable_for_test() {
    BUDGET.with(|b| *b.borrow_mut() = Budget::default());
    BUDGET_ON.with(|c| c.set(false));
}

// ---------------------------------------------------------------------------
// VD-257 / D — test-hook cho ĐƯỜNG FRAME + QUOTA. Mọi hàm ở đây là internal,
// mặc định `false`/`0` ⇒ runtime thường và mọi test khác không đổi hành vi.
// ---------------------------------------------------------------------------

/// Bật phát dãy sự kiện ngữ nghĩa trên **đường frame** (dùng chung `FeeKind`,
/// `standard_weight` và `charge()` — KHÔNG instrument hoá lần hai).
#[doc(hidden)]
pub fn frame_emit_enable_for_test() {
    BUDGET.with(|b| b.borrow_mut().frame_emit = true);
}

/// `true` khi đường frame được phép charge (được gọi tại mỗi điểm charge).
#[doc(hidden)]
pub fn frame_emit_enabled() -> bool {
    BUDGET.with(|b| b.borrow().frame_emit)
}

/// Bật quota thử nghiệm với hạn `limit` (đơn vị chi phí chuẩn hoá).
#[doc(hidden)]
pub fn quota_enable_for_test(limit: u64) {
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        b.quota_enabled = true;
        b.quota_limit = i64_sat(limit);
        b.quota_remaining = i64_sat(limit);
        b.quota_hit = false;
        b.quota_yields = 0;
    });
}

/// Reset quota **đầu mỗi lượt chạy (turn)** — không reset budget tổng.
#[doc(hidden)]
pub fn quota_reset_for_test() {
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        if b.quota_enabled {
            b.quota_remaining = b.quota_limit;
            b.quota_hit = false;
        }
    });
}

/// Lấy (và xoá) cờ hết quota tại continuation point. `false` khi không bật.
#[doc(hidden)]
pub fn quota_take_hit() -> bool {
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        if !b.quota_enabled || !b.quota_hit {
            return false;
        }
        b.quota_hit = false;
        b.quota_yields += 1;
        true
    })
}

/// Số lần đã yield do quota (test/đo).
#[doc(hidden)]
pub fn quota_yields_for_test() -> u64 {
    BUDGET.with(|b| b.borrow().quota_yields)
}

/// Bật chế độ **đo**: không lưu trace, chỉ đếm số sự kiện theo `kind.tag()`.
pub fn enable_measure_for_test(limit: u64) {
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        b.enabled = true;
        BUDGET_ON.with(|c| c.set(true));
        b.explicit = true;
        b.limit = i64_sat(limit);
        b.remaining = b.limit;
        b.trace.clear();
        b.hit = false;
        b.measure = true;
        b.trace_on = false;
        b.counts = [0; 8];
    });
}

/// Số sự kiện theo `kind` (`E_STMT` … `E_AWAIT`), lấy từ chế độ đo.
pub fn take_counts_for_test() -> [u64; 8] {
    BUDGET.with(|b| b.borrow().counts)
}

/// Lấy dãy sự kiện **có thứ tự** đã charge.
pub fn take_trace_for_test() -> Vec<FeeEntry> {
    BUDGET.with(|b| b.borrow().trace.clone())
}

/// Số công đã vượt (nếu có) — dùng cho chẩn đoán.
pub fn hit_for_test() -> bool {
    BUDGET.with(|b| b.borrow().hit)
}

/// Ghi một sự kiện. Trả `Some((w, remaining))` khi `w > remaining` (nguyên tử: không trừ,
/// không thi hành). Không đụng trọng số từ artifact (D5) — dùng bảng chuẩn có phiên bản.
#[inline]
pub fn charge(kind: FeeKind, site: u32) -> Option<(u64, i64)> {
    if !BUDGET_ON.with(|c| c.get()) {
        return None;
    }
    BUDGET.with(|b| {
        let mut b = b.borrow_mut();
        if !b.enabled {
            return None;
        }
        let w = standard_weight(kind);
        if b.measure {
            b.counts[kind.tag() as usize - 1] += 1;
        } else if b.trace_on {
            b.trace.push(FeeEntry::new(0, kind, site));
        }
        let budget_over = w as i64 > b.remaining;
        if budget_over {
            b.hit = true;
        } else {
            b.remaining -= w as i64;
        }
        // VD-257/D — MỘT sự kiện, hai bộ đếm: quota bị trừ bởi CÙNG `w`, nhưng
        // KHÔNG BAO GIỜ trap. Khi vượt 0 chỉ đặt cờ; driver yield ở continuation
        // point. `remaining` ở trên vẫn giữ nguyên ngữ nghĩa ngân sách tổng.
        if b.quota_enabled {
            b.quota_remaining -= w as i64;
            if b.quota_remaining <= 0 {
                b.quota_hit = true;
            }
        }
        if budget_over {
            Some((w, b.remaining))
        } else {
            None
        }
    })
}

// ===========================================================================
// **VS3-3b (VD-271)** — ngân sách **atomic dùng chung** cho worker pool opt-in.
//
// Khác với `BUDGET` thread-local ở trên (test-hook của runtime một luồng), kiểu dưới đây
// là **một pool logic** cho nhiều worker. Mỗi worker/task giữ một `BudgetLease`: xin một
// **chunk** bằng `fetch_sub`/CAS từ pool chung rồi trừ cục bộ, trả phần dư khi xong —
// giảm tranh chấp CAS so với charge từng đơn vị. Không có setter/reset sau khi tạo.
// ===========================================================================

/// Snapshot cuối của [`SharedBudget`] (đọc sau khi mọi lease đã drop).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BudgetSnapshot {
    pub limit: i64,
    pub used: i64,
    pub remaining: i64,
    pub exhausted: bool,
}

/// Lỗi charge: pool đã cạn (kể cả chunk cục bộ).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetError {
    Exhausted { remaining: i64 },
}

/// **VS3-3b**: pool ngân sách atomic dùng chung; default **không** bật (không ai tạo nó
/// ngoài worker pool opt-in/test).
#[doc(hidden)]
#[derive(Debug)]
pub struct SharedBudget {
    limit: i64,
    chunk: i64,
    remaining: AtomicI64,
    used: AtomicI64,
    exhausted: AtomicBool,
}

impl SharedBudget {
    /// `limit` là tổng đơn vị; `chunk` là kích thước mỗi lần reserve (0 ⇒ 1).
    pub fn new(limit: u64, chunk: u64) -> Self {
        let limit = i64_sat(limit);
        let chunk = i64_sat(chunk).max(1).min(limit.max(1));
        Self {
            limit,
            chunk,
            remaining: AtomicI64::new(limit),
            used: AtomicI64::new(0),
            exhausted: AtomicBool::new(false),
        }
    }

    pub fn limit(&self) -> i64 {
        self.limit
    }

    pub fn chunk(&self) -> i64 {
        self.chunk
    }

    /// Xin một block từ pool; `None` ⇒ cạn (không reset). CAS để không âm.
    fn reserve(&self) -> Option<i64> {
        let mut cur = self.remaining.load(Ordering::Relaxed);
        loop {
            if cur <= 0 {
                self.exhausted.store(true, Ordering::Relaxed);
                return None;
            }
            let take = cur.min(self.chunk);
            match self.remaining.compare_exchange_weak(
                cur,
                cur - take,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Some(take),
                Err(actual) => cur = actual,
            }
        }
    }

    fn refund(&self, n: i64) {
        if n > 0 {
            self.remaining.fetch_add(n, Ordering::AcqRel);
        }
    }

    fn record_used(&self, n: i64) {
        if n > 0 {
            self.used.fetch_add(n, Ordering::Relaxed);
        }
    }

    pub fn snapshot(&self) -> BudgetSnapshot {
        BudgetSnapshot {
            limit: self.limit,
            used: self.used.load(Ordering::Acquire),
            remaining: self.remaining.load(Ordering::Acquire),
            exhausted: self.exhausted.load(Ordering::Acquire),
        }
    }
}

/// Lease của một worker/task: reserve chunk từ [`SharedBudget`], charge cục bộ, trả dư khi drop.
#[doc(hidden)]
pub struct BudgetLease {
    global: Arc<SharedBudget>,
    local: i64,
    used: i64,
}

impl BudgetLease {
    pub fn new(global: Arc<SharedBudget>) -> Self {
        let local = global.reserve().unwrap_or(0);
        Self {
            global,
            local,
            used: 0,
        }
    }

    /// Trừ `weight`; tự reserve thêm chunk khi cục bộ không đủ. `Err` ⇒ pool cạn.
    pub fn charge(&mut self, weight: i64) -> Result<(), BudgetError> {
        if weight <= 0 {
            return Ok(());
        }
        while self.local < weight {
            match self.global.reserve() {
                Some(n) => self.local += n,
                None => {
                    return Err(BudgetError::Exhausted {
                        remaining: self.local,
                    })
                }
            }
        }
        self.local -= weight;
        self.used += weight;
        self.global.record_used(weight);
        Ok(())
    }

    pub fn used(&self) -> i64 {
        self.used
    }
}

impl Drop for BudgetLease {
    fn drop(&mut self) {
        self.global.refund(self.local);
        self.local = 0;
    }
}
