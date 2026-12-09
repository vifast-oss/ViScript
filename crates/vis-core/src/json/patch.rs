// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 136 (VD-534)** — thao tác cây `Json`: JSON Pointer (RFC 6901) + Merge Patch (RFC 7386).
//!
//! Thuần `Value`, 0 host; `pointer` trả `Option` (không khớp/đi nhầm kiểu/chỉ số sai ⇒ `None`),
//! `merge_patch` trả cây mới (không sửa đầu vào; `Null` trong patch ⇒ xoá khoá).

use crate::value::{Value, VisMap};

fn parts(v: &Value) -> Option<(&str, &[Value])> {
    match v.as_enum() {
        Some((e, variant, args)) if e == "Json" => Some((variant, args)),
        _ => None,
    }
}

fn rong() -> Value {
    Value::enum_val("Json", "Null", Vec::new())
}

fn obj(m: VisMap) -> Value {
    Value::enum_val("Json", "Obj", vec![Value::Map(std::rc::Rc::new(m))])
}

/// Giải mã một đoạn pointer: `~1` ⇒ `/`, `~0` ⇒ `~`; `~` không theo sau `0`/`1` ⇒ `None`.
fn giai_doan(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '~' {
            match it.next() {
                Some('0') => out.push('~'),
                Some('1') => out.push('/'),
                _ => return None,
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

fn buoc(cur: &Value, seg: &str) -> Option<Value> {
    let (variant, args) = parts(cur)?;
    match variant {
        "Arr" => {
            let Value::List(xs) = args.first()? else {
                return None;
            };
            if seg.is_empty() || (seg.len() > 1 && seg.starts_with('0')) {
                return None;
            }
            if !seg.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let idx: usize = seg.parse().ok()?;
            xs.get(idx).cloned()
        }
        "Obj" => {
            let Value::Map(m) = args.first()? else {
                return None;
            };
            m.get_str(seg).cloned()
        }
        _ => None,
    }
}

/// JSON Pointer RFC 6901: `""` ⇒ gốc; phải bắt đầu `/`; `~0`/`~1` giải mã; Array chỉ nhận
/// chỉ số chính tắc (không âm/không 0 đứng đầu); thiếu/sai kiểu ⇒ `None`.
pub fn pointer(root: &Value, ptr: &str) -> Option<Value> {
    if ptr.is_empty() {
        return Some(root.clone());
    }
    if !ptr.starts_with('/') {
        return None;
    }
    let mut cur = root.clone();
    for raw in ptr[1..].split('/') {
        let seg = giai_doan(raw)?;
        cur = buoc(&cur, &seg)?;
    }
    Some(cur)
}

fn la_null(v: &Value) -> bool {
    matches!(parts(v), Some(("Null", _)))
}

fn la_obj(v: &Value) -> Option<&VisMap> {
    match parts(v) {
        Some(("Obj", args)) => match args.first() {
            Some(Value::Map(m)) => Some(m),
            _ => None,
        },
        _ => None,
    }
}

/// JSON Merge Patch RFC 7386: patch không phải object ⇒ thay thế; object ⇒ gộp đệ quy,
/// giá trị `Null` trong patch ⇒ **xoá** khoá. Không sửa đầu vào.
pub fn merge_patch(target: &Value, patch: &Value) -> Value {
    merge_patch_sau(target, patch, 0)
}

fn merge_patch_sau(target: &Value, patch: &Value, sau: usize) -> Value {
    let Some(pm) = la_obj(patch) else {
        return patch.clone();
    };
    if sau >= 128 {
        // Chặn đệ quy phá ngăn xếp trên cây dựng tay; patch quá sâu ⇒ thay thế nguyên khối.
        return patch.clone();
    }
    let mut base = match la_obj(target) {
        Some(m) => m.clone(),
        None => VisMap::new(),
    };
    for (k, v) in pm.iter() {
        let Value::Str(k) = k else {
            continue;
        };
        if la_null(v) {
            base.remove(&Value::Str(k.clone()));
        } else {
            let cu = base.get_str(k).cloned().unwrap_or_else(rong);
            let moi = merge_patch_sau(&cu, v, sau + 1);
            base.insert(Value::Str(k.clone()), moi);
        }
    }
    obj(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(s: &str) -> Value {
        crate::json::decode_strict_boc(s).expect("JSON hợp lệ")
    }

    fn show(v: &Value) -> String {
        let mut out = String::new();
        crate::json::encode::json_impl(v, false, &mut out, false).expect("encode");
        out
    }

    #[test]
    fn pointer_goc_va_long() {
        let v = j(r#"{"a":{"b":[10,20,{"c":true}]},"a/b":1,"a~b":2,"":3}"#);
        assert!(pointer(&v, "").is_some());
        assert_eq!(show(&pointer(&v, "/a/b/0").unwrap()), "10");
        assert_eq!(show(&pointer(&v, "/a/b/2/c").unwrap()), "true");
        assert_eq!(show(&pointer(&v, "/a~1b").unwrap()), "1");
        assert_eq!(show(&pointer(&v, "/a~0b").unwrap()), "2");
        assert_eq!(show(&pointer(&v, "/").unwrap()), "3");
        assert!(pointer(&v, "a").is_none());
        assert!(pointer(&v, "/a/b/01").is_none());
        assert!(pointer(&v, "/a/b/-").is_none());
        assert!(pointer(&v, "/a/b/3").is_none());
        assert!(pointer(&v, "/a/x").is_none());
        assert!(pointer(&v, "/a~2").is_none());
        assert!(pointer(&v, "/a/b/0/x").is_none());
    }

    #[test]
    fn merge_patch_rfc_va_khong_sua_goc() {
        let target = j(r#"{"a":"b","c":{"d":"e","f":"g"},"list":[1,2]}"#);
        let patch = j(r#"{"a":"z","c":{"f":null,"h":"i"},"list":[3],"add":1}"#);
        let out = merge_patch(&target, &patch);
        assert_eq!(
            show(&out),
            r#"{"a":"z","c":{"d":"e","h":"i"},"list":[3],"add":1}"#
        );
        // Gốc không đổi.
        assert_eq!(
            show(&target),
            r#"{"a":"b","c":{"d":"e","f":"g"},"list":[1,2]}"#
        );
        // Patch vô hướng/array thay thế toàn bộ.
        assert_eq!(show(&merge_patch(&target, &j("[1]"))), "[1]");
        assert_eq!(show(&merge_patch(&target, &j("null"))), "null");
        assert_eq!(show(&merge_patch(&j("1"), &j(r#"{"a":2}"#))), r#"{"a":2}"#);
    }
}
