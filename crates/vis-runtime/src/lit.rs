// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a (VD-285)** — literal, tên dựng sẵn và định dạng `{expr:.N}`, tách khỏi
//! `interp.rs`. Chuyển **nguyên văn**, không đổi ngữ nghĩa.

use vis_core::trap::{Abort, Trap};
use vis_core::value::{
    parse_bytes_lit, parse_char_lit, parse_duration, parse_percent, parse_size, parse_str_lit,
    Value,
};
use vis_hir::hir::Lit;
use vis_syntax::Span;

use crate::codes::RT;
use vis_hir::hir::LitKind;

/// **ST-1619 (v0.62.0)**: đường nhanh số thập phân dương ≤ 18 chữ số (không `_`/tiền tố),
/// giữ nguyên mọi trường hợp khác cho `decode_signed_int`.
#[inline]
fn parse_decimal_fast(text: &str) -> Option<i64> {
    let b = text.as_bytes();
    if b.is_empty() || b.len() > 18 {
        return None;
    }
    let mut n: u64 = 0;
    for &c in b {
        if !c.is_ascii_digit() {
            return None;
        }
        n = n * 10 + u64::from(c - b'0');
    }
    Some(n as i64)
}

/// Đọc literal thành `Value` (lỗi → thông điệp cho `VS0501`).
pub fn lit_value(lit: &Lit) -> std::result::Result<Value, String> {
    match lit.kind {
        LitKind::Int => match parse_decimal_fast(&lit.text) {
            Some(v) => Ok(Value::Int(v)),
            None => vis_core::value::parse_int_lit(&lit.text)
                .map(Value::Int)
                .ok_or_else(|| format!("literal int không đọc được: `{}`", lit.text)),
        },
        LitKind::Float => {
            let clean;
            let text = if lit.text.contains('_') {
                clean = lit.text.replace('_', "");
                &clean
            } else {
                &lit.text
            };
            text.parse::<f64>()
                .map(Value::Float)
                .map_err(|_| format!("literal float không đọc được: `{}`", lit.text))
        }
        LitKind::Bool => match lit.text.as_str() {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            other => Err(format!("literal bool lạ: `{other}`")),
        },
        LitKind::Char => parse_char_lit(&lit.text)
            .map(Value::Char)
            .ok_or_else(|| format!("literal char không đọc được: `{}`", lit.text)),
        LitKind::Str => Ok(Value::Str(parse_str_lit(&lit.text, false))),
        LitKind::Bytes => parse_bytes_lit(&lit.text)
            .map(Value::Bytes)
            .ok_or_else(|| format!("literal bytes không đọc được: `{}`", lit.text)),
        // **R6a (VD-178)**: `p"…"` **không** escape (đường dẫn Windows).
        LitKind::Path => Ok(Value::Path(parse_str_lit(&lit.text, true))),
        LitKind::Size => parse_size(&lit.text)
            .map(Value::Size)
            .ok_or_else(|| format!("literal size không đọc được: `{}`", lit.text)),
        LitKind::Duration => parse_duration(&lit.text)
            .map(Value::Duration)
            .ok_or_else(|| format!("literal duration không đọc được: `{}`", lit.text)),
        LitKind::Percent => parse_percent(&lit.text)
            .map(Value::Percent)
            .ok_or_else(|| format!("literal percent không đọc được: `{}`", lit.text)),
    }
}

pub const MAX_CALL_DEPTH: u32 = 2_000;

pub fn builtin_name(name: &str) -> Option<&'static str> {
    // ST-27: chương trình ngoài — `builtin::call` sẽ hỏi **host** (`None` ⇒ `VS0604`).
    if name.starts_with("exec.") {
        return Some("exec");
    }
    // ST-26: `std.<module>.<fn>` gọi qua bảng `stdlib` (dùng chung với VM, VD-55).
    if name.starts_with("std/") {
        return name
            .strip_prefix("std/")
            .and_then(vis_hir::stdlib::sig_of)
            .map(|f| f.name);
    }
    // **ST-314a hậu-kiểm (low-peak 2026-11-25)**: một nguồn duy nhất với `SIGS` (frame + VM đã
    // dùng). Trước đây danh sách này chép tay và thiếu 4 tên `select_*`, khiến interp ở đường
    // đồng bộ báo ``tên `select_recv` chưa hỗ trợ ở VS0`` trong khi VM báo đúng
    // `` `select_recv` cần đường frame test/async … `` — lệch **thông điệp** giữa hai engine.
    crate::builtin::builtin_name(name)
}
/// **R6c (VD-178) / ST-819**: định dạng `{expr:spec}` — ngữ pháp đầy đủ ở
/// [`vis_hir::fmt_spec`]: `.N` (tương thích cũ), width/căn/fill, `0`, `,`, `x/X/b/o`.
pub fn dinh_dang(v: &Value, spec: &str, span: Span) -> Result<String, Abort> {
    let sp = vis_hir::fmt_spec::parse(spec).map_err(|e| {
        Abort::Trap(Trap::mau(
            RT,
            "t0505",
            span,
            &[(spec).to_string(), (e).to_string()],
        ))
    })?;
    use vis_hir::fmt_spec::{Align, Radix};
    let mut la_so = false;
    let mut body = match v {
        Value::Int(i) => {
            la_so = true;
            match sp.radix {
                Some(r) => {
                    let am = *i < 0;
                    let mag = i.unsigned_abs();
                    let so = match r {
                        Radix::LowerHex => format!("{mag:x}"),
                        Radix::UpperHex => format!("{mag:X}"),
                        Radix::Bin => format!("{mag:b}"),
                        Radix::Oct => format!("{mag:o}"),
                    };
                    if am {
                        format!("-{so}")
                    } else {
                        so
                    }
                }
                None => match sp.prec {
                    Some(n) => format!("{:.n$}", *i as f64),
                    None => i.to_string(),
                },
            }
        }
        Value::Float(f) => {
            la_so = true;
            match sp.prec {
                Some(n) => format!("{f:.n$}"),
                None => Value::Float(*f).show(),
            }
        }
        Value::Str(s) => s.clone(),
        other => other.show(),
    };
    // Dấu phân tách nghìn cho **phần nguyên** (số âm giữ dấu trước).
    if sp.comma {
        let (dau, than) = match body.strip_prefix('-') {
            Some(t) => ("-", t),
            None => ("", body.as_str()),
        };
        let (nguyen, le) = match than.split_once('.') {
            Some((a, b)) => (a, Some(b)),
            None => (than, None),
        };
        let mut g = String::new();
        for (i, ch) in nguyen.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 {
                g.push(',');
            }
            g.push(ch);
        }
        let nguyen: String = g.chars().rev().collect();
        body = match le {
            Some(le) => format!("{dau}{nguyen}.{le}"),
            None => format!("{dau}{nguyen}"),
        };
    }
    // Căn lề trong ô `width`.
    let Some(w) = sp.width else {
        return Ok(body);
    };
    let dai = body.chars().count();
    if dai >= w {
        return Ok(body);
    }
    let thieu = w - dai;
    let align = sp
        .align
        .unwrap_or(if la_so { Align::Right } else { Align::Left });
    // `0` không đi với căn tường minh: đệm 0 ngay sau dấu (chuẩn hoá như Rust).
    if sp.zero && sp.align.is_none() && la_so {
        let (dau, than) = match body.strip_prefix('-') {
            Some(t) => ("-", t),
            None => ("", body.as_str()),
        };
        return Ok(format!("{dau}{}{than}", "0".repeat(thieu)));
    }
    let fill = sp.fill;
    Ok(match align {
        Align::Left => format!("{body}{}", fill.to_string().repeat(thieu)),
        Align::Right => format!("{}{body}", fill.to_string().repeat(thieu)),
        Align::Center => {
            let trai = thieu / 2;
            let phai = thieu - trai;
            format!(
                "{}{body}{}",
                fill.to_string().repeat(trai),
                fill.to_string().repeat(phai)
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{builtin_name, lit_value, parse_decimal_fast};
    use crate::builtin::SIGS;
    use vis_core::value::{parse_int_lit, Value};
    use vis_hir::hir::{Lit, LitKind};

    fn lit(kind: LitKind, text: &str) -> Lit {
        Lit {
            kind,
            text: text.to_string(),
        }
    }

    /// **ST-1619**: đường nhanh int phải trùng 100% `parse_int_lit` trên mọi biên;
    /// float không `_` trả đúng giá trị như đường cũ (không cấp phát chuỗi tạm).
    #[test]
    fn parse_decimal_fast_khop_parse_int_lit_va_float() {
        for s in [
            "0",
            "7",
            "42",
            "123456789",
            "123456789012345678",
            "999999999999999999",
            "1000000000000000000",
            "9999999999999999999",
            "1_000",
            "-1",
            "+1",
            "0x10",
            "0o7",
            "0b1",
            "",
        ] {
            if let Some(v) = parse_decimal_fast(s) {
                assert_eq!(Some(v), parse_int_lit(s), "fast path int `{s}`");
            }
            let got = lit_value(&lit(LitKind::Int, s));
            match parse_int_lit(s) {
                Some(n) => assert!(matches!(got, Ok(Value::Int(v)) if v == n), "lit `{s}`"),
                None => assert!(got.is_err(), "lit lỗi `{s}`"),
            }
        }
        for (s, want) in [
            ("1.5", 1.5),
            ("1_000.5", 1000.5),
            ("1e3", 1000.0),
            ("0.0", 0.0),
        ] {
            let got = lit_value(&lit(LitKind::Float, s));
            assert!(
                matches!(got, Ok(Value::Float(f)) if f == want),
                "float `{s}`"
            );
        }
    }

    /// **ST-314a hậu-kiểm (low-peak 2026-11-25)** — **một nguồn**: mọi tên trong `SIGS` (gồm 4
    /// `select_*`) phải được `builtin_name` nhận. Trước đây `lit.rs` chép tay 23 tên và thiếu
    /// `select_*`, khiến interp đường đồng bộ báo "tên … chưa hỗ trợ ở VS0" còn VM báo đúng
    /// "cần đường frame". Nếu ai tách danh sách lần nữa, test này đỏ.
    #[test]
    fn moi_sig_deu_la_builtin_name() {
        for s in SIGS {
            assert_eq!(
                builtin_name(s.name),
                Some(s.name),
                "thiếu builtin `{}`",
                s.name
            );
        }
        assert_eq!(builtin_name("khong_co_builtin_nay"), None);
        assert!(
            builtin_name("std/str.upper").is_some(),
            "std.* phải đi qua bảng chữ ký"
        );
    }
}
