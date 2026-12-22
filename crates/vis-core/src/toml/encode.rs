// SPDX-License-Identifier: MIT OR Apache-2.0
//! Encoder TOML từ enum `Json` — tách khỏi `mod.rs` để giữ R1.
//!
//! **ST-1479 (0.16-4A)**: ghi trực tiếp vào `String` đích (không tạo `String` khoá/scalar/
//! inline trung gian, không clone khoá; `path` mượn `&str` từ map gốc); giữ nguyên byte đầu ra
//! và thông điệp lỗi.

use super::json_parts;
use crate::value::Value;
use std::fmt::Write as _;

pub(super) fn encode(v: &Value) -> Result<String, String> {
    let (variant, args) = json_parts(v).ok_or("toml.encode: cần Json")?;
    if variant != "Obj" {
        return Err("toml.encode: root phải là Json.Obj (bảng TOML)".to_string());
    }
    let Value::Map(map) = args.first().ok_or("Json.Obj thiếu map")? else {
        return Err("Json.Obj cần map".to_string());
    };
    let mut out = String::new();
    let mut path: Vec<&str> = Vec::new();
    emit_table(map.iter(), &mut path, &mut out)?;
    Ok(out)
}

fn key_str(v: &Value) -> Result<&str, String> {
    match v {
        Value::Str(s) => Ok(s.as_str()),
        other => Err(format!(
            "toml.encode: khoá phải là str, được `{}`",
            other.show()
        )),
    }
}

fn key_bare(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn write_quoted(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{0c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_key(out: &mut String, s: &str) {
    if key_bare(s) {
        out.push_str(s);
    } else {
        write_quoted(out, s);
    }
}

fn write_path_key(out: &mut String, path: &[&str]) {
    for (i, s) in path.iter().enumerate() {
        if i > 0 {
            out.push('.');
        }
        write_key(out, s);
    }
}

fn write_float(out: &mut String, f: f64) {
    if f.is_nan() {
        out.push_str("nan");
        return;
    }
    if f.is_infinite() {
        out.push_str(if f.is_sign_negative() { "-inf" } else { "inf" });
        return;
    }
    let start = out.len();
    let _ = write!(out, "{f}");
    if !out[start..].contains(['.', 'e', 'E']) {
        out.push_str(".0");
    }
}

fn write_scalar(out: &mut String, v: &Value) -> Result<(), String> {
    let (variant, args) = json_parts(v).ok_or("toml.encode: cần Json")?;
    match (variant, args.first()) {
        ("Str", Some(Value::Str(s))) => {
            // **ST-1393**: chuỗi date/time hợp lệ (offset/local date-time/date/time) ⇒ TOML
            // không quote; chuỗi thường hoặc date/time hỏng ⇒ quote như chuỗi.
            match crate::timeval::normalize_toml_datetime(s) {
                Some(Ok(canon)) => out.push_str(&canon),
                _ => write_quoted(out, s),
            }
            Ok(())
        }
        ("Bool", Some(Value::Bool(b))) => {
            out.push_str(if *b { "true" } else { "false" });
            Ok(())
        }
        ("Num", Some(Value::Int(n))) => {
            let _ = write!(out, "{n}");
            Ok(())
        }
        ("Num", Some(Value::Float(f))) => {
            write_float(out, *f);
            Ok(())
        }
        ("Null", _) => Err("toml.encode: TOML không có null".to_string()),
        _ => Err(format!("toml.encode: không mã hoá được `{}`", v.show())),
    }
}

fn emit_table<'a>(
    it: impl Iterator<Item = &'a (Value, Value)>,
    path: &mut Vec<&'a str>,
    out: &mut String,
) -> Result<(), String> {
    let mut pairs: Vec<(&'a str, &'a Value)> = Vec::new();
    for (k, v) in it {
        pairs.push((key_str(k)?, v));
    }
    pairs.sort_unstable_by(|a, b| a.0.cmp(b.0));
    let mut scalars: Vec<(&'a str, &'a Value)> = Vec::new();
    let mut nested: Vec<(&'a str, &'a Value)> = Vec::new();
    for (k, v) in pairs {
        let is_scalar = matches!(json_parts(v).map(|(x, _)| x), Some("Str" | "Bool" | "Num"));
        if is_scalar {
            scalars.push((k, v));
        } else {
            nested.push((k, v));
        }
    }
    for (k, v) in scalars {
        write_key(out, k);
        out.push_str(" = ");
        write_scalar(out, v)?;
        out.push('\n');
    }
    for (k, v) in nested {
        let (variant, args) = json_parts(v).ok_or("toml.encode: giá trị không phải Json")?;
        match variant {
            "Obj" => {
                let Value::Map(m) = args.first().ok_or("Json.Obj thiếu map")? else {
                    return Err("Json.Obj cần map".to_string());
                };
                path.push(k);
                out.push('\n');
                out.push('[');
                write_path_key(out, path);
                out.push_str("]\n");
                emit_table(m.iter(), path, out)?;
                path.pop();
            }
            "Arr" => {
                let Value::List(xs) = args.first().ok_or("Json.Arr thiếu list")? else {
                    return Err("Json.Arr cần list".to_string());
                };
                if !xs.is_empty() && xs.iter().all(|x| matches!(json_parts(x), Some(("Obj", _)))) {
                    path.push(k);
                    for x in xs.iter() {
                        let (_, a) = json_parts(x).expect("đã kiểm");
                        let Value::Map(m) = a.first().ok_or("Json.Obj thiếu map")? else {
                            return Err("Json.Obj cần map".to_string());
                        };
                        out.push('\n');
                        out.push_str("[[");
                        write_path_key(out, path);
                        out.push_str("]]\n");
                        emit_table(m.iter(), path, out)?;
                    }
                    path.pop();
                } else {
                    write_key(out, k);
                    out.push_str(" = ");
                    write_inline_value(out, v)?;
                    out.push('\n');
                }
            }
            _ => {
                write_key(out, k);
                out.push_str(" = ");
                write_inline_value(out, v)?;
                out.push('\n');
            }
        }
    }
    Ok(())
}

fn write_inline_value(out: &mut String, v: &Value) -> Result<(), String> {
    let (variant, args) = json_parts(v).ok_or("toml.encode: cần Json")?;
    match variant {
        "Arr" => {
            let Value::List(xs) = args.first().ok_or("Json.Arr thiếu list")? else {
                return Err("Json.Arr cần list".to_string());
            };
            out.push('[');
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_inline_value(out, x)?;
            }
            out.push(']');
            Ok(())
        }
        "Obj" => {
            let Value::Map(m) = args.first().ok_or("Json.Obj thiếu map")? else {
                return Err("Json.Obj cần map".to_string());
            };
            let mut pairs: Vec<(&str, &Value)> = Vec::new();
            for (k, v) in m.iter() {
                pairs.push((key_str(k)?, v));
            }
            pairs.sort_unstable_by(|a, b| a.0.cmp(b.0));
            out.push_str("{ ");
            for (i, (k, v)) in pairs.into_iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_key(out, k);
                out.push_str(" = ");
                write_inline_value(out, v)?;
            }
            out.push_str(" }");
            Ok(())
        }
        _ => write_scalar(out, v),
    }
}
