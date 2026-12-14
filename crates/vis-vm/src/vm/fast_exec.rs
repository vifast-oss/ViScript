// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-419a (VD-501)** — bộ thực thi vòng lặp trong gọn `exec_fast_loop` cho superinstructions
//! `FastOp`, tách khỏi `fast_code.rs` để giữ mọi tệp `src/` nhỏ gọn ≤ 1.000 dòng.
//!
//! Tuyệt đối **không** thay đổi trạng thái khi rơi về [`FastLoopExit::Fallback`] — `Th::exec`
//! sẽ thực thi từng lệnh gốc `Instr` tại `fr.pc`, bảo toàn 100% mã/thông điệp trap và `Span`.

use std::rc::Rc;

use vis_bytecode::GLOBAL_SLOT_BASE;
use vis_core::value::Value;

use super::fast_code::FastOp;
use super::fast_ops::push_frame_goi;
use super::{Th, Vm, MAX_FRAMES};

/// Kiểm tra nhanh `safety_fuel`, `deadline` và `budget_remaining` trước khi chạy `FastOp`.
/// Trả `false` ⇒ đồng bộ `fr.pc` và rơi về đường chuẩn `Th::exec`.
#[inline(always)]
pub(super) fn preflight(vm: &Vm<'_>, steps_n: usize, w: u32) -> bool {
    let next_steps = vm.steps + steps_n;
    if next_steps > vm.safety_fuel {
        return false;
    }
    if vm.deadline.is_some() && ((vm.steps >> 12) != (next_steps >> 12) || (vm.steps & 0xFFF) == 0)
    {
        return false;
    }
    if w != 0 && (w as i64) > vm.budget_remaining {
        return false;
    }
    true
}

#[inline(always)]
pub(super) fn commit(vm: &mut Vm<'_>, steps_n: usize, w: u32) {
    vm.steps += steps_n;
    if w != 0 {
        vm.budget_remaining -= w as i64;
        vm.budget_used += w as i64;
    }
}

#[inline(always)]
pub(super) fn track_dinh(vm: &mut Vm<'_>, st_len: usize, st_base: usize) {
    let d = st_len.saturating_sub(st_base);
    if d > vm.dinh {
        vm.dinh = d;
    }
}

/// Kết quả thoát khỏi vòng lặp nhanh `exec_fast_loop`.
pub(crate) enum FastLoopExit {
    /// Hàm gốc (`frames` rỗng) đã `Return` giá trị cuối.
    ReturnRoot(Value),
    /// **ST-860**: lỗi/trap phát sinh giữa FastOp (callback stream) — truyền thẳng lên
    /// `Th::exec`, không chạy lại hiệu ứng phụ.
    Trap(vis_core::trap::Abort),
    /// Rơi về vòng lặp chuẩn `Th::exec` (đã đồng bộ `fr.pc`).
    Fallback,
}

/// Chạy liên tiếp các `FastOp` trong một vòng lặp gọn (giữ `fi, pc, lb, ll, st_base` trong thanh
/// ghi CPU), chỉ quay lại `Th::exec` khi gặp lệnh thường, ngoại lệ hoặc sắp chạm giới hạn.
#[inline]
pub(crate) fn exec_fast_loop(th: &mut Th<'_>, vm: &mut Vm<'_>) -> FastLoopExit {
    let Some(fr) = th.frames.last() else {
        return FastLoopExit::Fallback;
    };
    let mut fi = fr.fi as usize;
    let mut pc = fr.pc;
    let mut lb = fr.local_base;
    let mut ll = fr.local_len;
    let mut st_base = fr.st_base;
    let mut has_loop_ends = fr.has_loop_ends();
    let mut has_writeback = fr.has_writeback();
    // **ST-582 F11 (VD-653)**: buffer khoá dùng lại cho F5/F7, bỏ cấp phát `String` mỗi vòng.
    // **ST-861**: tạo lười `String::new()` — mỗi lần vào lại `exec_fast_loop` sau lệnh chậm
    // (vd 7 `CallBuiltin`/vòng của `str_transform`) trước đây cấp+free 64 B vô ích vì vòng
    // không dùng F5/F7; lần dùng đầu tự cấp và giữ dung lượng cho các lần sau.
    let mut scratch_khoa = String::new();
    // **ST-861**: đệm độ sâu scope cho `CallLocalSubConst` (fib_rec) — chỉ phụ thuộc owner,
    // không đổi giữa các lời gọi nội bộ trong vòng fast; vô hiệu sau nhánh stream (callback host).
    let mut scope_base_cache: Option<usize> = None;

    macro_rules! fast_return {
        ($val:expr) => {{
            let popped = th.frames.pop().expect("khung");
            super::fast_stream::thu_gon(th, popped.local_base, popped.st_base, popped.iter_base);
            if th.frames.is_empty() {
                return FastLoopExit::ReturnRoot($val);
            }
            th.st.push($val);
            let caller = th.frames.last().expect("khung cha");
            fi = caller.fi as usize;
            pc = caller.pc;
            lb = caller.local_base;
            ll = caller.local_len;
            st_base = caller.st_base;
            has_loop_ends = caller.has_loop_ends();
            has_writeback = caller.has_writeback();
            track_dinh(vm, th.st.len(), st_base);
            continue;
        }};
    }

    macro_rules! fast_jump {
        ($target:expr) => {{
            let t = $target as usize;
            if has_loop_ends {
                th.dat_pc(t);
            }
            pc = t;
            continue;
        }};
    }

    loop {
        let op = match vm.fast_code.get(fi).and_then(|v| v.get(pc)) {
            Some(&o) if !matches!(o, FastOp::None) => o,
            _ => break,
        };
        match op {
            FastOp::None => break,
            FastOp::Jump { target, w } => {
                if !preflight(vm, 1, w) {
                    break;
                }
                commit(vm, 1, w);
                fast_jump!(target);
            }
            FastOp::ConstInt { c, w } => {
                if !preflight(vm, 1, w) {
                    break;
                }
                commit(vm, 1, w);
                pc += 1;
                th.st.push(Value::Int(c));
                track_dinh(vm, th.st.len(), st_base);
            }
            FastOp::MoveLocal { dst, src, w } => {
                if (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 2, w) {
                    break;
                }
                let v = th.locals[lb + src as usize].clone();
                th.locals[lb + dst as usize] = v;
                commit(vm, 2, w);
                pc += 2;
            }
            FastOp::NopLocalPop { src, w } => {
                if (src as usize) >= ll || !preflight(vm, 2, w) {
                    break;
                }
                commit(vm, 2, w);
                pc += 2;
            }
            FastOp::RetLocal { src, w } => {
                if (src as usize) >= ll || has_writeback || !preflight(vm, 2, w) {
                    break;
                }
                let v = th.locals[lb + src as usize].clone();
                commit(vm, 2, w);
                fast_return!(v);
            }
            FastOp::BinAddRet { w } => {
                if has_writeback || th.st.len() < st_base + 2 || !preflight(vm, 2, w) {
                    break;
                }
                let top = th.st.len();
                let (Value::Int(a), Value::Int(b)) = (&th.st[top - 2], &th.st[top - 1]) else {
                    break;
                };
                let Some(res) = a.checked_add(*b) else {
                    break;
                };
                commit(vm, 2, w);
                fast_return!(Value::Int(res));
            }
            FastOp::SkipDeadCapturePrologue { len, min_cap, w } => {
                let cap_len = th.frames.last().expect("khung").captured().len();
                if cap_len < min_cap as usize || !preflight(vm, len as usize, w) {
                    break;
                }
                commit(vm, len as usize, w);
                pc += len as usize;
            }
            FastOp::ListPushLocal { list, val, len, w } => {
                if (list as usize) >= ll || (val as usize) >= ll || !preflight(vm, len as usize, w)
                {
                    break;
                }
                if !matches!(th.locals[lb + list as usize], Value::List(_)) {
                    break;
                }
                let v = th.locals[lb + val as usize].clone();
                if let Value::List(ref mut rc) = th.locals[lb + list as usize] {
                    Rc::make_mut(rc).push(v);
                }
                commit(vm, len as usize, w);
                pc += len as usize;
            }
            FastOp::ListPushConstBool { list, val, len, w } => {
                if (list as usize) >= ll || !preflight(vm, len as usize, w) {
                    break;
                }
                if let Value::List(ref mut rc) = th.locals[lb + list as usize] {
                    Rc::make_mut(rc).push(Value::Bool(val));
                } else {
                    break;
                }
                commit(vm, len as usize, w);
                pc += len as usize;
            }
            FastOp::MulLocalLocalRet { a, b, w } => {
                if has_writeback || (a as usize) >= ll || (b as usize) >= ll || !preflight(vm, 4, w)
                {
                    break;
                }
                let (Value::Int(x), Value::Int(y)) =
                    (&th.locals[lb + a as usize], &th.locals[lb + b as usize])
                else {
                    break;
                };
                let Some(res) = x.checked_mul(*y) else {
                    break;
                };
                commit(vm, 4, w);
                fast_return!(Value::Int(res));
            }
            FastOp::RemLocalConstEqConstRet { a, mod_c, eq_c, w } => {
                if has_writeback || (a as usize) >= ll || !preflight(vm, 6, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + a as usize] else {
                    break;
                };
                if x < 0 {
                    break;
                }
                let ok = (x % mod_c) == eq_c;
                commit(vm, 6, w);
                fast_return!(Value::Bool(ok));
            }
            FastOp::FieldLocalRet { a, field_const, w } => {
                if has_writeback || (a as usize) >= ll || !preflight(vm, 3, w) {
                    break;
                }
                let Value::Record(ref rec) = th.locals[lb + a as usize] else {
                    break;
                };
                let Some(c) = vm.m.consts.get(field_const as usize) else {
                    break;
                };
                let ten = if c.kind == 5 {
                    c.text.trim_matches('"')
                } else {
                    c.text.as_str()
                };
                let Some((_, val)) = rec.fields.iter().find(|(k, _)| k == ten) else {
                    break;
                };
                let v = val.clone();
                commit(vm, 3, w);
                fast_return!(v);
            }
            FastOp::SubLocalConst { a, c, w } => {
                if (a as usize) >= ll || !preflight(vm, 3, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + a as usize] else {
                    break;
                };
                let Some(res) = x.checked_sub(c) else {
                    break;
                };
                commit(vm, 3, w);
                pc += 3;
                th.st.push(Value::Int(res));
                track_dinh(vm, th.st.len(), st_base);
            }
            FastOp::AddLocalConstAssign { dst, src, c, w } => {
                if (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 4, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + src as usize] else {
                    break;
                };
                let Some(res) = x.checked_add(c) else {
                    break;
                };
                th.locals[lb + dst as usize] = Value::Int(res);
                commit(vm, 4, w);
                pc += 4;
            }
            FastOp::StrAppendConstLocal { dst, ci, w } => {
                if (dst as usize) >= ll || has_writeback || !preflight(vm, 4, w) {
                    break;
                }
                let Some(Some(Ok(Value::Str(text)))) = vm.decoded_consts.get(ci as usize) else {
                    break;
                };
                let ok = match &mut th.locals[lb + dst as usize] {
                    Value::Str(s) => {
                        s.push_str(text);
                        true
                    }
                    _ => false,
                };
                if !ok {
                    break;
                }
                commit(vm, 4, w);
                pc += 4;
            }
            FastOp::AddLocalLocalAssign { dst, a, b, w } => {
                if (a as usize) >= ll
                    || (b as usize) >= ll
                    || (dst as usize) >= ll
                    || !preflight(vm, 4, w)
                {
                    break;
                }
                // **ST-613 (VD-680)**: `s = s + t` (t là biến) nối **tại chỗ**. Trước đây
                // nhánh này chỉ xử lý `Int` nên chuỗi rơi về đường tổng quát clone mỗi vòng
                // (O(n²), ~21 s/1e6). Chỉ nhận khi đích trùng nguồn trái và hai nguồn khác
                // nhau; `Value::Str` sở hữu `String` nên không có alias. `has_writeback`
                // (closure đang chờ ghi) ⇒ nhường đường cũ như `StrAppendConstLocal`.
                if dst == a && a != b && !has_writeback {
                    if let Value::Str(y) = &th.locals[lb + b as usize] {
                        let y = y.clone();
                        if let Value::Str(s) = &mut th.locals[lb + dst as usize] {
                            s.push_str(&y);
                            commit(vm, 4, w);
                            pc += 4;
                            continue;
                        }
                    }
                }
                let (Value::Int(x), Value::Int(y)) =
                    (&th.locals[lb + a as usize], &th.locals[lb + b as usize])
                else {
                    break;
                };
                let Some(res) = x.checked_add(*y) else {
                    break;
                };
                th.locals[lb + dst as usize] = Value::Int(res);
                commit(vm, 4, w);
                pc += 4;
            }
            FastOp::AddModLocalAssign { dst, a, b, m, w } => {
                if (a as usize) >= ll
                    || (b as usize) >= ll
                    || (m as usize) >= ll
                    || (dst as usize) >= ll
                    || !preflight(vm, 6, w)
                {
                    break;
                }
                let (Value::Int(x), Value::Int(y), Value::Int(mv)) = (
                    &th.locals[lb + a as usize],
                    &th.locals[lb + b as usize],
                    &th.locals[lb + m as usize],
                ) else {
                    break;
                };
                let Some(s) = x.checked_add(*y) else {
                    break;
                };
                if s < 0 || *mv <= 0 {
                    break;
                }
                th.locals[lb + dst as usize] = Value::Int(s % *mv);
                commit(vm, 6, w);
                pc += 6;
            }
            FastOp::MulRemConstAssign {
                dst,
                src,
                mul_c,
                mod_c,
                w,
            } => {
                if (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 6, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + src as usize] else {
                    break;
                };
                let Some(p) = x.checked_mul(mul_c) else {
                    break;
                };
                if p < 0 {
                    break;
                }
                th.locals[lb + dst as usize] = Value::Int(p % mod_c);
                commit(vm, 6, w);
                pc += 6;
            }
            FastOp::CmpLocalLocalJumpFalse {
                a,
                b,
                op,
                target,
                w,
            } => {
                if (a as usize) >= ll || (b as usize) >= ll || !preflight(vm, 4, w) {
                    break;
                }
                let (Value::Int(x), Value::Int(y)) =
                    (&th.locals[lb + a as usize], &th.locals[lb + b as usize])
                else {
                    break;
                };
                let ok = op.eval(*x, *y);
                commit(vm, 4, w);
                if ok {
                    pc += 4;
                } else {
                    fast_jump!(target);
                }
            }
            FastOp::CmpLocalConstJumpFalse {
                a,
                c,
                op,
                target,
                w,
            } => {
                if (a as usize) >= ll || !preflight(vm, 4, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + a as usize] else {
                    break;
                };
                let ok = op.eval(x, c);
                commit(vm, 4, w);
                if ok {
                    pc += 4;
                } else {
                    fast_jump!(target);
                }
            }
            FastOp::CmpLocalConstRetLocalOrCallSub1 {
                a,
                c,
                op,
                callee,
                nlocals,
                w_true,
                w_false,
            } => {
                if (a as usize) >= ll {
                    break;
                }
                let Value::Int(x) = th.locals[lb + a as usize] else {
                    break;
                };
                if op.eval(x, c) {
                    if has_writeback || !preflight(vm, 6, w_true) {
                        break;
                    }
                    let v = Value::Int(x);
                    commit(vm, 6, w_true);
                    fast_return!(v);
                } else {
                    if th.frames.len() + vm.depth + 1 >= MAX_FRAMES || !preflight(vm, 8, w_false) {
                        break;
                    }
                    let Some(arg) = x.checked_sub(1) else {
                        break;
                    };
                    commit(vm, 8, w_false);
                    th.frames.last_mut().expect("khung").pc = pc + 11;
                    let new_lb = th.locals.len();
                    let nl = nlocals as usize;
                    th.locals.push(Value::Int(arg));
                    if nl > 1 {
                        th.locals.resize(new_lb + nl, Value::Unit);
                    }
                    let new_st_base = th.st.len();
                    let iter_base = th.iters.len();
                    let scope_base = match scope_base_cache {
                        Some(v) => v,
                        None => {
                            let sb = {
                                let sch = vm.sched.borrow();
                                sch.scope_depth(sch.scope_owner())
                            };
                            scope_base_cache = Some(sb);
                            sb
                        }
                    };
                    push_frame_goi(th, callee, new_lb, nl, new_st_base, iter_base, scope_base);
                    fi = callee as usize;
                    pc = 0;
                    lb = new_lb;
                    ll = nl;
                    st_base = new_st_base;
                    has_loop_ends = false;
                    has_writeback = false;
                }
            }
            FastOp::RemLocalConstEqZeroJumpFalse { a, c, target, w } => {
                if (a as usize) >= ll || !preflight(vm, 6, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + a as usize] else {
                    break;
                };
                if x < 0 {
                    break;
                }
                let ok = (x % c) == 0;
                commit(vm, 6, w);
                if ok {
                    pc += 6;
                } else {
                    fast_jump!(target);
                }
            }
            FastOp::CallLocalSubConst {
                fi: callee,
                nlocals,
                a,
                c,
                w,
            } => {
                if (a as usize) >= ll
                    || th.frames.len() + vm.depth + 1 >= MAX_FRAMES
                    || !preflight(vm, 4, w)
                {
                    break;
                }
                let Value::Int(x) = th.locals[lb + a as usize] else {
                    break;
                };
                let Some(arg) = x.checked_sub(c) else {
                    break;
                };
                commit(vm, 4, w);
                th.frames.last_mut().expect("khung").pc = pc + 4;
                let new_lb = th.locals.len();
                let nl = nlocals as usize;
                th.locals.push(Value::Int(arg));
                if nl > 1 {
                    th.locals.resize(new_lb + nl, Value::Unit);
                }
                let new_st_base = th.st.len();
                let iter_base = th.iters.len();
                let scope_base = match scope_base_cache {
                    Some(v) => v,
                    None => {
                        let sb = {
                            let sch = vm.sched.borrow();
                            sch.scope_depth(sch.scope_owner())
                        };
                        scope_base_cache = Some(sb);
                        sb
                    }
                };
                push_frame_goi(th, callee, new_lb, nl, new_st_base, iter_base, scope_base);
                fi = callee as usize;
                pc = 0;
                lb = new_lb;
                ll = nl;
                st_base = new_st_base;
                has_loop_ends = false;
                has_writeback = false;
            }
            FastOp::IndexListLocalJumpFalse {
                list,
                idx,
                target,
                w,
            } => {
                if (list as usize) >= ll || (idx as usize) >= ll || !preflight(vm, 4, w) {
                    break;
                }
                let ok = match (
                    &th.locals[lb + list as usize],
                    &th.locals[lb + idx as usize],
                ) {
                    (Value::List(xs), Value::Int(i)) if *i >= 0 => match xs.get(*i as usize) {
                        Some(Value::Bool(b)) => *b,
                        _ => break,
                    },
                    _ => break,
                };
                commit(vm, 4, w);
                if ok {
                    pc += 4;
                } else {
                    fast_jump!(target);
                }
            }
            FastOp::SetListLocalConstBool { list, idx, val, w } => {
                if (list as usize) >= ll || (idx as usize) >= ll || !preflight(vm, 5, w) {
                    break;
                }
                let Value::Int(i) = th.locals[lb + idx as usize] else {
                    break;
                };
                if i < 0 {
                    break;
                }
                let i = i as usize;
                match &mut th.locals[lb + list as usize] {
                    Value::List(rc) if i < rc.len() => {
                        Rc::make_mut(rc)[i] = Value::Bool(val);
                    }
                    _ => break,
                }
                commit(vm, 5, w);
                pc += 5;
            }
            FastOp::RotateLocalAssign {
                b_src,
                a_dst,
                t_src,
                b_dst,
                w,
            } => {
                if has_writeback
                    || (b_src as usize) >= ll
                    || (a_dst as usize) >= ll
                    || (t_src as usize) >= ll
                    || (b_dst as usize) >= ll
                    || !preflight(vm, 4, w)
                {
                    break;
                }
                let vb = th.locals[lb + b_src as usize].clone();
                let vt = th.locals[lb + t_src as usize].clone();
                th.locals[lb + a_dst as usize] = vb;
                th.locals[lb + b_dst as usize] = vt;
                commit(vm, 4, w);
                pc += 4;
            }
            FastOp::UnwrapOrConstInt { c, w } => {
                if !preflight(vm, 6, w) {
                    break;
                }
                let Some(top) = th.st.last() else {
                    break;
                };
                let moi = if let Some(v) = top.opt_payload() {
                    v.clone()
                } else if top.is_none() {
                    Value::Int(c)
                } else {
                    // Không phải Option: để đường chuẩn chạy `UnwrapOpt` giữ đúng trap.
                    break;
                };
                if let Some(slot) = th.st.last_mut() {
                    *slot = moi;
                }
                commit(vm, 6, w);
                pc += 6;
            }
            o @ FastOp::IncGlobalListIndexLocalConst { .. } => {
                if !super::fast_ops::inc_global_list_index(th, vm, lb, ll, has_writeback, o) {
                    break;
                }
                pc += 9;
            }
            o @ FastOp::AddMapIndexInterpRemAssignToSlot { .. } => {
                if !super::fast_ops::add_map_index_interp_rem(
                    th,
                    vm,
                    lb,
                    ll,
                    has_writeback,
                    &mut scratch_khoa,
                    o,
                ) {
                    break;
                }
                pc += 10;
            }
            FastOp::AddListIndexToSlot {
                list,
                idx,
                acc,
                list_global,
                acc_global,
                w,
            } => {
                if has_writeback || (idx as usize) >= ll || !preflight(vm, 6, w) {
                    break;
                }
                let i = match th.locals[lb + idx as usize] {
                    Value::Int(i) if i >= 0 => i as usize,
                    _ => break,
                };
                // Đọc phần tử list (không sửa list).
                let phan_tu = if list_global {
                    let gi = match (list as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
                        Some(g) if g < vm.globals.len() => g,
                        _ => break,
                    };
                    match vm.globals[gi].as_ref() {
                        Some(Value::List(rc)) => match rc.get(i) {
                            Some(Value::Int(x)) => *x,
                            _ => break,
                        },
                        _ => break,
                    }
                } else {
                    if (list as usize) >= ll {
                        break;
                    }
                    match &th.locals[lb + list as usize] {
                        Value::List(rc) => match rc.get(i) {
                            Some(Value::Int(x)) => *x,
                            _ => break,
                        },
                        _ => break,
                    }
                };
                let hien_tai = if acc_global {
                    let gi = match (acc as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
                        Some(g) if g < vm.globals.len() => g,
                        _ => break,
                    };
                    match vm.globals[gi].as_ref() {
                        Some(Value::Int(x)) => *x,
                        _ => break,
                    }
                } else {
                    if (acc as usize) >= ll {
                        break;
                    }
                    match &th.locals[lb + acc as usize] {
                        Value::Int(x) => *x,
                        _ => break,
                    }
                };
                let Some(moi) = hien_tai.checked_add(phan_tu) else {
                    break;
                };
                if acc_global {
                    let gi = (acc - GLOBAL_SLOT_BASE) as usize;
                    vm.globals[gi] = Some(Value::Int(moi));
                } else {
                    th.locals[lb + acc as usize] = Value::Int(moi);
                }
                commit(vm, 6, w);
                pc += 6;
            }
            FastOp::SetListStrideConstBool {
                list,
                idx,
                limit,
                step,
                val,
                w,
                w_exit,
            } => {
                // **Sóng 115** — thân vòng nằm trong hàm `#[inline(never)]` riêng: nhúng
                // thẳng vào `exec_fast_loop` làm phình mã vòng dispatch, đo được hồi quy
                // ~11% trên `fib_rec` (icache); tách ra giữ vòng nóng gọn.
                if !super::fast_ops::stride_const_bool(
                    th,
                    vm,
                    lb,
                    ll,
                    has_loop_ends,
                    has_writeback,
                    list,
                    idx,
                    limit,
                    step,
                    val,
                    w,
                    w_exit,
                ) {
                    break;
                }
                pc += 14;
            }
            o @ FastOp::SetAddIncLoop { .. } => {
                if !super::fast_ops::set_add_inc_loop(
                    th,
                    vm,
                    lb,
                    ll,
                    has_loop_ends,
                    has_writeback,
                    o,
                ) {
                    break;
                }
                pc += 13;
            }
            o @ FastOp::SetHasIncCountLoop { .. } => {
                if !super::fast_ops::set_has_inc_count_loop(
                    th,
                    vm,
                    lb,
                    ll,
                    has_loop_ends,
                    has_writeback,
                    o,
                ) {
                    break;
                }
                pc += 18;
            }
            FastOp::SetAddLocal { set, val, w } => {
                if (set as usize) >= ll || (val as usize) >= ll || !preflight(vm, 4, w) {
                    break;
                }
                let v = th.locals[lb + val as usize].clone();
                let Value::Set(ref mut rc) = th.locals[lb + set as usize] else {
                    break;
                };
                Rc::make_mut(rc).insert(v);
                commit(vm, 4, w);
                pc += 4;
            }
            FastOp::SetHasLocalJumpFalse {
                set,
                key,
                target,
                w,
            } => {
                if (set as usize) >= ll || (key as usize) >= ll || !preflight(vm, 4, w) {
                    break;
                }
                let ok = match (&th.locals[lb + set as usize], &th.locals[lb + key as usize]) {
                    (Value::Set(s), v) => s.contains(v),
                    _ => break,
                };
                commit(vm, 4, w);
                if ok {
                    pc += 4;
                } else {
                    fast_jump!(target);
                }
            }
            FastOp::RemLocalConstAssign { dst, src, c, w } => {
                if (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 4, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + src as usize] else {
                    break;
                };
                if x < 0 {
                    break;
                }
                th.locals[lb + dst as usize] = Value::Int(x % c);
                commit(vm, 4, w);
                pc += 4;
            }
            FastOp::DivRemConstAssign {
                dst,
                src,
                div_c,
                mod_c,
                w,
            } => {
                if (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 6, w) {
                    break;
                }
                let Value::Int(x) = th.locals[lb + src as usize] else {
                    break;
                };
                if x < 0 {
                    break;
                }
                th.locals[lb + dst as usize] = Value::Int((x / div_c) % mod_c);
                commit(vm, 6, w);
                pc += 6;
            }
            FastOp::AddModConstAssign {
                dst,
                a,
                b,
                mod_c,
                w,
            } => {
                if (a as usize) >= ll
                    || (b as usize) >= ll
                    || (dst as usize) >= ll
                    || !preflight(vm, 6, w)
                {
                    break;
                }
                let (Value::Int(x), Value::Int(y)) =
                    (&th.locals[lb + a as usize], &th.locals[lb + b as usize])
                else {
                    break;
                };
                let Some(s) = x.checked_add(*y) else {
                    break;
                };
                if s < 0 {
                    break;
                }
                th.locals[lb + dst as usize] = Value::Int(s % mod_c);
                commit(vm, 6, w);
                pc += 6;
            }
            o @ FastOp::MapGetInterpAddAssignToSlot { .. } => {
                if !super::fast_ops::map_get_interp_add(
                    th,
                    vm,
                    lb,
                    ll,
                    has_writeback,
                    &mut scratch_khoa,
                    o,
                ) {
                    break;
                }
                pc += 13;
            }
            o @ FastOp::MapGetInterpRemAddAssignToSlot { .. } => {
                if !super::fast_ops::map_get_interp_rem_add(th, vm, lb, ll, has_writeback, o) {
                    break;
                }
                pc += 18;
            }
            FastOp::MapGetCoalesceInt {
                map,
                key,
                def,
                w_hit,
                w_miss,
            } => {
                if (map as usize) >= ll || (key as usize) >= ll {
                    break;
                }
                let Value::Map(ref m) = th.locals[lb + map as usize] else {
                    break;
                };
                let found = m.get(&th.locals[lb + key as usize]).cloned();
                let w = if found.is_some() { w_hit } else { w_miss };
                if !preflight(vm, 7, w) {
                    break;
                }
                commit(vm, 7, w);
                pc += 9;
                th.st.push(found.unwrap_or(Value::Int(def)));
                track_dinh(vm, th.st.len(), st_base);
            }
            o @ FastOp::StrUnaryLocalAssign { .. } => {
                if !super::fast_ops::str_unary_assign(th, vm, lb, ll, has_writeback, o) {
                    break;
                }
                pc += 3;
            }
            o @ FastOp::StrReplaceLocalConstAssign { .. } => {
                if !super::fast_ops::str_replace_assign(th, vm, lb, ll, has_writeback, o) {
                    break;
                }
                pc += 5;
            }
            o @ FastOp::StrSplitJoinLocalConstAssign { .. } => {
                if !super::fast_ops::str_split_join_assign(th, vm, lb, ll, has_writeback, o) {
                    break;
                }
                pc += 8;
            }
            FastOp::IterNextStoreLocal { s_dst, w } => {
                use super::fast_stream::IterNext;
                let ctx = (fi, pc, s_dst, w, lb, ll, st_base, has_loop_ends);
                let st = super::fast_stream::iter_next_store(th, vm, ctx);
                scope_base_cache = None;
                match st {
                    IterNext::Got => {
                        pc += 2;
                        continue;
                    }
                    IterNext::Jump(t) => {
                        pc = t;
                        continue;
                    }
                    IterNext::Fallback => break,
                    IterNext::Trap(a) => return FastLoopExit::Trap(a),
                }
            }
        }
    }

    if let Some(fr) = th.frames.last_mut() {
        fr.pc = pc;
    }
    FastLoopExit::Fallback
}
