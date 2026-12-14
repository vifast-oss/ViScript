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
use vis_core::value::{StreamOp, StreamSrc, Value, VisStream};

use super::fast_code::TinyLambda;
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
    let next = match try_stream_fast(vm, rc) {
        StreamFast::Got(v) => Ok(Some(v)),
        StreamFast::Exhausted => Ok(None),
        StreamFast::Bail => vis_runtime::stream_next_rc(vm, rc, sp),
    };
    match next {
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

/// Kết quả đường nhanh cho `stream.filter(lambda_rem_eq).map(lambda_mul).take(n)` trên `List`.
enum StreamFast {
    /// Đã lấy một phần tử ra (đã charge Filter/Map + giảm Take đúng thứ tự).
    Got(Value),
    /// Hết nguồn: đã đánh dấu `done` và commit chi phí các Filter đã chạy.
    Exhausted,
    /// Không đúng mẫu / hết ngân sách / sai kiểu / tràn: không đổi trạng thái, đi đường cũ.
    Bail,
}

/// **ST-861** — hợp nhất một bước của chuỗi stream `List.filter(Tiny RemEq).map(Tiny Mul).take(k)`
/// (mẫu nóng của `stream_pipeline`), tránh 2 lần `host.call_1` dyn mỗi phần tử.
///
/// Toàn bộ vòng lọc/phép tính chạy trên biến cục bộ (`idx`/`steps`/`budget`/`dinh`); chỉ khi
/// chắc chắn thành công mới ghi lại vào `vm`/`stream`. Mọi ca bất thường (sai kiểu, tràn, thiếu
/// ngân sách, hết `safety_fuel`, có deadline, không có budget-fast) trả `Bail` với trạng thái
/// **nguyên vẹn** để đường `stream_next_rc` chuẩn sinh kết quả/trap/thông điệp/Span byte-exact.
fn try_stream_fast(vm: &mut Vm<'_>, rc: &Rc<RefCell<VisStream>>) -> StreamFast {
    if vm.deadline.is_some() || !vm.budget_fast_ok {
        return StreamFast::Bail;
    }
    let Ok(mut st) = rc.try_borrow_mut() else {
        return StreamFast::Bail;
    };
    let VisStream { src, ops, done } = &mut *st;
    if *done {
        return StreamFast::Exhausted;
    }
    let StreamSrc::List { items, idx } = src else {
        return StreamFast::Bail;
    };
    let (f1, f2, left) = match ops.as_mut_slice() {
        [StreamOp::Filter(f1), StreamOp::Map(f2), StreamOp::Take { left }] if *left > 0 => {
            (f1, f2, left)
        }
        _ => return StreamFast::Bail,
    };
    let (i1, i2) = match (f1, f2) {
        (Value::Vm(a), Value::Vm(b)) => (a.idx, b.idx),
        _ => return StreamFast::Bail,
    };
    let Some(t1 @ TinyLambda::RemEq { .. }) = vm.tiny.get(i1 as usize).copied().flatten() else {
        return StreamFast::Bail;
    };
    let Some(t2 @ TinyLambda::Mul { .. }) = vm.tiny.get(i2 as usize).copied().flatten() else {
        return StreamFast::Bail;
    };
    let (Some(w1), Some(w2)) = (
        vm.tiny_w.get(i1 as usize).copied().flatten(),
        vm.tiny_w.get(i2 as usize).copied().flatten(),
    ) else {
        return StreamFast::Bail;
    };
    let (len1, len2) = (t1.len(), t2.len());
    let (dinh1, dinh2) = (t1.dinh(), t2.dinh());
    let TinyLambda::RemEq { mod_c, eq_c, .. } = t1 else {
        return StreamFast::Bail;
    };
    let mut steps = vm.steps;
    let mut rem = vm.budget_remaining;
    let mut used = vm.budget_used;
    let mut dinh = vm.dinh;
    let mut i = *idx;
    let mut con_lai = *left;
    let mut hit_zero = false;
    loop {
        if i >= items.len() {
            // Hết nguồn: commit các lần Filter đã chạy (nếu có) rồi đánh dấu done.
            vm.steps = steps;
            vm.budget_remaining = rem;
            vm.budget_used = used;
            vm.dinh = dinh;
            *idx = i;
            *done = true;
            return StreamFast::Exhausted;
        }
        let Value::Int(x) = &items[i] else {
            return StreamFast::Bail;
        };
        let x = *x;
        if x < 0 {
            return StreamFast::Bail;
        }
        if steps + len1 > vm.safety_fuel || (w1 as i64) > rem {
            return StreamFast::Bail;
        }
        let keep = x % mod_c == eq_c;
        steps += len1;
        rem -= w1 as i64;
        used += w1 as i64;
        if dinh < dinh1 {
            dinh = dinh1;
        }
        i += 1;
        if !keep {
            continue;
        }
        let Some(y) = x.checked_mul(x) else {
            return StreamFast::Bail;
        };
        if steps + len2 > vm.safety_fuel || (w2 as i64) > rem {
            return StreamFast::Bail;
        }
        steps += len2;
        rem -= w2 as i64;
        used += w2 as i64;
        if dinh < dinh2 {
            dinh = dinh2;
        }
        if con_lai == 0 {
            return StreamFast::Bail;
        }
        con_lai -= 1;
        if con_lai == 0 {
            hit_zero = true;
        }
        vm.steps = steps;
        vm.budget_remaining = rem;
        vm.budget_used = used;
        vm.dinh = dinh;
        *idx = i;
        *left = con_lai;
        if hit_zero {
            *done = true;
        }
        return StreamFast::Got(Value::Int(y));
    }
}
