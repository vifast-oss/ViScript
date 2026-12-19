// SPDX-License-Identifier: MIT OR Apache-2.0
//! Encoder TOML từ enum `Json` — tách khỏi `mod.rs` để giữ R1.

use super::json_parts;
use crate::value::Value;

pub(super) fn encode(v: &Value) -> Result<String, String> {
    let (variant, args) = json_parts(v).ok_or("toml.encode: cần Json")?;
    if variant != "Obj" {
        return Err("toml.encode: root phải là Json.Obj (bảng TOML)".to_string());
    }
    let Value::Map(map) = args.first().ok_or("Json.Obj thiếu map")? else {
        return Err("Json.Obj cần map".to_string());
    };
    let mut out = String::new();
    emit_table(map.iter(), &mut Vec::new(), &mut out)?;
    Ok(out)
}

fn emit_table<'a>(
    it: impl Iterator<Item = &'a (Value, Value)>,
    path: &mut Vec<String>,
    out: &mut String,
) -> Result<(), String> {
    let mut scalars: Vec<(String, &'a Value)> = Vec::new();
    let mut nested: Vec<(String, &'a Value)> = Vec::new();
    let mut pairs: Vec<(String, &'a Value)> = Vec::new();
    for (k, v) in it {
        pairs.push((key_str(k)?, v));
    }
    pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for (k, v) in pairs {
        let is_scalar = matches!(json_parts(v).map(|(x, _)| x), Some("Str" | "Bool" | "Num"));
        if is_scalar {
            scalars.push((k, v));
        } else {
            nested.push((k, v));
        }
    }
    for (k, v) in scalars {
        out.push_str(&key(&k));
        out.push_str(" = ");
        out.push_str(&scalar(v)?);
        out.push('\n');
    }
    for (k, v) in nested {
        let (variant, args) = json_parts(v).ok_or("toml.encode: giá trị không phải Json")?;
        match variant {
            "Obj" => {
                let Value::Map(m) = args.first().ok_or("Json.Obj thiếu map")? else {
                    return Err("Json.Obj cần map".to_string());
                };
                path.push(k.clone());
                out.push('\n');
                out.push('[');
                out.push_str(&path_key(path));
                out.push_str("]\n");
                emit_table(m.iter(), path, out)?;
                path.pop();
            }
            "Arr" => {
                let Value::List(xs) = args.first().ok_or("Json.Arr thiếu list")? else {
                    return Err("Json.Arr cần list".to_string());
                };
                if !xs.is_empty() && xs.iter().all(|x| matches!(json_parts(x), Some(("Obj", _)))) {
                    path.push(k.clone());
                    for x in xs.iter() {
                        let (_, a) = json_parts(x).expect("đã kiểm");
                        let Value::Map(m) = a.first().ok_or("Json.Obj thiếu map")? else {
                            return Err("Json.Obj cần map".to_string());
                        };
                        out.push('\n');
                        out.push_str("[[");
                        out.push_str(&path_key(path));
                        out.push_str("]]\n");
                        emit_table(m.iter(), path, out)?;
                    }
                    path.pop();
                } else {
                    out.push_str(&key(&k));
                    out.push_str(" = ");
                    out.push_str(&inline_value(v)?);
                    out.push('\n');
                }
            }
            _ => {
                out.push_str(&key(&k));
                out.push_str(" = ");
                out.push_str(&inline_value(v)?);
                out.push('\n');
            }
        }
    }
    Ok(())
}

fn key_str(v: &Value) -> Result<String, String> {
    match v {
        Value::Str(s) => Ok(s.clone()),
        other => Err(format!(
            "toml.encode: khoá phải là str, được `{}`",
            other.show()
        )),
    }
}

fn path_key(path: &[String]) -> String {
    path.iter().map(|s| key(s)).collect::<Vec<_>>().join(".")
}

fn key(s: &str) -> String {
    if !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        s.to_string()
    } else {
        quote(s)
    }
}

fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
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
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn scalar(v: &Value) -> Result<String, String> {
    let (variant, args) = json_parts(v).ok_or("toml.encode: cần Json")?;
    match (variant, args.first()) {
        ("Str", Some(Value::Str(s))) => {
            // **ST-1393**: chuỗi date/time hợp lệ (offset/local date-time/date/time) ⇒ TOML
            // không quote; chuỗi thường hoặc date/time hỏng ⇒ quote như chuỗi.
            match crate::timeval::normalize_toml_datetime(s) {
                Some(Ok(canon)) => Ok(canon),
                _ => Ok(quote(s)),
            }
        }
        ("Bool", Some(Value::Bool(b))) => Ok(if *b { "true" } else { "false" }.to_string()),
        ("Num", Some(Value::Int(n))) => Ok(n.to_string()),
        ("Num", Some(Value::Float(f))) => Ok(float(*f)),
        ("Null", _) => Err("toml.encode: TOML không có null".to_string()),
        _ => Err(format!("toml.encode: không mã hoá được `{}`", v.show())),
    }
}

fn float(f: f64) -> String {
    if f.is_nan() {
        return "nan".to_string();
    }
    if f.is_infinite() {
        return if f.is_sign_negative() { "-inf" } else { "inf" }.to_string();
    }
    let s = format!("{f}");
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s
    } else {
        format!("{s}.0")
    }
}

fn inline_value(v: &Value) -> Result<String, String> {
    let (variant, args) = json_parts(v).ok_or("toml.encode: cần Json")?;
    match variant {
        "Arr" => {
            let Value::List(xs) = args.first().ok_or("Json.Arr thiếu list")? else {
                return Err("Json.Arr cần list".to_string());
            };
            let mut parts = Vec::with_capacity(xs.len());
            for x in xs.iter() {
                parts.push(inline_value(x)?);
            }
            Ok(format!("[{}]", parts.join(", ")))
        }
        "Obj" => {
            let Value::Map(m) = args.first().ok_or("Json.Obj thiếu map")? else {
                return Err("Json.Obj cần map".to_string());
            };
            let mut parts = Vec::new();
            let mut pairs: Vec<(String, &Value)> = Vec::new();
            for (k, v) in m.iter() {
                pairs.push((key_str(k)?, v));
            }
            pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            for (k, v) in pairs {
                parts.push(format!("{} = {}", key(&k), inline_value(v)?));
            }
            Ok(format!("{{ {} }}", parts.join(", ")))
        }
        _ => scalar(v),
    }
}
