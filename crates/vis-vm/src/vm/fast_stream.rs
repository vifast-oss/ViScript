// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-860** — `FastOp::IterNextStoreLocal`: stream lười kéo thẳng trong vòng fast (khỏi
//! thoát/nối lại `Th::exec` mỗi phần tử của `for x in xs.stream()…`) + range không âm như cũ.
//!
//! Tách khỏi `fast_exec.rs` để giữ trần R1-mềm 1.127 dòng. Charge `IterNext` trước rồi
//! `StoreLocal` sau (đúng thứ tự đường chuẩn); callback `TinyLambda` bên trong tự charge qua
//! `Host::call_1`; lỗi callback trả `Trap` để `Th::exec` truyền thẳng, không chạy lại hiệu ứng
//! phụ.

use std::cell::RefCell;
use std::rc::Rc;

use vis_bytecode::Instr;
use vis_core::trap::Abort;
use vis_core::value::{Value, VisStream};

use super::fast_exec::{commit, preflight, track_dinh};
use super::fast_ops::span_at;
use super::{Th, Vm};

/// Kết quả một bước `IterNextStoreLocal`.
pub(super) enum IterNext {
    /// Đã đọc `Some(v)` và ghi vào local đích; caller tăng `pc += 2`.
    Got,
    /// Stream hết (`None`): đã pop iterator và (nếu có) dọn `loop_ends`; caller nhảy tới `pc`.
    Jump(usize),
    /// Bytecode bất thường/range hết: rơi về đường chuẩn tại `pc`.
    Fallback,
    /// Callback/lỗi giữa chừng: truyền thẳng lên `Th::exec`.
    Trap(Abort),
}

/// **ST-860** — thu gọn ngăn xếp/iterator/local khi `Return`: bỏ lời gọi `Vec::truncate`
/// vô ích khi đã bằng đáy (đường `fib_rec`/đệ quy trả về với `st` rỗng).
#[inline]
pub(super) fn thu_gon(th: &mut Th<'_>, local_base: usize, st_base: usize, iter_base: usize) {
    if th.iters.len() > iter_base {
        th.iters.truncate(iter_base);
    }
    if th.locals.len() > local_base {
        th.locals.truncate(local_base);
    }
    if th.st.len() > st_base {
        th.st.truncate(st_base);
    }
}

/// Tham số gọn từ vòng fast: `(fi, pc, s_dst, w, lb, ll, st_base, has_loop_ends)`.
pub(super) type Ctx = (usize, usize, u16, u32, usize, usize, usize, bool);

/// Thân đầy đủ `FastOp::IterNextStoreLocal`.
#[inline]
pub(super) fn iter_next_store(th: &mut Th<'_>, vm: &mut Vm<'_>, ctx: Ctx) -> IterNext {
    let (fi, pc, s_dst, w, lb, ll, st_base, has_loop_ends) = ctx;
    if (s_dst as usize) >= ll || !preflight(vm, 2, w) {
        return IterNext::Fallback;
    }
    if let Some(rc) = th.iters.last().and_then(|it| it.stream_rc()) {
        return stream_step(th, vm, &rc, fi, pc, s_dst, lb, st_base, has_loop_ends);
    }
    // Xem trước **không tiêu thụ**; biên/hết range ⇒ bail về đường chuẩn.
    let Some(v) = th.iters.last().and_then(|it| it.range_preview_nonneg()) else {
        return IterNext::Fallback;
    };
    if let Some(it) = th.iters.last_mut() {
        it.range_advance();
    } else {
        return IterNext::Fallback;
    }
    commit(vm, 2, w);
    // Đường chuẩn `IterNext` đẩy giá trị lên stack trước `StoreLocal`: giữ `dinh` đúng +1.
    track_dinh(vm, st_base + 1, st_base);
    th.locals[lb + s_dst as usize] = Value::Int(v);
    IterNext::Got
}

#[allow(clippy::too_many_arguments)]
fn stream_step(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    rc: &Rc<RefCell<VisStream>>,
    fi: usize,
    pc: usize,
    s_dst: u16,
    lb: usize,
    st_base: usize,
    has_loop_ends: bool,
) -> IterNext {
    let sp = span_at(&th.m.funcs[fi], pc);
    let (w1, w2) = if vm.budget_fast_ok {
        let row = vm.budget_fast_w.get(fi);
        (
            row.and_then(|r| r.get(pc)).copied().unwrap_or(0),
            row.and_then(|r| r.get(pc + 1)).copied().unwrap_or(0),
        )
    } else {
        (0, 0)
    };
    commit(vm, 1, w1);
    match vis_runtime::stream_next_rc(vm, rc, sp) {
        Ok(Some(v)) => {
            if vm.budget_fast_ok && (w2 as i64) > vm.budget_remaining {
                let sp2 = span_at(&th.m.funcs[fi], pc + 1);
                if let Err(a) = vm.budget_charge(fi as u32, pc + 1, sp2) {
                    if let Some(fr) = th.frames.last_mut() {
                        fr.pc = pc;
                    }
                    return IterNext::Trap(a);
                }
            } else if vm.budget_fast_ok {
                vm.budget_remaining -= w2 as i64;
                vm.budget_used += w2 as i64;
            }
            vm.steps += 1;
            track_dinh(vm, st_base + 1, st_base);
            th.locals[lb + s_dst as usize] = v;
            IterNext::Got
        }
        Ok(None) => {
            th.iters.pop();
            let d = match th.m.funcs[fi].code.get(pc) {
                Some(Instr::IterNext(d)) => *d,
                _ => {
                    if let Some(fr) = th.frames.last_mut() {
                        fr.pc = pc;
                    }
                    return IterNext::Fallback;
                }
            };
            let target = pc as i64 + d as i64;
            if target < 0 || target > th.m.funcs[fi].code.len() as i64 {
                let fr = th.frames.last().expect("khung");
                if let Err(a) = th.day(fr, target, vm, sp, "IterNext") {
                    return IterNext::Trap(a);
                }
            }
            let t = target as usize;
            if has_loop_ends {
                th.dat_pc(t);
            }
            IterNext::Jump(t)
        }
        Err(a) => {
            if let Some(fr) = th.frames.last_mut() {
                fr.pc = pc;
            }
            IterNext::Trap(a)
        }
    }
}
