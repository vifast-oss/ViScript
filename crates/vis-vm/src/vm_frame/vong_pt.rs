// SPDX-License-Identifier: MIT OR Apache-2.0
//! Vòng phương thức suspend/resume (`MethodLoop`, `push_vm_frame`, `method_poll`) và hook
//! `call_builtin_frame` / `call_method_frame` — tách từ `vm_frame.rs` (`ST-804`, dự phòng R1-mềm).
//! Thuần di chuyển cơ học, 0 đổi hành vi.

use std::rc::Rc;

use vis_core::trap::{Abort, Trap, R};
use vis_core::value::{Value, VmFunc};
use vis_runtime::builtin;
use vis_runtime::codes::RT;
use vis_syntax::Span;

use crate::vm::{Frame, FrameExtras, ResolvedBuiltin, Th, Vm, MAX_FRAMES};

use super::VmError;

/// **VD-258**: vòng `list.map/filter/each` của VM — trạng thái sống trên `Th` để
/// callback `await` giữa vòng không mất `idx`/`acc` (trước đây `host.call` chạy callback
/// trong `Th` lồng nhau, suspend làm mất ngăn xếp ⇒ `VS0501: ngăn xếp rỗng`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MethodKind {
    Map,
    Filter,
    Each,
}

pub(crate) struct MethodLoop {
    pub(crate) kind: MethodKind,
    pub(crate) f: Value,
    pub(crate) items: Vec<Value>,
    pub(crate) idx: usize,
    pub(crate) acc: Vec<Value>,
    /// Item đang được callback xử lý (để `filter` giữ lại đúng phần tử).
    pub(crate) item: Option<Value>,
    /// Đã đẩy khung callback và đang chờ giá trị trả trên `st`.
    pub(crate) awaiting: bool,
    /// Số khung tại thời điểm bắt đầu phương thức — callback xong khi `frames.len()` quay lại.
    pub(crate) base_frames: usize,
    pub(crate) span: Span,
}

impl<'m> Th<'m> {
    /// **VD-258**: đẩy khung gọi một `Value::Vm` vào **chính `Th`** này (suspend/resume
    /// được), dùng chung cho `CallValue` và callback của `list.map/filter/each`.
    pub(crate) fn push_vm_frame(
        &mut self,
        vm: &mut Vm<'_>,
        vf: &Rc<VmFunc>,
        args: Vec<Value>,
        span: Span,
    ) -> R<()> {
        let fi = vf.idx;
        let nlocals = vm.func(fi)?.nlocals.max(1) as usize;
        if self.frames.len() + vm.depth + 1 >= MAX_FRAMES {
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0602",
                span,
                std::slice::from_ref(&(MAX_FRAMES).to_string()),
            )));
        }
        if vm.profile_on {
            if let Some(f) = vm.m.funcs.get(fi as usize) {
                vis_core::profile::ghi_nhan_goi(&f.name);
            }
        }
        let (captured, writeback) = vm.prepare_closure_env(vf);
        let local_base = self.locals.len();
        let copy_n = args.len().min(nlocals);
        self.locals.extend(args.into_iter().take(copy_n));
        if nlocals > copy_n {
            self.locals.resize(local_base + nlocals, Value::Unit);
        }
        let st_base = self.st.len();
        let iter_base = self.iters.len();
        let scope_base = {
            let sch = vm.sched.borrow();
            sch.scope_depth(sch.scope_owner())
        };
        self.frames.push(Frame {
            fi,
            pc: 0,
            st_base,
            local_base,
            local_len: nlocals,
            iter_base,
            scope_base,
            extras: Some(Box::new(FrameExtras {
                captured,
                writeback,
                loop_ends: None,
                defer: None,
            })),
        });
        Ok(())
    }

    /// **VD-258**: chạy tiếp/khởi động vòng callback `list.map/filter/each`. Được gọi ở
    /// đầu mỗi vòng `exec`: nếu khung callback vừa trả (số khung quay lại `base_frames`)
    /// thì tiêu thụ giá trị trên `st`; nếu còn phần tử thì đẩy khung callback kế tiếp.
    pub(crate) fn method_poll(&mut self, vm: &mut Vm<'_>) -> R<()> {
        loop {
            let Some(mut m) = self.methods.pop() else {
                return Ok(());
            };
            let span = m.span;
            if m.awaiting {
                // Khung callback còn sống (kể cả đang treo ở `$await`) ⇒ để `exec` chạy tiếp.
                if self.frames.len() > m.base_frames {
                    self.methods.push(m);
                    return Ok(());
                }
                let v = self
                    .st
                    .pop()
                    .ok_or_else(|| vm.hong(VmError::StackUnderflow, span))?;
                m.awaiting = false;
                match m.kind {
                    MethodKind::Map => m.acc.push(v),
                    MethodKind::Filter => {
                        if v.truthy(span)? {
                            if let Some(it) = &m.item {
                                m.acc.push(it.clone());
                            }
                        }
                    }
                    MethodKind::Each => {}
                }
                m.item = None;
            }
            if m.idx >= m.items.len() {
                let out = match m.kind {
                    MethodKind::Each => Value::Unit,
                    MethodKind::Map | MethodKind::Filter => Value::list(std::mem::take(&mut m.acc)),
                };
                self.st.push(out);
                continue;
            }
            let item = m.items[m.idx].clone();
            m.idx += 1;
            m.awaiting = true;
            m.item = Some(item.clone());
            match m.f.clone() {
                Value::Vm(vf) => {
                    self.methods.push(m);
                    self.push_vm_frame(vm, &vf, vec![item], span)?;
                    return Ok(());
                }
                Value::Builtin(n) => {
                    let v = match builtin::call(vm, n, vec![item], span) {
                        Ok(v) => v,
                        // Builtin không có continuation trong `Th` ⇒ không thể treo giữa vòng.
                        Err(Abort::Pending(_)) => {
                            return Err(Abort::Trap(Trap::mau(RT, "t0589", span, &[])))
                        }
                        Err(e) => return Err(e),
                    };
                    self.st.push(v);
                    self.methods.push(m);
                }
                other => {
                    return Err(Abort::Trap(Trap::mau(
                        RT,
                        "t0259",
                        span,
                        std::slice::from_ref(&(other.show()).to_string()),
                    )))
                }
            }
        }
    }
}

/// Hook nằm ngay tại nhánh `CallBuiltin` thật của VM (vm.rs). Khi `frame.enabled`,
/// `Abort::Pending` được **khôi phục nguyên vẹn** để instruction `$await` chạy lại
/// sau resume (lúc đó task đã cache ⇒ không lặp side-effect). Khi không bật frame,
/// hành vi đúng bytelength bằng `builtin::call` cũ.
pub(crate) fn call_builtin_frame(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    res: ResolvedBuiltin<'_>,
    args: Vec<Value>,
    span: Span,
) -> vis_core::R<Value> {
    // **ST-379b**: `Std` đi thẳng vào dispatcher enum (đã kiểm chữ ký như `stdlib::call`);
    // `Other` giữ nguyên đường `builtin::call` cũ — kể cả thông điệp lỗi của tên lạ.
    // Ba tag nội bộ đã được `exec` xử lý; fallback này chỉ để không panic nếu lọt tới đây.
    let goi = |vm: &mut Vm<'_>, args: Vec<Value>| match res {
        ResolvedBuiltin::Std(id) => vis_runtime::stdlib::call_std_checked(vm, id, args, span),
        ResolvedBuiltin::Other(ten) => builtin::call(vm, ten, args, span),
        ResolvedBuiltin::MatchNoArm => builtin::call(vm, vis_bytecode::BI_MATCH_NO_ARM, args, span),
        ResolvedBuiltin::MauListGe => builtin::call(vm, vis_bytecode::BI_MAU_LIST_GE, args, span),
        ResolvedBuiltin::MauListTail => {
            builtin::call(vm, vis_bytecode::BI_MAU_LIST_TAIL, args, span)
        }
        ResolvedBuiltin::DeferPush => builtin::call(vm, vis_bytecode::BI_DEFER_PUSH, args, span),
        ResolvedBuiltin::DeferPop => builtin::call(vm, vis_bytecode::BI_DEFER_POP, args, span),
    };
    if !vm.sched.borrow().frame.enabled {
        return goi(vm, args);
    }
    match goi(vm, args.clone()) {
        Ok(v) => Ok(v),
        Err(Abort::Pending(p)) => {
            // `CallBuiltin` đã pop `n` đối số và `exec` đã tăng `pc`. Khôi phục cả hai.
            for a in args {
                th.st.push(a);
            }
            if let Some(fr) = th.frames.last_mut() {
                fr.pc -= 1;
            }
            Err(Abort::Pending(p))
        }
        Err(e) => Err(e),
    }
}

/// **VS3-2a** — hook `CallMethod` của VM khi frame bật: nếu method trả `Abort::Pending`, khôi
/// phục **cả receiver + đối số** và `pc` để instruction `CallMethod` chạy lại sau resume. Trước
/// đây `CallMethod` pop operands rồi để `Pending` lan ra ⇒ resume chạy instruction kế với ngăn
/// xếp thiếu; wait-set `chan(0)` là đường đầu tiên cần resume method thật.
pub(crate) fn call_method_frame(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    recv: Value,
    args: Vec<Value>,
    ten: &str,
    span: Span,
) -> vis_core::R<Value> {
    match builtin::method(vm, recv.clone(), ten, args.clone(), span) {
        Ok(v) => Ok(v),
        Err(Abort::Pending(p)) => {
            // Khôi phục đúng thứ tự ngăn xếp trước `CallMethod`: receiver rồi đối số.
            th.st.push(recv);
            for a in args {
                th.st.push(a);
            }
            if let Some(fr) = th.frames.last_mut() {
                fr.pc -= 1;
            }
            Err(Abort::Pending(p))
        }
        Err(e) => Err(e),
    }
}
