// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-419a (VD-501)** — các đường nhanh (fast-path) cho vòng lặp thực thi `Th::exec`.
//!
//! Mọi đường nhanh tại đây giữ **100% tương đương ngữ nghĩa** (giá trị, CoW, mã/thông điệp trap,
//! `Span`) với đường tổng quát ở `vis_runtime`: mọi trường hợp ngoại lệ, sai kiểu, tràn số hoặc
//! ngoài biên đều trả `None` / `false` để `exec.rs` rơi về đường chậm chuẩn.
//! 0 `unsafe`, 0 phụ thuộc mới, 0 đổi VBC1.

use std::rc::Rc;

use vis_bytecode::Func;
use vis_core::trap::R;
use vis_core::value::Value;
use vis_hir::hir::BinOp;
use vis_syntax::Span;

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
