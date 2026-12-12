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
use super::{Frame, Th, Vm, MAX_FRAMES};

/// Kiểm tra nhanh `safety_fuel`, `deadline` và `budget_remaining` trước khi chạy `FastOp`.
/// Trả `false` ⇒ đồng bộ `fr.pc` và rơi về đường chuẩn `Th::exec`.
#[inline(always)]
fn preflight(vm: &Vm<'_>, steps_n: usize, w: u32) -> bool {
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
fn commit(vm: &mut Vm<'_>, steps_n: usize, w: u32) {
    vm.steps += steps_n;
    if w != 0 {
        vm.budget_remaining -= w as i64;
        vm.budget_used += w as i64;
    }
}

#[inline(always)]
fn track_dinh(vm: &mut Vm<'_>, st_len: usize, st_base: usize) {
    let d = st_len.saturating_sub(st_base);
    if d > vm.dinh {
        vm.dinh = d;
    }
}

/// **Sóng 115** — chạy vòng marking `idx` theo bước `step` cho `SetListStrideConstBool`.
/// Trả `true` khi đã chạy xong (kể cả điều kiện ra sai ngay từ đầu) và caller được `pc += 14`;
/// trả `false` khi phải rơi về đường chuẩn tại `pc` đầu mẫu (mọi vòng đã chạy vẫn được commit).
///
/// Không nhúng vào `exec_fast_loop`: thân vòng làm phình mã vòng dispatch, gây hồi quy icache
/// đo được trên benchmark gọi hàm (`fib_rec`).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn stride_const_bool(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_loop_ends: bool,
    has_writeback: bool,
    list: u16,
    idx: u16,
    limit: u16,
    step: u16,
    val: bool,
    w: u32,
    w_exit: u32,
) -> bool {
    if (list as usize) >= ll
        || (idx as usize) >= ll
        || (limit as usize) >= ll
        || (step as usize) >= ll
        || has_loop_ends
        || has_writeback
    {
        return false;
    }
    let (j, n, p) = match (
        &th.locals[lb + idx as usize],
        &th.locals[lb + limit as usize],
        &th.locals[lb + step as usize],
    ) {
        (Value::Int(j), Value::Int(n), Value::Int(p)) => (*j, *n, *p),
        _ => return false,
    };
    let mut j = j;
    // `p <= 0` giữ nguyên ngữ nghĩa đường chuẩn (vòng while có thể chạy tới fuel);
    // `j < 0` để đường chuẩn báo trap chỉ số âm đúng thông điệp.
    if p <= 0 || j < 0 {
        return false;
    }
    while j <= n {
        if !preflight(vm, 14, w) {
            return false;
        }
        let ok = match &mut th.locals[lb + list as usize] {
            Value::List(rc) if (j as usize) < rc.len() => {
                Rc::make_mut(rc)[j as usize] = Value::Bool(val);
                true
            }
            _ => false,
        };
        if !ok {
            return false;
        }
        let Some(next) = j.checked_add(p) else {
            return false;
        };
        th.locals[lb + idx as usize] = Value::Int(next);
        commit(vm, 14, w);
        j = next;
    }
    if !preflight(vm, 4, w_exit) {
        return false;
    }
    commit(vm, 4, w_exit);
    true
}

/// Kết quả thoát khỏi vòng lặp nhanh `exec_fast_loop`.
pub(crate) enum FastLoopExit {
    /// Hàm gốc (`frames` rỗng) đã `Return` giá trị cuối.
    ReturnRoot(Value),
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
    let mut scratch_khoa = String::with_capacity(64);

    macro_rules! fast_return {
        ($val:expr) => {{
            let popped = th.frames.pop().expect("khung");
            if th.iters.len() > popped.iter_base {
                th.iters.truncate(popped.iter_base);
            }
            th.locals.truncate(popped.local_base);
            th.st.truncate(popped.st_base);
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
                th.frames.push(Frame {
                    fi: callee,
                    pc: 0,
                    st_base: new_st_base,
                    local_base: new_lb,
                    local_len: nl,
                    iter_base,
                    extras: None,
                });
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
            FastOp::IncGlobalListIndexLocalConst { list, idx, c, w } => {
                if has_writeback || (idx as usize) >= ll || !preflight(vm, 9, w) {
                    break;
                }
                let i = match th.locals[lb + idx as usize] {
                    Value::Int(i) if i >= 0 => i as usize,
                    _ => break,
                };
                let gi = match (list as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
                    Some(g) if g < vm.globals.len() => g,
                    _ => break,
                };
                // Kiểm **trước** mọi ghi: sai ⇒ rơi về 9 lệnh gốc giữ nguyên trap/span.
                let cu = match vm.globals[gi].as_ref() {
                    Some(Value::List(rc)) if i < rc.len() => match &rc[i] {
                        Value::Int(x) => *x,
                        _ => break,
                    },
                    _ => break,
                };
                let Some(moi) = cu.checked_add(c) else {
                    break;
                };
                // take() tách Rc khỏi ô global ⇒ `make_mut` thấy unique khi không alias (O(1));
                // có alias thì clone đúng ngữ nghĩa giá trị (bản cũ giữ nguyên).
                let mut slot = vm.globals[gi].take();
                if let Some(Value::List(rc)) = slot.as_mut() {
                    Rc::make_mut(rc)[i] = Value::Int(moi);
                } else {
                    vm.globals[gi] = slot;
                    break;
                }
                vm.globals[gi] = slot;
                commit(vm, 9, w);
                pc += 9;
            }
            FastOp::AddMapIndexInterpRemAssignToSlot {
                map,
                idx,
                acc,
                ci,
                c,
                w,
            } => {
                if has_writeback
                    || (map as usize) >= ll
                    || (idx as usize) >= ll
                    || (acc as usize) >= ll
                    || !preflight(vm, 10, w)
                {
                    break;
                }
                let (j, c) = match (&th.locals[lb + idx as usize], c) {
                    (Value::Int(j), c) if *j >= 0 && c > 0 => (*j, c),
                    _ => break,
                };
                let Some(Some(Ok(Value::Str(prefix)))) = vm.decoded_consts.get(ci as usize) else {
                    break;
                };
                let phan_tu = {
                    let Value::Map(m) = &th.locals[lb + map as usize] else {
                        break;
                    };
                    scratch_khoa.clear();
                    scratch_khoa.push_str(prefix);
                    super::fast_ops::push_i64(&mut scratch_khoa, j % c);
                    // **ST-582 (VD-653)**: tra thẳng `&str` (như F6/F7), không dựng `Value::Str`.
                    match m.get_str(&scratch_khoa) {
                        Some(Value::Int(x)) => *x,
                        _ => break,
                    }
                };
                let Value::Int(cur) = th.locals[lb + acc as usize] else {
                    break;
                };
                let Some(moi) = cur.checked_add(phan_tu) else {
                    break;
                };
                th.locals[lb + acc as usize] = Value::Int(moi);
                commit(vm, 10, w);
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
                if !stride_const_bool(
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
            FastOp::MapGetInterpAddAssignToSlot {
                map,
                key,
                acc,
                map_global,
                acc_global,
                def,
                w_hit,
                w_miss,
            } => {
                if has_writeback || (key as usize) >= ll {
                    break;
                }
                let Value::Int(k) = th.locals[lb + key as usize] else {
                    break;
                };
                scratch_khoa.clear();
                super::fast_ops::push_i64(&mut scratch_khoa, k);
                let found = {
                    let mv = if map_global {
                        let gi = match (map as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
                            Some(g) if g < vm.globals.len() => g,
                            _ => break,
                        };
                        match vm.globals[gi].as_ref() {
                            Some(v) => v,
                            None => break,
                        }
                    } else {
                        if (map as usize) >= ll {
                            break;
                        }
                        &th.locals[lb + map as usize]
                    };
                    let Value::Map(ref m) = mv else {
                        break;
                    };
                    // **ST-568 (VD-645)**: tra thẳng khoá `&str`, không dựng `Value::Str` mỗi vòng.
                    m.get_str(&scratch_khoa).cloned()
                };
                let phan_tu = match found.as_ref() {
                    Some(Value::Int(v)) => *v,
                    Some(_) => break,
                    None => def,
                };
                let w = if found.is_some() { w_hit } else { w_miss };
                if !preflight(vm, 11, w) {
                    break;
                }
                let cur = if acc_global {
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
                let Some(moi) = cur.checked_add(phan_tu) else {
                    break;
                };
                if acc_global {
                    let gi = (acc - GLOBAL_SLOT_BASE) as usize;
                    vm.globals[gi] = Some(Value::Int(moi));
                } else {
                    th.locals[lb + acc as usize] = Value::Int(moi);
                }
                commit(vm, 11, w);
                pc += 13;
            }
            FastOp::MapGetInterpRemAddAssignToSlot {
                x,
                n,
                key: key_slot,
                map,
                acc,
                ci,
                def,
                w_hit,
                w_miss,
            } => {
                if has_writeback
                    || (x as usize) >= ll
                    || (n as usize) >= ll
                    || (key_slot as usize) >= ll
                    || (map as usize) >= ll
                    || (acc as usize) >= ll
                {
                    break;
                }
                let (xv, nv) = match (&th.locals[lb + x as usize], &th.locals[lb + n as usize]) {
                    (Value::Int(x), Value::Int(n)) if *x >= 0 && *n > 0 => (*x, *n),
                    _ => break,
                };
                let Some(Some(Ok(Value::Str(prefix)))) = vm.decoded_consts.get(ci as usize) else {
                    break;
                };
                let mut khoa = String::with_capacity(prefix.len() + 20);
                khoa.push_str(prefix);
                super::fast_ops::push_i64(&mut khoa, xv % nv);
                let found = {
                    let Value::Map(ref m) = th.locals[lb + map as usize] else {
                        break;
                    };
                    // **ST-568 (VD-645)**: tra thẳng khoá `&str`, không dựng `Value::Str` mỗi vòng.
                    m.get_str(&khoa).cloned()
                };
                let phan_tu = match found.as_ref() {
                    Some(Value::Int(v)) => *v,
                    Some(_) => break,
                    None => def,
                };
                let w = if found.is_some() { w_hit } else { w_miss };
                if !preflight(vm, 16, w) {
                    break;
                }
                let Value::Int(cur) = th.locals[lb + acc as usize] else {
                    break;
                };
                let Some(moi) = cur.checked_add(phan_tu) else {
                    break;
                };
                th.locals[lb + key_slot as usize] = Value::Str(khoa);
                th.locals[lb + acc as usize] = Value::Int(moi);
                commit(vm, 16, w);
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
            FastOp::IterNextStoreLocal { s_dst, w } => {
                if (s_dst as usize) >= ll || !preflight(vm, 2, w) {
                    break;
                }
                // Xem trước **không tiêu thụ**; biên/hết range ⇒ bail về đường chuẩn.
                let Some(v) = th.iters.last().and_then(|it| it.range_preview_nonneg()) else {
                    break;
                };
                if let Some(it) = th.iters.last_mut() {
                    it.range_advance();
                } else {
                    break;
                }
                commit(vm, 2, w);
                // Đường chuẩn `IterNext` đẩy giá trị lên stack trước `StoreLocal`: giữ
                // `max_stack_used` (dinh) đúng +1 như `MoveLocal`.
                track_dinh(vm, st_base + 1, st_base);
                th.locals[lb + s_dst as usize] = Value::Int(v);
                pc += 2;
            }
        }
    }

    if let Some(fr) = th.frames.last_mut() {
        fr.pc = pc;
    }
    FastLoopExit::Fallback
}
