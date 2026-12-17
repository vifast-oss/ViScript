// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Toán tử** dùng chung interp/VM: `bin`, `arith`, `un` (ST-20, R6b/R7, VD-243).

use vis_hir::hir::BinOp;
use vis_syntax::Span;

use crate::codes::{DIV0, RT};
use vis_core::value::Value;

use super::{overflow, pct_moi, pct_nhan_f64, trap_dich};

pub fn bin(op: BinOp, l: Value, r: Value, span: Span) -> vis_core::trap::R<Value> {
    use BinOp::*;
    match op {
        // **R7 (VD-178)**: `//` — chia lấy phần nguyên (làm tròn **xuống**).
        FloorDiv => arith(op, l, r, span),
        Range | RangeIncl => match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Range(*a, *b, matches!(op, RangeIncl))),
            _ => Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0515",
                span,
                &[
                    (op.text()).to_string(),
                    (l.show()).to_string(),
                    (r.show()).to_string(),
                ],
            )),
        },
        Eq => Ok(Value::Bool(l.eq_value(&r))),
        Ne => Ok(Value::Bool(!l.eq_value(&r))),
        Lt | Le | Gt | Ge => {
            let Some(ord) = l.cmp_value(&r) else {
                return Err(trap_dich(
                    RT,
                    format!("không so sánh được `{}` và `{}`", l.show(), r.show()),
                    span,
                    vis_diag::MsgId::CompareMismatch,
                    [l.show(), r.show()],
                ));
            };
            use std::cmp::Ordering::*;
            let b = match op {
                Lt => ord == Less,
                Le => ord != Greater,
                Gt => ord == Greater,
                _ => ord != Less,
            };
            Ok(Value::Bool(b))
        }
        Add | Sub | Mul | Div | Rem | Pow => arith(op, l, r, span),
        And | Or | Coalesce | Pipe => Err(vis_core::trap::trap_mau(
            crate::codes::RT,
            "t0516",
            span,
            &[format!("{:?}", (op))],
        )),
    }
}

fn arith(op: BinOp, l: Value, r: Value, span: Span) -> vis_core::trap::R<Value> {
    use BinOp::*;
    // `int` ↔ `float`: nâng literal int (thiết kế §3.5, ngoại lệ duy nhất).
    let (l, r) = match (l, r) {
        (Value::Int(a), Value::Float(b)) => (Value::Float(a as f64), Value::Float(b)),
        (Value::Float(a), Value::Int(b)) => (Value::Float(a), Value::Float(b as f64)),
        (l, r) => (l, r),
    };
    // `percent` với số: `percent * int -> int`, `percent * size -> size` (§3.6).
    // **ST-240 / VD-243 (#172)**: mọi đường `f64 -> i64` ở đây đều phải **kiểm miền**, không được
    // dùng `as i64` (Rust bão hoà im lặng ở `200pct * i64::MAX`). Tính trung gian bằng `f64` rồi
    // kiểm **kết quả cuối** — không thay máy móc bằng `checked_mul` trên int (VD-243 §2).
    if let (Value::Percent(p), rhs) = (&l, &r) {
        match (op, rhs) {
            (Mul, Value::Int(n)) => return Ok(Value::Int(pct_nhan_f64(*p, *n as f64, span)?)),
            (Mul, Value::Size(n)) => return Ok(Value::Size(pct_nhan_f64(*p, *n as f64, span)?)),
            (Mul, Value::Duration(n)) => {
                return Ok(Value::Duration(pct_nhan_f64(*p, *n as f64, span)?))
            }
            (Add | Sub, Value::Percent(q)) => {
                let r = if matches!(op, Add) { p + q } else { p - q };
                return Ok(Value::Percent(pct_moi(r, span)?));
            }
            (Div, Value::Int(n)) => {
                if *n == 0 {
                    return Err(trap_dich(
                        DIV0,
                        "chia cho 0",
                        span,
                        vis_diag::MsgId::DivByZero,
                        ["div".to_string(), String::new()],
                    ));
                }
                return Ok(Value::Percent(pct_moi(p / (*n as f64), span)?));
            }
            _ => {}
        }
    }
    if let (Value::Int(n), Value::Percent(p)) = (&l, &r) {
        if matches!(op, Mul) {
            return Ok(Value::Int(pct_nhan_f64(*p, *n as f64, span)?));
        }
    }
    // ST-13b (mục 5): đối xứng `size/duration * percent` và `percent / percent` (VD-48: **float**).
    if let (Value::Size(n), Value::Percent(p)) = (&l, &r) {
        if matches!(op, Mul) {
            return Ok(Value::Size(pct_nhan_f64(*p, *n as f64, span)?));
        }
    }
    if let (Value::Duration(n), Value::Percent(p)) = (&l, &r) {
        if matches!(op, Mul) {
            return Ok(Value::Duration(pct_nhan_f64(*p, *n as f64, span)?));
        }
    }
    if let (Value::Percent(a), Value::Percent(b)) = (&l, &r) {
        match op {
            // VD-48(b): `percent / percent` ⇒ **float** (tỉ lệ của hai tỉ lệ).
            Div => {
                if *b == 0.0 {
                    return Err(trap_dich(
                        DIV0,
                        "chia cho 0",
                        span,
                        vis_diag::MsgId::DivByZero,
                        ["div".to_string(), String::new()],
                    ));
                }
                return Ok(Value::Float(a / b));
            }
            Rem => {
                if *b == 0.0 {
                    return Err(trap_dich(
                        DIV0,
                        "lấy dư cho 0",
                        span,
                        vis_diag::MsgId::DivByZero,
                        ["rem".to_string(), String::new()],
                    ));
                }
                return Ok(Value::Percent(pct_moi(a % b, span)?));
            }
            _ => {}
        }
    }
    if let (Value::Size(a), Value::Size(b)) = (&l, &r) {
        if matches!(op, Rem) {
            if *b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "lấy dư cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["rem".to_string(), String::new()],
                ));
            }
            return Ok(Value::Size(a % b));
        }
    }
    if let (Value::Duration(a), Value::Duration(b)) = (&l, &r) {
        if matches!(op, Rem) {
            if *b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "lấy dư cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["rem".to_string(), String::new()],
                ));
            }
            return Ok(Value::Duration(a % b));
        }
    }
    match (op, l, r) {
        // **R6b (VD-178)**: `str + str` **nối** chuỗi.
        // **Sóng 116 (VD-512)**: `bin` nhận `a` theo giá trị và `Value::Str(String)` sở hữu sâu
        // (không `Rc`), nên tái dùng buffer trái thay vì `format!` (2 alloc + copy `a` mỗi lần).
        // `push_str` grow theo cấp số nhân ⇒ `s = s + x` trong vòng lặp là amortized O(n),
        // không còn O(n²); semantics không đổi vì `b` và mọi bản sao của `a` đều độc lập.
        (Add, Value::Str(mut a), Value::Str(b)) => {
            let tong = a.len().saturating_add(b.len());
            if tong > crate::stdlib::MAX_STR_BYTES {
                return Err(vis_core::trap::trap_mau(
                    crate::codes::RT,
                    "t0517",
                    span,
                    std::slice::from_ref(&(tong).to_string()),
                ));
            }
            a.push_str(&b);
            Ok(Value::Str(a))
        }
        // int
        (Add, Value::Int(a), Value::Int(b)) => {
            Ok(Value::Int(a.checked_add(b).ok_or_else(|| overflow(span))?))
        }
        (Sub, Value::Int(a), Value::Int(b)) => {
            Ok(Value::Int(a.checked_sub(b).ok_or_else(|| overflow(span))?))
        }
        (Mul, Value::Int(a), Value::Int(b)) => {
            Ok(Value::Int(a.checked_mul(b).ok_or_else(|| overflow(span))?))
        }
        // **R7 (VD-178)**: `/` **luôn** `float` (kể cả `int / int`).
        (Div, Value::Int(a), Value::Int(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "chia cho 0 (`/0`)",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["div".to_string(), "/".to_string()],
                ));
            }
            Ok(Value::Float(a as f64 / b as f64))
        }
        // **R7 (VD-178)**: `//` chia lấy phần nguyên — làm tròn **xuống** (Python).
        // **R7-fix**: `div_euclid` làm tròn **lên** khi `b < 0` ⇒ trừ 1 khi dư ≠ 0; dùng
        // `checked_*` để `i64::MIN // -1` ra `VS0501` (tràn) thay vì panic Rust.
        (FloorDiv, Value::Int(a), Value::Int(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "chia cho 0 (`//0`)",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["div".to_string(), "//".to_string()],
                ));
            }
            let q = a.checked_div_euclid(b).ok_or_else(|| overflow(span))?;
            let r = a.checked_rem_euclid(b).ok_or_else(|| overflow(span))?;
            Ok(Value::Int(if r != 0 && b < 0 { q - 1 } else { q }))
        }
        // **R7 (VD-178)**: `%` khớp `//` — dư **cùng dấu số chia** (Python).
        (Rem, Value::Int(a), Value::Int(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "lấy dư cho 0 (`%0`)",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["rem".to_string(), "%".to_string()],
                ));
            }
            let r = a.checked_rem_euclid(b).ok_or_else(|| overflow(span))?;
            Ok(Value::Int(if r != 0 && b < 0 { r + b } else { r }))
        }
        (Pow, Value::Int(a), Value::Int(b)) => {
            if b < 0 {
                return Err(vis_core::trap::trap_mau(
                    crate::codes::RT,
                    "t0518",
                    span,
                    &[],
                ));
            }
            let e = u32::try_from(b).map_err(|_| overflow(span))?;
            Ok(Value::Int(a.checked_pow(e).ok_or_else(|| overflow(span))?))
        }
        // float (IEEE 754 — `/0.0` không lỗi)
        (Add, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
        (Sub, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
        (Mul, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
        (Div, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a / b)),
        (Rem, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a % b)),
        (Pow, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a.powf(b))),
        // size
        (Add, Value::Size(a), Value::Size(b)) => {
            Ok(Value::Size(a.checked_add(b).ok_or_else(|| overflow(span))?))
        }
        (Sub, Value::Size(a), Value::Size(b)) => {
            Ok(Value::Size(a.checked_sub(b).ok_or_else(|| overflow(span))?))
        }
        (Mul, Value::Size(a), Value::Int(b)) => {
            Ok(Value::Size(a.checked_mul(b).ok_or_else(|| overflow(span))?))
        }
        (Mul, Value::Int(a), Value::Size(b)) => {
            Ok(Value::Size(a.checked_mul(b).ok_or_else(|| overflow(span))?))
        }
        (Div, Value::Size(a), Value::Int(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "chia cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["div".to_string(), String::new()],
                ));
            }
            Ok(Value::Size(a / b))
        }
        (Div, Value::Size(a), Value::Size(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "chia cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["div".to_string(), String::new()],
                ));
            }
            Ok(Value::Float(a as f64 / b as f64))
        }
        (Rem, Value::Size(a), Value::Int(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "lấy dư cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["rem".to_string(), String::new()],
                ));
            }
            Ok(Value::Size(a % b))
        }
        // duration
        (Add, Value::Duration(a), Value::Duration(b)) => Ok(Value::Duration(
            a.checked_add(b).ok_or_else(|| overflow(span))?,
        )),
        (Sub, Value::Duration(a), Value::Duration(b)) => Ok(Value::Duration(
            a.checked_sub(b).ok_or_else(|| overflow(span))?,
        )),
        (Mul, Value::Duration(a), Value::Int(b)) => Ok(Value::Duration(
            a.checked_mul(b).ok_or_else(|| overflow(span))?,
        )),
        (Mul, Value::Int(a), Value::Duration(b)) => Ok(Value::Duration(
            a.checked_mul(b).ok_or_else(|| overflow(span))?,
        )),
        (Div, Value::Duration(a), Value::Int(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "chia cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["div".to_string(), String::new()],
                ));
            }
            Ok(Value::Duration(a / b))
        }
        (Div, Value::Duration(a), Value::Duration(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "chia cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["div".to_string(), String::new()],
                ));
            }
            Ok(Value::Float(a as f64 / b as f64))
        }
        (Rem, Value::Duration(a), Value::Int(b)) => {
            if b == 0 {
                return Err(trap_dich(
                    DIV0,
                    "lấy dư cho 0",
                    span,
                    vis_diag::MsgId::DivByZero,
                    ["rem".to_string(), String::new()],
                ));
            }
            Ok(Value::Duration(a % b))
        }
        // percent (phòng thủ — các ca trên đã xử lý sớm; giữ cùng kiểm miền VD-243)
        (Add, Value::Percent(a), Value::Percent(b)) => Ok(Value::Percent(pct_moi(a + b, span)?)),
        (Sub, Value::Percent(a), Value::Percent(b)) => Ok(Value::Percent(pct_moi(a - b, span)?)),
        // còn lại: chưa hỗ trợ ở VS0
        (op, l, r) => Err(vis_core::trap::trap_mau(
            crate::codes::RT,
            "t0519",
            span,
            &[
                format!("{:?}", (op)),
                (l.show()).to_string(),
                (r.show()).to_string(),
            ],
        )),
    }
}

pub fn un(op: vis_hir::hir::UnOp, v: Value, span: Span) -> vis_core::trap::R<Value> {
    match op {
        vis_hir::hir::UnOp::Neg => match v {
            Value::Int(i) => i
                .checked_neg()
                .map(Value::Int)
                .ok_or_else(|| overflow(span)),
            Value::Float(f) => Ok(Value::Float(-f)),
            other => Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0520",
                span,
                std::slice::from_ref(&(other.show()).to_string()),
            )),
        },
        vis_hir::hir::UnOp::Not => Ok(Value::Bool(!v.truthy(span)?)),
    }
}

/// **ST-821** — `a in b` (đã hạ thành `$in(a, b)`): một helper dùng chung interp/VM, phân xử
/// theo **kiểu động** của `b` (lowerer không biết kiểu suy luận). `str`/`range` giữ ngữ nghĩa
/// Python: `"" in s == true`; range so cận **O(1)**, không vật chất hoá.
pub fn thuoc(a: Value, b: Value, span: Span) -> vis_core::trap::R<Value> {
    Ok(Value::Bool(match &b {
        Value::List(xs) => xs.iter().any(|e| e.eq_value(&a)),
        Value::Set(s) => s.contains(&a),
        Value::Map(m) => m.contains_key(&a),
        Value::Str(s) => match &a {
            Value::Str(sub) => s.contains(sub.as_str()),
            _ => {
                return Err(trap_dich(
                    RT,
                    format!("`in` trên `str` cần vế trái `str`, được `{}`", a.show()),
                    span,
                    vis_diag::MsgId::ArgTypeMismatch,
                    [
                        "in".to_string(),
                        "1".to_string(),
                        "str".to_string(),
                        a.show(),
                    ],
                ))
            }
        },
        Value::Range(lo, hi, incl) => match &a {
            Value::Int(x) => {
                if *incl {
                    lo <= x && x <= hi
                } else {
                    lo <= x && x < hi
                }
            }
            _ => {
                return Err(trap_dich(
                    RT,
                    format!("`in` trên range cần vế trái `int`, được `{}`", a.show()),
                    span,
                    vis_diag::MsgId::ArgTypeMismatch,
                    [
                        "in".to_string(),
                        "1".to_string(),
                        "int".to_string(),
                        a.show(),
                    ],
                ))
            }
        },
        other => {
            return Err(trap_dich(
                RT,
                format!(
                    "`in` không hỗ trợ `{}` (cần list/set/map/str/range)",
                    other.show()
                ),
                span,
                vis_diag::MsgId::ArgTypeMismatch,
                [
                    "in".to_string(),
                    "2".to_string(),
                    "list/set/map/str/range".to_string(),
                    other.show(),
                ],
            ))
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vis_hir::hir::BinOp;

    fn cong(a: Value, b: Value) -> Value {
        bin(BinOp::Add, a, b, Span::new(0, 0)).expect("nối chuỗi không trap")
    }

    #[test]
    fn cong_chuoi_giu_ban_sao_doc_lap() {
        let goc = Value::Str("xin chào ".into());
        let ban_sao = goc.clone();
        let kq = cong(goc, Value::Str("thế giới".into()));
        match kq {
            Value::Str(s) => assert_eq!(s, "xin chào thế giới"),
            _ => panic!("kết quả phải là str"),
        }
        match ban_sao {
            Value::Str(s) => assert_eq!(s, "xin chào ", "bản sao không được đổi"),
            _ => panic!("bản sao phải là str"),
        }
    }

    #[test]
    fn cong_chuoi_tu_noi_voi_chinh_no() {
        let s = Value::Str("ab".into());
        let kq = cong(s.clone(), s);
        match kq {
            Value::Str(x) => assert_eq!(x, "abab"),
            _ => panic!("kết quả phải là str"),
        }
    }

    #[test]
    fn cong_chuoi_rong_va_unicode() {
        for (a, b, mong) in [
            ("", "", ""),
            ("", "đ", "đ"),
            ("đ", "", "đ"),
            ("ăâ", "êô", "ăâêô"),
            ("😀", "🇻🇳", "😀🇻🇳"),
        ] {
            let kq = cong(Value::Str(a.into()), Value::Str(b.into()));
            match kq {
                Value::Str(s) => assert_eq!(s, mong),
                _ => panic!("kết quả phải là str"),
            }
        }
    }

    #[test]
    fn thuoc_sai_kieu_gan_msgid() {
        let err = thuoc(Value::Int(1), Value::Int(2), Span::new(1, 1)).unwrap_err();
        if let vis_core::trap::Abort::Trap(t) = err {
            assert_eq!(t.msg_id, Some(vis_diag::MsgId::ArgTypeMismatch));
            assert!(t.msg.contains("`in` không hỗ trợ"));
        } else {
            panic!("cần Trap");
        }
    }
}
