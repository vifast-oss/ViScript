// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318h (VD-298)** — trạng thái sống trên heap: `CallFrame`, `IFrame`,
//! `LoopState`/`LoopKindState` + constructor/truy cập `vals`.
//!
//! Tách **nguyên văn** từ `frame.rs` (R0, 0 đổi hành vi); API `IFrame` giữ nguyên.

use super::*;

/// Trạng thái vòng lặp sống trên heap (resume không mất).
pub(super) struct LoopState<'a> {
    pub(super) kind: LoopKindState<'a>,
    pub(super) body: &'a [HStmt],
    pub(super) label: Option<String>,
    pub(super) span: Span,
    /// **ST-844b**: số scope của call-frame khi vào vòng — `break`/`continue` huỷ mọi
    /// scope mở **bên trong** vòng.
    pub(super) scope_base: usize,
    /// **0.13-1c**: đáy `cf.defers` khi vào vòng — `break`/`continue` chạy `defer` bên trong.
    pub(super) defer_base: usize,
    /// **0.13-1c**: đáy `cf.defer_marks` khi vào vòng.
    pub(super) defer_mark_base: usize,
}

pub(super) enum LoopKindState<'a> {
    While {
        cond: &'a HCond,
    },
    For {
        pat: &'a HPat,
        /// **VD-264**: range duyệt lười (không còn `Vec<Value>` N phần tử).
        items: ForIter,
    },
    Loop,
}

pub(super) struct CallFrame<'a> {
    /// Môi trường **chia sẻ** (ô bắt của closure trỏ vào chính `Rc` này).
    pub(super) env: Env,
    /// Số lớp `Opt` của kiểu trả về (nâng ở biên hàm như interp).
    pub(super) ret_depth: usize,
    /// Continuation stack — mọi trạng thái sống qua suspend.
    pub(super) work: Vec<Work<'a>>,
    /// Giá trị câu lệnh gần nhất (giá trị khối / giá trị trả hàm).
    pub(super) last: Option<Value>,
    /// Các vòng đang mở (trong cùng nằm cuối).
    pub(super) loops: Vec<LoopState<'a>>,
    /// Binding tham số cần hoàn nguyên khi khung kết thúc (closure gọi lại nhiều lần).
    pub(super) restore: Vec<(u32, Option<Value>)>,
    /// **VD-258**: env đích để gộp thay đổi của closure sau khi khung xong (mỗi lần gọi
    /// có env riêng ⇒ tham số không đè lên lần gọi đang treo khác).
    pub(super) merge: Option<Env>,
    /// **ST-319c2 (#206)** — khung gọi closure **bắt biến theo giá trị** (SPEC §4.7):
    /// biến cấp tệp trong `env` là **bản snapshot**, không phải ô chung với `globals` ⇒
    /// lệnh ghi trong thân closure **không** được xuyên ra ngoài. Khung hàm tên giữ `false`
    /// (ghi `var` cấp tệp phải xuyên như F2/F3 — `#203`).
    pub(super) by_value: bool,
    /// **ST-811 (K3)** — ô của `var` khi câu lệnh hiện tại là `xs.push(v)` **đứng độc lập**
    /// (`HStmt::Expr`). `ApplyMethodOrField` **take** nên `let y = xs.push(v)` (call lồng)
    /// không ghi ngược.
    pub(super) push_stmt: Option<u32>,
    /// **ST-844b (ADR-022 §3)**: handle `scope:` đang mở trong call-frame này (dưới → trên).
    pub(super) scopes: Vec<u32>,
    /// **0.13-1c**: `defer` đã đăng ký trong các khối đang mở (theo thứ tự đăng ký).
    pub(super) defers: Vec<Value>,
    /// **0.13-1c**: đáy `defers` của từng khối lexical đang mở.
    pub(super) defer_marks: Vec<usize>,
}

/// **ST-1416 (0.15-1A)**: trạng thái gỡ trap của frame — giữ trap gốc và stack `defer`
/// còn treo (phần tử cuối là defer chạy kế tiếp). `Pending` không đụng trạng thái này.
pub(super) struct TrapCleanup {
    pub(super) goc: Trap,
    pub(super) defers: Vec<Value>,
    /// Handle `scope:` gom theo thứ tự đóng (trong → ngoài) để huỷ khi gỡ xong.
    pub(super) scopes: Vec<u32>,
}

/// **Frame thật của interp trên heap** (đối trọng với `Th` của VM).
pub struct IFrame<'a> {
    pub(super) calls: Vec<CallFrame<'a>>,
    pub(super) vals: Vec<Value>,
    /// Tập `var` dùng chung toàn chương trình (khớp `Interp.mutable` — closure thấy `var` của ngoài).
    pub(super) mutable: Rc<RefCell<crate::interp::FnvSet<u32>>>,
    /// **VD-258**: env cấp tệp (const/hằng) — hàm tên phải thấy như interp thật.
    pub(super) globals: Env,
    /// **ST-1416**: đang gỡ trap (chạy defer LIFO) — `None` ở đường thường.
    pub(super) trap: Option<TrapCleanup>,
}

/// **ST-844c (ADR-022 §4)**: thân frame của task — thân hàm (`Stmts`) hoặc thân closure
/// dạng biểu thức (`Expr`).
pub(super) enum ThanBody<'a> {
    Stmts(&'a [HStmt]),
    Expr(&'a HExpr),
}

impl<'a> IFrame<'a> {
    pub(super) fn new(
        body: &'a [HStmt],
        env: Env,
        globals: &Env,
        mutable: Rc<RefCell<crate::interp::FnvSet<u32>>>,
    ) -> Self {
        Self::new_than(ThanBody::Stmts(body), 0, env, globals, mutable, false)
    }

    /// **ST-844c**: dựng frame từ [`ThanBody`] (closure task), kèm `ret_depth` của closure.
    pub(super) fn new_than(
        body: ThanBody<'a>,
        ret_depth: usize,
        env: Env,
        globals: &Env,
        mutable: Rc<RefCell<crate::interp::FnvSet<u32>>>,
        by_value: bool,
    ) -> Self {
        let work = match body {
            ThanBody::Stmts(st) => initial_work(st),
            ThanBody::Expr(e) => vec![Work::SetLast, Work::Eval(e)],
        };
        Self {
            calls: vec![CallFrame {
                env,
                ret_depth,
                work,
                last: None,
                loops: Vec::new(),
                restore: Vec::new(),
                merge: None,
                by_value,
                push_stmt: None,
                scopes: Vec::new(),
                defers: Vec::new(),
                defer_marks: Vec::new(),
            }],
            vals: Vec::new(),
            mutable,
            globals: globals.clone(),
            trap: None,
        }
    }

    /// Khung phụ dùng để đánh giá một biểu thức đơn (default của tham số / hằng).
    pub(super) fn expr_frame(env: &Env, mutable: Rc<RefCell<crate::interp::FnvSet<u32>>>) -> Self {
        Self {
            calls: vec![CallFrame {
                env: env.clone(),
                ret_depth: 0,
                work: Vec::new(),
                last: None,
                loops: Vec::new(),
                restore: Vec::new(),
                merge: None,
                by_value: false,
                push_stmt: None,
                scopes: Vec::new(),
                defers: Vec::new(),
                defer_marks: Vec::new(),
            }],
            vals: Vec::new(),
            mutable,
            globals: env.clone(),
            trap: None,
        }
    }

    pub(super) fn done(&self) -> bool {
        self.calls.is_empty()
    }

    pub(super) fn cur(&mut self) -> &mut CallFrame<'a> {
        self.calls.last_mut().expect("khung hiện tại")
    }

    /// **ST-844b (ADR-022 §3)**: huỷ mọi `scope:` còn mở khi frame kết thúc bất thường
    /// (trap/`return`/`?`) — từ khung trong ra ngoài, scope trên xuống dưới.
    pub(super) fn abort_all_scopes(&mut self, host: &mut dyn crate::builtin::Host) {
        for cf in self.calls.iter_mut().rev() {
            let hs: Vec<u32> = std::mem::take(&mut cf.scopes);
            for h in hs.into_iter().rev() {
                crate::rt::scope_abort_handle(host, h, Span::new(0, 0));
            }
        }
    }

    pub(super) fn push_val(&mut self, v: Value) {
        self.vals.push(v);
    }

    pub(super) fn pop_val(&mut self) -> R<Value> {
        self.vals.pop().ok_or_else(underflow)
    }
}
