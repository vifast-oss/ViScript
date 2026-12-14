// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-419a (VD-501)** — các đường nhanh (fast-path) cho vòng lặp thực thi `Th::exec`.
//!
//! Mọi đường nhanh tại đây giữ **100% tương đương ngữ nghĩa** (giá trị, CoW, mã/thông điệp trap,
//! `Span`) với đường tổng quát ở `vis_runtime`: mọi trường hợp ngoại lệ, sai kiểu, tràn số hoặc
//! ngoài biên đều trả `None` / `false` để `exec.rs` rơi về đường chậm chuẩn.
//! 0 `unsafe`, 0 phụ thuộc mới, 0 đổi VBC1.

use std::rc::Rc;

use vis_bytecode::{Func, GLOBAL_SLOT_BASE};
use vis_core::trap::R;
use vis_core::value::Value;
use vis_hir::hir::BinOp;
use vis_syntax::Span;

use super::fast_exec::{commit, preflight};
use super::fast_op::FastOp;
use super::{Frame, Th, Vm};

/// Dựng `Span` **lười** trên nhánh lạnh (trap/call/builtin) — loại bỏ dựng `Span` ở mọi lệnh.
#[cold]
#[inline(never)]
pub(super) fn span_at(f: &Func, pc: usize) -> Span {
    f.spans
        .get(pc)
        .map(|s| Span::new_file(s.file_id, s.start as usize, s.end as usize))
        .unwrap_or_else(|| Span::new(0, 0))
}

/// Fast-path toán tử hai ngôi cho cặp `(Value::Int, Value::Int)`.
/// Trả `None` khi sai kiểu, tràn số, chia 0, hoặc số âm ở `Rem`/`FloorDiv` (để rơi về
/// `builtin::bin` giữ đúng ngữ nghĩa chia/dư Python và thông điệp trap byte-exact).
#[inline(always)]
pub(super) fn fast_bin_int(op: BinOp, l: &Value, r: &Value) -> Option<Value> {
    let (Value::Int(a), Value::Int(b)) = (l, r) else {
        return None;
    };
    let (a, b) = (*a, *b);
    match op {
        BinOp::Add => a.checked_add(b).map(Value::Int),
        BinOp::Sub => a.checked_sub(b).map(Value::Int),
        BinOp::Mul => a.checked_mul(b).map(Value::Int),
        BinOp::Rem if a >= 0 && b > 0 => Some(Value::Int(a % b)),
        BinOp::FloorDiv if a >= 0 && b > 0 => Some(Value::Int(a / b)),
        BinOp::Lt => Some(Value::Bool(a < b)),
        BinOp::Le => Some(Value::Bool(a <= b)),
        BinOp::Gt => Some(Value::Bool(a > b)),
        BinOp::Ge => Some(Value::Bool(a >= b)),
        BinOp::Eq => Some(Value::Bool(a == b)),
        BinOp::Ne => Some(Value::Bool(a != b)),
        _ => None,
    }
}

/// Ghi số nguyên thập phân vào `s` **không** qua `core::fmt`.
///
/// **ST-421f (VD-504)**: đo `perf` trên `map_lookup` (100k lượt `"k{x % n}"`) thấy
/// `Formatter::pad_integral` + `<isize as Display>::fmt` + `fmt::write` ≈ **4,5% self-time** —
/// toàn bộ chỉ để in một `i64`. Đường này ghi chữ số vào mảng stack rồi `push_str` một lần;
/// kết quả **byte-identical** với `Display for i64` (kể cả `i64::MIN`, dấu `-`).
#[inline]
pub(super) fn push_i64(s: &mut String, v: i64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    let mut u: u128 = if v < 0 {
        (v as i128).unsigned_abs()
    } else {
        v as u64 as u128
    };
    loop {
        i -= 1;
        buf[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    if v < 0 {
        s.push('-');
    }
    s.push_str(std::str::from_utf8(&buf[i..]).expect("chữ số ASCII luôn là UTF-8 hợp lệ"));
}

/// Fast-path `Instr::Interp(n)`: đọc trực tiếp `n` phần tử cuối `st` (không cấp phát `Vec` từ
/// `pop_n`) và ghi thẳng vào một `String` duy nhất (giảm từ 4 heap alloc xuống 1 cho `"k{i}"`).
#[inline]
pub(super) fn fast_interp(st: &mut Vec<Value>, st_base: usize, n: usize) -> Option<Value> {
    if st.len() < st_base + n {
        return None;
    }
    let start = st.len() - n;
    // **ST-421f (VD-504)**: ước lượng **sát** sức chứa thay cho `n * 8` — `"{s}|{i}"` với `s` là
    // hex 64 B cần 69 B nhưng cấp 24 B ⇒ 2–3 lần `realloc` mỗi vòng (đo `perf` trên
    // `sha256_hash`: realloc 7%). Int lấy trần 20 chữ số nên không bao giờ phải nới.
    let mut cap = 0usize;
    for p in &st[start..] {
        cap += match p {
            Value::Str(x) | Value::Path(x) => x.len(),
            Value::Int(_) => 20,
            Value::Bool(_) => 5,
            Value::Char(_) => 4,
            _ => 16,
        };
    }
    let mut s = String::with_capacity(cap);
    for p in &st[start..] {
        match p {
            Value::Str(x) => s.push_str(x),
            Value::Int(i) => push_i64(&mut s, *i),
            Value::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
            // **ST-783**: cùng luật `show_char` với đường chậm — `"A{c}B"` in `A 'x' B` ở **cả**
            // interp và VM (trước đây fast-path đẩy ký tự trần nên VM in `AxB`).
            Value::Char(c) => s.push_str(&vis_core::value::show_char(*c)),
            Value::Path(x) => s.push_str(x),
            other => s.push_str(&other.show()),
        }
    }
    st.truncate(start);
    Some(Value::Str(s))
}

/// Fast-path `Instr::Index` cho `(Value::List, Value::Int)` trong biên.
/// Trả `true` nếu đã xử lý tại chỗ trên `st`; `false` ⇒ giữ nguyên `st` để rơi về đường chậm.
#[inline]
pub(super) fn try_fast_index(st: &mut Vec<Value>, st_base: usize) -> bool {
    let len = st.len();
    if len < st_base + 2 {
        return false;
    }
    let val = match (&st[len - 2], &st[len - 1]) {
        (Value::List(xs), Value::Int(i)) if *i >= 0 => xs.get(*i as usize).cloned(),
        _ => None,
    };
    let Some(v) = val else {
        return false;
    };
    st.pop();
    st[len - 2] = v;
    true
}

/// Fast-path `Instr::Set` cho `(Value::List, Value::Int, Val)` trong biên, giữ nguyên CoW `O(1)`
/// qua `tach_dich`/`tra_dich`. Trả `true` nếu đã xử lý; `false` ⇒ giữ nguyên `st`.
#[inline]
pub(super) fn try_fast_set_list(th: &mut Th<'_>, vm: &mut Vm<'_>) -> bool {
    let st_base = match th.frames.last() {
        Some(fr) => fr.st_base,
        None => return false,
    };
    let len = th.st.len();
    if len < st_base + 3 {
        return false;
    }
    let idx = match (&th.st[len - 3], &th.st[len - 2]) {
        (Value::List(xs), Value::Int(i)) if *i >= 0 && (*i as usize) < xs.len() => *i as usize,
        _ => return false,
    };
    let v = th.st.pop().expect("đã kiểm >= 3");
    let _idx_val = th.st.pop().expect("đã kiểm >= 2");
    let mut base = th.st.pop().expect("đã kiểm >= 1");
    let da = th.tach_dich(vm, &base);
    if let Value::List(ref mut rc) = base {
        Rc::make_mut(rc)[idx] = v;
    }
    th.tra_dich(vm, &base, da);
    th.st.push(base);
    true
}

/// Fast-path `Instr::CallMethod(i, n)` (chỉ gọi khi `!vm.sched.borrow().frame.enabled`),
/// tránh `pop_n` (`Vec`) và `Rc::unwrap_or_clone` cho các phương thức lõi tần suất cao.
///
/// Trả `None` để giữ nguyên `th.st` và rơi về đường tổng quát ở `exec.rs`.
#[inline]
pub(super) fn try_fast_call_method(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    name: &str,
    argc: usize,
) -> Option<R<Value>> {
    let st_base = th.frames.last()?.st_base;
    let len = th.st.len();
    if len < st_base + argc + 1 {
        return None;
    }
    let recv_idx = len - argc - 1;
    match (argc, name, &th.st[recv_idx]) {
        (0, "len", Value::List(xs)) => {
            let n = xs.len() as i64;
            th.st.pop();
            Some(Ok(Value::Int(n)))
        }
        (0, "is_empty", Value::List(xs)) => {
            let b = xs.is_empty();
            th.st.pop();
            Some(Ok(Value::Bool(b)))
        }
        (0, "len", Value::Set(s)) => {
            let n = s.len() as i64;
            th.st.pop();
            Some(Ok(Value::Int(n)))
        }
        (0, "is_empty", Value::Set(s)) => {
            let b = s.is_empty();
            th.st.pop();
            Some(Ok(Value::Bool(b)))
        }
        (0, "len", Value::Map(m)) => {
            let n = m.len() as i64;
            th.st.pop();
            Some(Ok(Value::Int(n)))
        }
        (0, "is_empty", Value::Map(m)) => {
            let b = m.is_empty();
            th.st.pop();
            Some(Ok(Value::Bool(b)))
        }
        (0, "len", Value::Str(s)) => {
            // **ST-421f (VD-504)**: ASCII ⇒ số byte = số scalar (0 cấp phát, không duyệt
            // `chars()`); ngoài ASCII mới đếm scalar — cùng kết quả `str.char_count`.
            let n = if s.is_ascii() {
                s.len() as i64
            } else {
                s.chars().count() as i64
            };
            th.st.pop();
            Some(Ok(Value::Int(n)))
        }
        (0, "is_empty", Value::Str(s)) => {
            let b = s.is_empty();
            th.st.pop();
            Some(Ok(Value::Bool(b)))
        }
        (1, "has", Value::Set(s)) => {
            let has = s.contains(&th.st[recv_idx + 1]);
            th.st.truncate(recv_idx);
            Some(Ok(Value::Bool(has)))
        }
        (1, "has", Value::Map(m)) => {
            let has = m.contains_key(&th.st[recv_idx + 1]);
            th.st.truncate(recv_idx);
            Some(Ok(Value::Bool(has)))
        }
        (1, "get", Value::Map(m)) => {
            let got = m.get(&th.st[recv_idx + 1]).cloned();
            th.st.truncate(recv_idx);
            Some(Ok(Value::opt(got)))
        }
        (1, "get", Value::List(xs)) => {
            let Value::Int(i) = th.st[recv_idx + 1] else {
                return None;
            };
            let got = if i >= 0 {
                xs.get(i as usize).cloned()
            } else {
                None
            };
            th.st.truncate(recv_idx);
            Some(Ok(Value::opt(got)))
        }
        (1, "push", Value::List(_)) => {
            let arg = th.st.pop()?;
            let mut recv = th.st.pop()?;
            let da = th.tach_dich(vm, &recv);
            if let Value::List(ref mut rc) = recv {
                Rc::make_mut(rc).push(arg);
            }
            th.tra_dich(vm, &recv, da);
            Some(Ok(recv))
        }
        (1, "add", Value::Set(_)) => {
            let arg = th.st.pop()?;
            let mut recv = th.st.pop()?;
            let da = th.tach_dich(vm, &recv);
            if let Value::Set(ref mut rc) = recv {
                Rc::make_mut(rc).insert(arg);
            }
            th.tra_dich(vm, &recv, da);
            Some(Ok(recv))
        }
        (1, "remove", Value::Set(_)) => {
            let arg = th.st.pop()?;
            let mut recv = th.st.pop()?;
            let da = th.tach_dich(vm, &recv);
            if let Value::Set(ref mut rc) = recv {
                Rc::make_mut(rc).remove(&arg);
            }
            th.tra_dich(vm, &recv, da);
            Some(Ok(recv))
        }
        // **ST-865a**: ba phép tập hợp không cần dựng `Vec` đối số/`vm.ten_str` — gọi lõi
        // `VisSet` ngay trên lát `st`; sai kiểu đối số ⇒ `None` để đường chuẩn giữ trap.
        (1, "union", Value::Set(s)) => match &th.st[recv_idx + 1] {
            Value::Set(other) => {
                let out = s.union_voi(other);
                th.st.truncate(recv_idx);
                Some(Ok(Value::Set(Rc::new(out))))
            }
            _ => None,
        },
        (1, "intersect", Value::Set(s)) => match &th.st[recv_idx + 1] {
            Value::Set(other) => {
                let out = s.loc_giu(other, true);
                th.st.truncate(recv_idx);
                Some(Ok(Value::Set(Rc::new(out))))
            }
            _ => None,
        },
        (1, "diff", Value::Set(s)) => match &th.st[recv_idx + 1] {
            Value::Set(other) => {
                let out = s.loc_giu(other, false);
                th.st.truncate(recv_idx);
                Some(Ok(Value::Set(Rc::new(out))))
            }
            _ => None,
        },
        _ => None,
    }
}

/// **ST-844b (ADR-022 §3)** — đẩy khung gọi trong đường nhanh, kèm độ sâu scope hiện tại
/// để `return`/`?` của khung không huỷ nhầm scope của caller.
#[inline]
pub(super) fn push_frame_goi(
    th: &mut Th<'_>,
    callee: u32,
    new_lb: usize,
    nl: usize,
    new_st_base: usize,
    iter_base: usize,
    scope_base: usize,
) {
    th.frames.push(Frame {
        fi: callee,
        pc: 0,
        st_base: new_st_base,
        local_base: new_lb,
        local_len: nl,
        iter_base,
        extras: None,
        scope_base,
    });
}

/// **ST-861a** — arm lạnh `SetListStrideConstBool` tách khỏi `fast_exec.rs` (giữ
/// `#[inline(never)]` như Sóng 115: thân vòng không được nhúng vào vòng dispatch).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn stride_const_bool(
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

/// **ST-866** — arm lạnh `SetAddIncLoop` (`while idx < limit: set = set.add(idx); idx += 1`):
/// chạy trọn vòng trong helper `#[inline(never)]`, ghi `set`/`idx` và `commit` từng vòng; mọi
/// sai loại/thiếu ngân sách/tràn/has_writeback ⇒ `false` trước mọi ghi để đường chuẩn giữ trap/span.
#[inline(never)]
pub(super) fn set_add_inc_loop(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_loop_ends: bool,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::SetAddIncLoop {
        set,
        idx,
        limit,
        limit_const,
        w,
        w_exit,
    } = op
    else {
        return false;
    };
    if (set as usize) >= ll
        || (idx as usize) >= ll
        || (limit_const.is_none() && (limit as usize) >= ll)
        || has_loop_ends
        || has_writeback
    {
        return false;
    }
    let lim = match limit_const {
        Some(c) => c,
        None => match &th.locals[lb + limit as usize] {
            Value::Int(n) => *n,
            _ => return false,
        },
    };
    let mut i = match &th.locals[lb + idx as usize] {
        Value::Int(x) => *x,
        _ => return false,
    };
    loop {
        if i >= lim {
            if !preflight(vm, 4, w_exit) {
                return false;
            }
            commit(vm, 4, w_exit);
            return true;
        }
        let Some(next) = i.checked_add(1) else {
            return false;
        };
        if !preflight(vm, 13, w) {
            return false;
        }
        let ok = match &mut th.locals[lb + set as usize] {
            Value::Set(rc) => {
                Rc::make_mut(rc).insert(Value::Int(i));
                true
            }
            _ => false,
        };
        if !ok {
            return false;
        }
        th.locals[lb + idx as usize] = Value::Int(next);
        commit(vm, 13, w);
        i = next;
    }
}

/// **ST-866** — arm lạnh `SetHasIncCountLoop` (`while idx < limit: if set.has(idx) { count += 1 };
/// idx += 1`): chạy trọn vòng trong helper `#[inline(never)]`; nhánh miss không đọc `count`,
/// `preflight` kiểm `steps`/`w` theo hit/miss, mọi sai kiểu/tràn/ngân sách/has_writeback ⇒ `false`.
#[inline(never)]
pub(super) fn set_has_inc_count_loop(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_loop_ends: bool,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::SetHasIncCountLoop {
        set,
        idx,
        limit,
        limit_const,
        count,
        w_hit,
        w_miss,
        w_exit,
    } = op
    else {
        return false;
    };
    if (set as usize) >= ll
        || (idx as usize) >= ll
        || (count as usize) >= ll
        || (limit != u16::MAX && (limit as usize) >= ll)
        || has_loop_ends
        || has_writeback
    {
        return false;
    }
    let lim = if limit == u16::MAX {
        limit_const
    } else {
        match &th.locals[lb + limit as usize] {
            Value::Int(n) => *n,
            _ => return false,
        }
    };
    let mut i = match &th.locals[lb + idx as usize] {
        Value::Int(x) => *x,
        _ => return false,
    };
    loop {
        if i >= lim {
            if !preflight(vm, 4, w_exit) {
                return false;
            }
            commit(vm, 4, w_exit);
            return true;
        }
        let Some(next) = i.checked_add(1) else {
            return false;
        };
        let co = match &th.locals[lb + set as usize] {
            Value::Set(s) => s.contains(&Value::Int(i)),
            _ => return false,
        };
        let (steps, w) = if co { (18, w_hit) } else { (13, w_miss) };
        if !preflight(vm, steps, w) {
            return false;
        }
        if co {
            let cnt = match &th.locals[lb + count as usize] {
                Value::Int(c) => *c,
                _ => return false,
            };
            let Some(cnext) = cnt.checked_add(1) else {
                return false;
            };
            th.locals[lb + count as usize] = Value::Int(cnext);
        }
        th.locals[lb + idx as usize] = Value::Int(next);
        commit(vm, steps, w);
        i = next;
    }
}

/// **ST-863a** — arm lạnh `StrUnaryLocalAssign` (`LoadLocal; CallBuiltin(trim|char_count,1); StoreLocal|Assign`).
/// Ngữ nghĩa sao từ `vis-runtime`: `str.trim` = `s.trim().to_string()` (`dispatch/str.rs:97`),
/// `str.char_count` = `if is_ascii { len } else { chars().count() }` (`str/parse.rs:31-36`).
/// Kiểm đủ + `preflight` trước mọi ghi; sai kiểu/slot/ngân sách ⇒ `false` để đường chuẩn giữ trap/span.
#[inline(never)]
pub(super) fn str_unary_assign(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::StrUnaryLocalAssign {
        src,
        dst,
        char_count,
        w,
    } = op
    else {
        return false;
    };
    if has_writeback || (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 3, w) {
        return false;
    }
    let out = match &th.locals[lb + src as usize] {
        Value::Str(s) => {
            if char_count {
                let n = if s.is_ascii() {
                    s.len() as i64
                } else {
                    s.chars().count() as i64
                };
                Value::Int(n)
            } else {
                Value::Str(s.trim().to_string())
            }
        }
        _ => return false,
    };
    th.locals[lb + dst as usize] = out;
    commit(vm, 3, w);
    true
}

/// **ST-863b** — arm lạnh `StrReplaceLocalConstAssign`
/// (`LoadLocal; Const; Const; CallBuiltin(std.str.replace,3); StoreLocal|Assign`).
/// Ngữ nghĩa sao từ `vis-runtime`: `strreplace::replace` (`stdlib/str/replace.rs:22-29`) —
/// needlen 1 scalar dùng pattern `char`, còn lại `s.replace(from, to)`.
/// Hằng phải sống trong `decoded_consts`; sai kiểu/slot/ngân sách ⇒ `false` trước mọi ghi.
#[inline(never)]
pub(super) fn str_replace_assign(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::StrReplaceLocalConstAssign {
        src,
        dst,
        from_ci,
        to_ci,
        w,
    } = op
    else {
        return false;
    };
    if has_writeback || (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 5, w) {
        return false;
    }
    let out = {
        let (Some(Some(Ok(Value::Str(from)))), Some(Some(Ok(Value::Str(to))))) = (
            vm.decoded_consts.get(from_ci as usize),
            vm.decoded_consts.get(to_ci as usize),
        ) else {
            return false;
        };
        let Value::Str(s) = &th.locals[lb + src as usize] else {
            return false;
        };
        let mut chars = from.chars();
        let res = match (chars.next(), chars.next()) {
            (Some(c), None) => s.replace(c, to),
            _ => s.replace(from.as_str(), to.as_str()),
        };
        Value::Str(res)
    };
    th.locals[lb + dst as usize] = out;
    commit(vm, 5, w);
    true
}

/// **ST-863c** — arm lạnh `StrSplitJoinLocalConstAssign`:
/// `join(split(s, sep1), sep2)` với `sep1` không rỗng ≡ `s.replace(sep1, sep2)` (cả hai thay
/// các lần khớp không chồng trái→phải). `sep1` rỗng **phải bail** vì split theo scalar còn
/// replace rỗng chèn tại mọi biên scalar (`"abc"`: `a-b-c` ≠ `-a-b-c-`).
/// Ngữ nghĩa replace sao từ `stdlib/str/replace.rs:22-29`; sai kiểu/slot/ngân sách ⇒ false.
#[inline(never)]
pub(super) fn str_split_join_assign(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::StrSplitJoinLocalConstAssign {
        src,
        dst,
        sep1_ci,
        sep2_ci,
        w,
    } = op
    else {
        return false;
    };
    if has_writeback || (src as usize) >= ll || (dst as usize) >= ll || !preflight(vm, 8, w) {
        return false;
    }
    let out = {
        let (Some(Some(Ok(Value::Str(sep1)))), Some(Some(Ok(Value::Str(sep2))))) = (
            vm.decoded_consts.get(sep1_ci as usize),
            vm.decoded_consts.get(sep2_ci as usize),
        ) else {
            return false;
        };
        if sep1.is_empty() {
            return false;
        }
        let Value::Str(s) = &th.locals[lb + src as usize] else {
            return false;
        };
        let mut chars = sep1.chars();
        let res = match (chars.next(), chars.next()) {
            (Some(c), None) => s.replace(c, sep2),
            _ => s.replace(sep1.as_str(), sep2.as_str()),
        };
        Value::Str(res)
    };
    th.locals[lb + dst as usize] = out;
    commit(vm, 8, w);
    true
}

/// **ST-861a** — arm lạnh `IncGlobalListIndexLocalConst` tách khỏi vòng dispatch.
/// Ngữ nghĩa/Control-flow giữ nguyên từng dòng: kiểm trước mọi ghi, CoW `take`/`make_mut`.
#[inline(never)]
pub(super) fn inc_global_list_index(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    op: FastOp,
) -> bool {
    let FastOp::IncGlobalListIndexLocalConst { list, idx, c, w } = op else {
        return false;
    };
    if has_writeback || (idx as usize) >= ll || !preflight(vm, 9, w) {
        return false;
    }
    let i = match th.locals[lb + idx as usize] {
        Value::Int(i) if i >= 0 => i as usize,
        _ => return false,
    };
    let gi = match (list as usize).checked_sub(GLOBAL_SLOT_BASE as usize) {
        Some(g) if g < vm.globals.len() => g,
        _ => return false,
    };
    // Kiểm **trước** mọi ghi: sai ⇒ rơi về 9 lệnh gốc giữ nguyên trap/span.
    let cu = match vm.globals[gi].as_ref() {
        Some(Value::List(rc)) if i < rc.len() => match &rc[i] {
            Value::Int(x) => *x,
            _ => return false,
        },
        _ => return false,
    };
    let Some(moi) = cu.checked_add(c) else {
        return false;
    };
    // take() tách Rc khỏi ô global ⇒ `make_mut` thấy unique khi không alias (O(1));
    // có alias thì clone đúng ngữ nghĩa giá trị (bản cũ giữ nguyên).
    let mut slot = vm.globals[gi].take();
    if let Some(Value::List(rc)) = slot.as_mut() {
        Rc::make_mut(rc)[i] = Value::Int(moi);
    } else {
        vm.globals[gi] = slot;
        return false;
    }
    vm.globals[gi] = slot;
    commit(vm, 9, w);
    true
}

/// **ST-861a** — arm lạnh `AddMapIndexInterpRemAssignToSlot` (F5) tách khỏi vòng dispatch.
/// Dùng lại `scratch_khoa` của vòng ngoài (`clear()` trước mỗi lần dùng), không cấp mới.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn add_map_index_interp_rem(
    th: &mut Th<'_>,
    vm: &mut Vm<'_>,
    lb: usize,
    ll: usize,
    has_writeback: bool,
    scratch_khoa: &mut String,
    op: FastOp,
) -> bool {
    let FastOp::AddMapIndexInterpRemAssignToSlot {
        map,
        idx,
        acc,
        ci,
        c,
        w,
    } = op
    else {
        return false;
    };
    if has_writeback
        || (map as usize) >= ll
        || (idx as usize) >= ll
        || (acc as usize) >= ll
        || !preflight(vm, 10, w)
    {
        return false;
    }
    let (j, c) = match (&th.locals[lb + idx as usize], c) {
        (Value::Int(j), c) if *j >= 0 && c > 0 => (*j, c),
        _ => return false,
    };
    let Some(Some(Ok(Value::Str(prefix)))) = vm.decoded_consts.get(ci as usize) else {
        return false;
    };
    let phan_tu = {
        let Value::Map(m) = &th.locals[lb + map as usize] else {
            return false;
        };
        scratch_khoa.clear();
        scratch_khoa.push_str(prefix);
        push_i64(scratch_khoa, j % c);
        // **ST-582 (VD-653)**: tra thẳng `&str` (như F6/F7), không dựng `Value::Str`.
        match m.get_str(scratch_khoa.as_str()) {
            Some(Value::Int(x)) => *x,
            _ => return false,
        }
    };
    let Value::Int(cur) = th.locals[lb + acc as usize] else {
        return false;
    };
    let Some(moi) = cur.checked_add(phan_tu) else {
        return false;
    };
    th.locals[lb + acc as usize] = Value::Int(moi);
    commit(vm, 10, w);
    true
}

/// **ST-861a** — arm lạnh `MapGetInterpAddAssignToSlot` (F7) tách khỏi vòng dispatch.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn map_get_interp_add(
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
pub(super) fn map_get_interp_rem_add(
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
