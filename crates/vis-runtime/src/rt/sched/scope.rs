// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844b (ADR-022 §1/§3)** — `scope:` có cấu trúc: join theo thứ tự tạo khi ra bình
//! thường, huỷ anh em còn sống khi thoát bất thường.
//!
//! Trạng thái sống trên [`Scheduler`] (không phải `FrameTest`) để dùng chung interp ↔ VM:
//! - `scopes`: handle → danh sách task con (giữ `Rc<Task>` để không bị thu hồi trước khi đóng);
//! - `scope_stack`: `owner` (= `frame.current` khi chạy frame, ngược lại 0) → ngăn xếp handle.
//!
//! Mọi task tạo trong scope được ghi nhận **tập trung** ở [`Scheduler::tao`] — không phải sửa
//! từng call-site `spawn`/`$tac_vu`/`$spawn`.

use std::collections::HashMap;
use std::rc::Rc;

use vis_core::trap::{Abort, R};
use vis_core::value::{Task, TrangThai};
use vis_syntax::Span;

use crate::builtin::Host;
use crate::rt::Scheduler;

/// Một `scope:` đang mở.
#[derive(Debug, Default)]
pub struct ScopeInst {
    /// Task con theo **thứ tự tạo** (đúng thứ tự join).
    pub con: Vec<Rc<Task>>,
    /// Vị trí join kế tiếp — sống qua `Pending` để retry không join lại.
    pub progress: usize,
    /// Frame/task sở hữu (0 = đường không frame).
    pub owner: u32,
}

impl Scheduler {
    /// Owner hiện hành của scope: frame đang chạy, hoặc 0 cho đường không frame.
    #[inline]
    pub fn scope_owner(&self) -> u32 {
        if self.frame.enabled {
            self.frame.current
        } else {
            0
        }
    }

    /// Số scope đang mở của `owner` (dùng cho `Frame.scope_base` của VM).
    #[inline]
    pub fn scope_depth(&self, owner: u32) -> usize {
        // **ST-860**: chương trình không dùng `scope:` (đa số) — tránh tra `HashMap` mỗi
        // lời gọi hàm (điểm nóng ~6% của `fib_rec`).
        if self.scope_stack.is_empty() {
            return 0;
        }
        self.scope_stack.get(&owner).map_or(0, Vec::len)
    }

    /// Mở một scope; trả handle để đóng/huỷ.
    pub fn scope_enter(&mut self) -> u32 {
        let owner = self.scope_owner();
        self.next_scope += 1;
        let h = self.next_scope;
        self.scopes.insert(
            h,
            ScopeInst {
                owner,
                ..ScopeInst::default()
            },
        );
        self.scope_stack.entry(owner).or_default().push(h);
        h
    }

    /// Ghi một task vừa tạo vào scope trên cùng của owner (gọi từ [`Scheduler::tao`]).
    pub(crate) fn scope_ghi_con(&mut self, t: &Rc<Task>) {
        let owner = self.scope_owner();
        let Some(&h) = self.scope_stack.get(&owner).and_then(|v| v.last()) else {
            return;
        };
        if let Some(s) = self.scopes.get_mut(&h) {
            s.con.push(Rc::clone(t));
        }
    }

    /// Bỏ handle khỏi ngăn xếp owner (chỉ đúng khi nó đang ở đỉnh).
    fn scope_pop(&mut self, h: u32) {
        let Some(inst) = self.scopes.get(&h) else {
            return;
        };
        let owner = inst.owner;
        if let Some(st) = self.scope_stack.get_mut(&owner) {
            if st.last() == Some(&h) {
                st.pop();
                if st.is_empty() {
                    self.scope_stack.remove(&owner);
                }
            }
        }
        self.scopes.remove(&h);
    }
}

/// Huỷ các task con còn sống của một scope (không await).
fn huy_con(host: &mut dyn Host, con: &[Rc<Task>], span: Span) {
    for t in con {
        {
            let mut s = host.sched().borrow_mut();
            if !matches!(t.trang_thai.get(), TrangThai::Xong) {
                s.scope_huy.insert(t.id);
            }
            crate::builtin::task::huy(&mut s, t);
        }
        // Pool/worker: gửi cờ huỷ hợp tác (no-op ở Off/Local); outcome sẽ được nuốt theo
        // `scope_huy` thay vì surface `VS0506` ở final join (ST-844b2).
        host.worker_cancel(t.id);
    }
    // Đánh thức awaiter của các task vừa huỷ để frame không treo (idempotent).
    let _ = span;
}

/// Huỷ + bỏ một scope theo handle. Idempotent nếu handle đã đóng.
pub fn scope_abort_handle(host: &mut dyn Host, h: u32, span: Span) {
    let (con, _owner) = {
        let mut s = host.sched().borrow_mut();
        let Some(inst) = s.scopes.remove(&h) else {
            return;
        };
        let owner = inst.owner;
        if let Some(st) = s.scope_stack.get_mut(&owner) {
            if st.last() == Some(&h) {
                st.pop();
                if st.is_empty() {
                    s.scope_stack.remove(&owner);
                }
            }
        }
        (inst.con, owner)
    };
    huy_con(host, &con, span);
}

/// Huỷ scope trên cùng của `owner` (nếu có).
pub fn scope_abort_one(host: &mut dyn Host, span: Span) {
    let h = {
        let s = host.sched().borrow();
        let owner = s.scope_owner();
        s.scope_stack.get(&owner).and_then(|v| v.last().copied())
    };
    if let Some(h) = h {
        scope_abort_handle(host, h, span);
    }
}

/// Huỷ mọi scope có độ sâu `>= base` của `owner` (dùng cho `return`/`?` của VM).
pub fn scope_abort_to(host: &mut dyn Host, owner: u32, base: usize, span: Span) {
    let hs: Vec<u32> = {
        let mut s = host.sched().borrow_mut();
        let Some(st) = s.scope_stack.get_mut(&owner) else {
            return;
        };
        if st.len() <= base {
            return;
        }
        st.split_off(base)
    };
    for h in hs.into_iter().rev() {
        scope_abort_handle(host, h, span);
    }
}

/// Huỷ mọi scope của `owner` (dùng khi frame/chương trình kết thúc bất thường).
pub fn scope_abort_all(host: &mut dyn Host, owner: u32, span: Span) {
    scope_abort_to(host, owner, 0, span);
}

/// Huỷ mọi scope của `owner` **không cần host** (cascade khi task cha bị cancel).
pub fn scope_abort_all_sched(s: &mut Scheduler, owner: u32) {
    let hs: Vec<u32> = match s.scope_stack.get_mut(&owner) {
        Some(st) => std::mem::take(st),
        None => return,
    };
    for h in hs.into_iter().rev() {
        let Some(inst) = s.scopes.remove(&h) else {
            continue;
        };
        for t in &inst.con {
            if !matches!(t.trang_thai.get(), TrangThai::Xong) {
                s.scope_huy.insert(t.id);
            }
            crate::builtin::task::huy(s, t);
        }
    }
    s.scope_stack.remove(&owner);
}

/// Ra scope bình thường: join task con theo thứ tự tạo, bỏ qua con đã `Huy`.
/// `Pending` (frame) ⇒ giữ `progress` và trả nguyên để work-item retry.
pub fn scope_exit(host: &mut dyn Host, span: Span) -> R<()> {
    loop {
        let (h, child) = {
            let s = host.sched().borrow();
            let owner = s.scope_owner();
            let Some(&h) = s.scope_stack.get(&owner).and_then(|v| v.last()) else {
                return Ok(());
            };
            let Some(inst) = s.scopes.get(&h) else {
                return Ok(());
            };
            if inst.progress >= inst.con.len() {
                drop(s);
                let mut s = host.sched().borrow_mut();
                s.scope_pop(h);
                return Ok(());
            }
            (h, Rc::clone(&inst.con[inst.progress]))
        };
        // **ST-844c3 (audit L1)**: chỉ bỏ qua task do **scope** huỷ; task người dùng
        // `cancel()` tường minh vẫn phải đi qua `await_task` để surface `VS0506`.
        if child.trang_thai.get() == TrangThai::Huy
            && host.sched().borrow().scope_huy.contains(&child.id)
        {
            let mut s = host.sched().borrow_mut();
            if let Some(inst) = s.scopes.get_mut(&h) {
                inst.progress += 1;
            }
            continue;
        }
        match host.await_task(&child, span) {
            Ok(_) => {
                let mut s = host.sched().borrow_mut();
                if let Some(inst) = s.scopes.get_mut(&h) {
                    inst.progress += 1;
                }
            }
            Err(Abort::Pending(p)) => return Err(Abort::Pending(p)),
            Err(e) => {
                scope_abort_handle(host, h, span);
                return Err(e);
            }
        }
    }
}

/// Bản đồ handle → instance cho [`Scheduler`]; tách type để `scheduler.rs` gọn.
pub type ScopeMap = HashMap<u32, ScopeInst>;
