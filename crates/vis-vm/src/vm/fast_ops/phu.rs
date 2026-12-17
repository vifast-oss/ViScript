// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — arm lạnh MapGetInterp* tách cơ cấu từ `fast_ops.rs` (giữ `#[inline(never)]`).
use super::*;

/// **ST-861a** — arm lạnh `MapGetInterpAddAssignToSlot` (F7) tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn map_get_interp_add(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    scratch_khoa: &mut String,
    op: FastOp,
) -> bool {
    let FastOp::MapGetInterpAddAssignToSlot {
        map,
        key,
        acc,
        map_global,
        acc_global,
        def,
        w_hit,
        w_miss,
    } = op
    else {
        return false;
    };
    if has_writeback || (key as usize) >= ll {
        return false;
    }
    let Value::Int(k) = th.locals[lb + key as usize] else {
        return false;
    };
    scratch_khoa.clear();
    push_i64(scratch_khoa, k);
    let found = {
        let mv = if map_global {
            let gi = match (map as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
                Some(g) if g < vm.globals.len() => g,
                _ => return false,
            };
            match vm.globals[gi].as_ref() {
                Some(v) => v,
                None => return false,
            }
        } else {
            if (map as usize) >= ll {
                return false;
            }
            &th.locals[lb + map as usize]
        };
        let Value::Map(ref m) = mv else {
            return false;
        };
        // **ST-568 (VD-645)**: tra thẳng khoá `&str`, không dựng `Value::Str` mỗi vòng.
        m.get_str(scratch_khoa.as_str()).cloned()
    };
    let phan_tu = match found.as_ref() {
        Some(Value::Int(v)) => *v,
        Some(_) => return false,
        None => def,
    };
    let w = if found.is_some() { w_hit } else { w_miss };
    if !preflight(vm, 11, w) {
        return false;
    }
    let cur = if acc_global {
        let gi = match (acc as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
            Some(g) if g < vm.globals.len() => g,
            _ => return false,
        };
        match vm.globals[gi].as_ref() {
            Some(Value::Int(x)) => *x,
            _ => return false,
        }
    } else {
        if (acc as usize) >= ll {
            return false;
        }
        match &th.locals[lb + acc as usize] {
            Value::Int(x) => *x,
            _ => return false,
        }
    };
    let Some(moi) = cur.checked_add(phan_tu) else {
        return false;
    };
    if acc_global {
        let gi = (acc - GLOBAL_SLOT_BASE) as usize;
        vm.globals[gi] = Some(Value::Int(moi));
    } else {
        th.locals[lb + acc as usize] = Value::Int(moi);
    }
    commit(vm, 11, w);
    true
}

/// **ST-861a** — arm lạnh `MapGetInterpRemAddAssignToSlot` (F6) tách khỏi vòng dispatch.
#[inline(never)]
pub(crate) fn map_get_interp_rem_add(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::MapGetInterpRemAddAssignToSlot {
        x,
        n,
        key: key_slot,
        map,
        acc,
        ci,
        def,
        w_hit,
        w_miss,
    } = op
    else {
        return false;
    };
    if has_writeback
        || (x as usize) >= ll
        || (n as usize) >= ll
        || (key_slot as usize) >= ll
        || (map as usize) >= ll
        || (acc as usize) >= ll
    {
        return false;
    }
    let (xv, nv) = match (&th.locals[lb + x as usize], &th.locals[lb + n as usize]) {
        (Value::Int(x), Value::Int(n)) if *x >= 0 && *n > 0 => (*x, *n),
        _ => return false,
    };
    let Some(Some(Ok(Value::Str(prefix)))) = vm.decoded_consts.get(ci as usize) else {
        return false;
    };
    let mut khoa = String::with_capacity(prefix.len() + 20);
    khoa.push_str(prefix);
    push_i64(&mut khoa, xv % nv);
    let found = {
        let Value::Map(ref m) = th.locals[lb + map as usize] else {
            return false;
        };
        // **ST-568 (VD-645)**: tra thẳng khoá `&str`, không dựng `Value::Str` mỗi vòng.
        m.get_str(&khoa).cloned()
    };
    let phan_tu = match found.as_ref() {
        Some(Value::Int(v)) => *v,
        Some(_) => return false,
        None => def,
    };
    let w = if found.is_some() { w_hit } else { w_miss };
    if !preflight(vm, 16, w) {
        return false;
    }
    let Value::Int(cur) = th.locals[lb + acc as usize] else {
        return false;
    };
    let Some(moi) = cur.checked_add(phan_tu) else {
        return false;
    };
    th.locals[lb + key_slot as usize] = Value::Str(khoa);
    th.locals[lb + acc as usize] = Value::Int(moi);
    commit(vm, 16, w);
    true
}

/// **ST-1241** — arm lạnh `AddListIndexToSlot` tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_list_index_to_slot(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::AddListIndexToSlot {
        list,
        idx,
        acc,
        list_global,
        acc_global,
        w,
    } = op
    else {
        return false;
    };
    if has_writeback || (idx as usize) >= ll || !preflight(vm, 6, w) {
        return false;
    }
    let i = match th.locals[lb + idx as usize] {
        Value::Int(i) if i >= 0 => i as usize,
        _ => return false,
    };
    let phan_tu = if list_global {
        let gi = match (list as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
            Some(g) if g < vm.globals.len() => g,
            _ => return false,
        };
        match vm.globals[gi].as_ref() {
            Some(Value::List(rc)) => match rc.get(i) {
                Some(Value::Int(x)) => *x,
                _ => return false,
            },
            _ => return false,
        }
    } else {
        if (list as usize) >= ll {
            return false;
        }
        match &th.locals[lb + list as usize] {
            Value::List(rc) => match rc.get(i) {
                Some(Value::Int(x)) => *x,
                _ => return false,
            },
            _ => return false,
        }
    };
    let hien_tai = if acc_global {
        let gi = match (acc as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
            Some(g) if g < vm.globals.len() => g,
            _ => return false,
        };
        match vm.globals[gi].as_ref() {
            Some(Value::Int(x)) => *x,
            _ => return false,
        }
    } else {
        if (acc as usize) >= ll {
            return false;
        }
        match &th.locals[lb + acc as usize] {
            Value::Int(x) => *x,
            _ => return false,
        }
    };
    let Some(moi) = hien_tai.checked_add(phan_tu) else {
        return false;
    };
    if acc_global {
        let gi = (acc - GLOBAL_SLOT_BASE) as usize;
        vm.globals[gi] = Some(Value::Int(moi));
    } else {
        th.locals[lb + acc as usize] = Value::Int(moi);
    }
    commit(vm, 6, w);
    true
}

/// **ST-1241** — arm lạnh `RemLocalConstAssign` tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn rem_local_const_assign(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    dst: u16,
    src: u16,
    c: i64,
    w: u32,
) -> bool {
    if (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 4, w) {
        return false;
    }
    let Value::Int(x) = th.locals[lb + src as usize] else {
        return false;
    };
    if x < 0 {
        return false;
    }
    th.locals[lb + dst as usize] = Value::Int(x % c);
    commit(vm, 4, w);
    true
}

/// **ST-1241** — arm lạnh `DivRemConstAssign` tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn div_rem_const_assign(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    dst: u16,
    src: u16,
    div_c: i64,
    mod_c: i64,
    w: u32,
) -> bool {
    if (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 6, w) {
        return false;
    }
    let Value::Int(x) = th.locals[lb + src as usize] else {
        return false;
    };
    if x < 0 {
        return false;
    }
    th.locals[lb + dst as usize] = Value::Int((x / div_c) % mod_c);
    commit(vm, 6, w);
    true
}

/// **ST-1241** — arm lạnh `AddModConstAssign` tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_mod_const_assign(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    dst: u16,
    a: u16,
    b: u16,
    mod_c: i64,
    w: u32,
) -> bool {
    if (a as usize) >= ll || (b as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 6, w) {
        return false;
    }
    let (Value::Int(x), Value::Int(y)) = (&th.locals[lb + a as usize], &th.locals[lb + b as usize])
    else {
        return false;
    };
    let Some(s) = x.checked_add(*y) else {
        return false;
    };
    if s < 0 {
        return false;
    }
    th.locals[lb + dst as usize] = Value::Int(s % mod_c);
    commit(vm, 6, w);
    true
}

/// **ST-1241** — arm lạnh `MapGetCoalesceInt` tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn map_get_coalesce_int(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    map: u16,
    key: u16,
    def: i64,
    w_hit: u32,
    w_miss: u32,
    st_base: usize,
) -> bool {
    if (map as usize) >= ll || (key as usize) >= ll {
        return false;
    }
    let Value::Map(ref m) = th.locals[lb + map as usize] else {
        return false;
    };
    let found = m.get(&th.locals[lb + key as usize]).cloned();
    let w = if found.is_some() { w_hit } else { w_miss };
    if !preflight(vm, 7, w) {
        return false;
    }
    commit(vm, 7, w);
    th.st.push(found.unwrap_or(Value::Int(def)));
    track_dinh(vm, th.st.len(), st_base);
    true
}

/// **ST-1241** — arm lạnh `RotateLocalAssign` tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn rotate_local_assign(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::RotateLocalAssign {
        b_src,
        a_dst,
        t_src,
        b_dst,
        w,
    } = op
    else {
        return false;
    };
    if has_writeback
        || (b_src as usize) >= ll
        || (a_dst as usize) >= ll
        || (t_src as usize) >= ll
        || (b_dst as usize) >= ll
        || !preflight(vm, 4, w)
    {
        return false;
    }
    let vb = th.locals[lb + b_src as usize].clone();
    let vt = th.locals[lb + t_src as usize].clone();
    th.locals[lb + a_dst as usize] = vb;
    th.locals[lb + b_dst as usize] = vt;
    commit(vm, 4, w);
    true
}
