// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — helper đóng/ep kiểu tách cơ cấu từ `builtin/goi.rs`.
use super::*;

pub(super) fn dong_cua(s: &str) -> Value {
    let mut t = s;
    if let Some(x) = t.strip_suffix('\n') {
        t = x;
    }
    let mut dong: Vec<Value> = Vec::new();
    if !t.is_empty() {
        for d in t.split('\n') {
            dong.push(Value::Str(d.to_string()));
        }
    }
    Value::list(dong)
}

/// Record `{stdout: list[str], stderr: list[str], code: int}` cho `| complete` (ST-34).
pub(super) fn nha_ket_qua(kq: KetQua) -> Value {
    Value::record(
        String::new(),
        vec![
            ("stdout".into(), dong_cua(&kq.stdout)),
            ("stderr".into(), dong_cua(&kq.stderr)),
            ("code".into(), Value::Int(kq.code as i64)),
        ],
    )
}

/// **ST-380a** — ép kiểu lõi `int(x)`/`float(x)`, dùng chung cho interp và VM.
///
/// Nhận `int`/`float`/`bool`; `str` bị **từ chối rõ ràng** (dùng `str.parse_int`/
/// `str.parse_float` — VD-270) nên không có trap ngầm. `float → int` cắt về 0 và
/// chặn `NaN`/∞/vượt miền bằng `VS0507`, không để Rust `as i64` bão hoà im lặng
/// (cùng nguyên tắc VD-243 #172 ở `pct_nhan_f64`).
pub(super) fn ep_kieu(name: &str, args: &[Value], span: Span) -> vis_core::trap::R<Value> {
    if args.len() != 1 {
        return Err(trap_arity(
            name,
            "1",
            args.len(),
            format!("`{name}` cần 1 đối số"),
            span,
        ));
    }
    let muoi = name == "int";
    Ok(match &args[0] {
        Value::Int(i) => {
            if muoi {
                Value::Int(*i)
            } else {
                Value::Float(*i as f64)
            }
        }
        Value::Float(f) => {
            if muoi {
                // 2^63 — `i64::MAX as f64` làm tròn lên chính giá trị này.
                const GIOI: f64 = 9_223_372_036_854_775_808.0;
                if !f.is_finite() || *f < i64::MIN as f64 || *f >= GIOI {
                    return Err(super::super::overflow(span));
                }
                Value::Int(f.trunc() as i64)
            } else {
                Value::Float(*f)
            }
        }
        Value::Bool(b) => {
            if muoi {
                Value::Int(i64::from(*b))
            } else {
                Value::Float(if *b { 1.0 } else { 0.0 })
            }
        }
        Value::Str(sv) => {
            return Err(trap_argtype(
                name,
                1,
                "int/float/bool",
                sv.clone(),
                format!(
                    "`{name}` không nhận `str` — dùng `str.parse_{}()`",
                    if muoi { "int" } else { "float" }
                ),
                span,
            ))
        }
        other => {
            return Err(trap_argtype(
                name,
                1,
                "int/float/bool",
                other.show(),
                format!("`{name}` không nhận `{}`", other.show()),
                span,
            ))
        }
    })
}
