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

/// **ST-597 (VD-664)** — đặt giá trị tại **dot-path** (`a.b.0`), trả cây mới (không sửa
/// đầu vào). `path=""` ⇒ thay gốc. Khoá `Obj` thiếu ⇒ **chỉ** tạo `Obj` trung gian (không
/// đoán `Arr`: khoá `"0"` của object là hợp lệ); `Arr` chỉ thay khi `idx < len`,
/// `idx >= len`/chỉ số không chính tắc ⇒ `Err` (v1 **không** append); đi qua scalar/`Null`
/// ⇒ `Err`; `Null` được **đặt** (khác `merge_patch` — ở đó `Null` là xoá khoá). Trần 128 đoạn.
pub fn set_path(root: &Value, path: &str, val: &Value) -> Result<Value, String> {
    if path.is_empty() {
        return Ok(val.clone());
    }
    let segs: Vec<&str> = path.split('.').collect();
    if segs.len() > 128 {
        return Err("đường dẫn quá sâu (> 128 đoạn)".to_string());
    }
    dat_path(root, &segs, val, 0)
}

fn chi_so_chinh_tac(seg: &str) -> Option<usize> {
    if seg.is_empty() || (seg.len() > 1 && seg.starts_with('0')) {
        return None;
    }
    if !seg.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    seg.parse().ok()
}

// Trung gian thiếu ⇒ **chỉ tạo `Obj`** (không đoán `Arr`: khoá `"0"` của object là hợp lệ,
// nên tạo mảng sẽ sai ngữ nghĩa).
fn dat_path(cur: &Value, segs: &[&str], val: &Value, sau: usize) -> Result<Value, String> {
    if sau >= segs.len() {
        return Ok(val.clone());
    }
    let seg = segs[sau];
    if seg.is_empty() {
        return Err("đoạn đường dẫn rỗng".to_string());
    }
    let (variant, args) = parts(cur).ok_or_else(|| "giá trị không phải Json".to_string())?;
    match variant {
        "Obj" => {
            let Value::Map(m) = args.first().ok_or_else(|| "Json.Obj hỏng".to_string())? else {
                return Err("Json.Obj hỏng".to_string());
            };
            let mut base = m.as_ref().clone();
            let cu = base
                .get_str(seg)
                .cloned()
                .unwrap_or_else(|| obj(VisMap::new()));
            let moi = dat_path(&cu, segs, val, sau + 1)?;
            base.insert(Value::Str(seg.to_string()), moi);
            Ok(obj(base))
        }
        "Arr" => {
            let Value::List(xs) = args.first().ok_or_else(|| "Json.Arr hỏng".to_string())? else {
                return Err("Json.Arr hỏng".to_string());
            };
            let idx = chi_so_chinh_tac(seg)
                .ok_or_else(|| format!("chỉ số mảng `{seg}` không chính tắc"))?;
            // **v1 (VD-664)**: chỉ `idx < len`; `idx == len` **không** append — người dùng
            // thêm phần tử bằng thao tác mảng rõ ràng, tránh mở rộng ngữ nghĩa `set`.
            if idx >= xs.len() {
                return Err(format!(
                    "chỉ số {idx} ngoài phạm vi mảng (độ dài {})",
                    xs.len()
                ));
            }
            let mut out = xs.to_vec();
            out[idx] = dat_path(&out[idx], segs, val, sau + 1)?;
            Ok(Value::enum_val("Json", "Arr", vec![Value::list(out)]))
        }
        other => Err(format!("không đi qua được `Json.{other}`")),
    }
}

/// **ST-600 (VD-667)** — xoá nút tại **dot-path**, trả cây mới. Strict: `path=""`, khoá/đoạn
/// trung gian thiếu, chỉ số OOB/không chính tắc, đi qua scalar/`Null` đều `Err`; `Arr` xoá
/// dịch trái (không thưa). Trần 128 đoạn.
pub fn remove_path(root: &Value, path: &str) -> Result<Value, String> {
    if path.is_empty() {
        return Err("không thể xoá gốc bằng đường dẫn rỗng".to_string());
    }
    let segs: Vec<&str> = path.split('.').collect();
    if segs.len() > 128 {
        return Err("đường dẫn quá sâu (> 128 đoạn)".to_string());
    }
    xoa_path(root, &segs, 0)
}

fn xoa_path(cur: &Value, segs: &[&str], sau: usize) -> Result<Value, String> {
    let seg = segs[sau];
    if seg.is_empty() {
        return Err("đoạn đường dẫn rỗng".to_string());
    }
    let cuoi = sau + 1 == segs.len();
    let (variant, args) = parts(cur).ok_or_else(|| "giá trị không phải Json".to_string())?;
    match variant {
        "Obj" => {
            let Value::Map(m) = args.first().ok_or_else(|| "Json.Obj hỏng".to_string())? else {
                return Err("Json.Obj hỏng".to_string());
            };
            let mut base = m.as_ref().clone();
            if cuoi {
                if base.remove(&Value::Str(seg.to_string())).is_none() {
                    return Err(format!("không tìm thấy khoá `{seg}`"));
                }
            } else {
                let cu = base
                    .get_str(seg)
                    .cloned()
                    .ok_or_else(|| format!("không tìm thấy khoá `{seg}`"))?;
                let moi = xoa_path(&cu, segs, sau + 1)?;
                base.insert(Value::Str(seg.to_string()), moi);
            }
            Ok(obj(base))
        }
        "Arr" => {
            let Value::List(xs) = args.first().ok_or_else(|| "Json.Arr hỏng".to_string())? else {
                return Err("Json.Arr hỏng".to_string());
            };
            let idx = chi_so_chinh_tac(seg)
                .ok_or_else(|| format!("chỉ số mảng `{seg}` không chính tắc"))?;
            if idx >= xs.len() {
                return Err(format!(
                    "chỉ số {idx} ngoài phạm vi mảng (độ dài {})",
                    xs.len()
                ));
            }
            let mut out = xs.to_vec();
            if cuoi {
                out.remove(idx);
            } else {
                out[idx] = xoa_path(&out[idx], segs, sau + 1)?;
            }
            Ok(Value::enum_val("Json", "Arr", vec![Value::list(out)]))
        }
        other => Err(format!("không đi qua được `Json.{other}`")),
    }
}

/// **ST-603 (VD-671)** — tách pointer RFC 6901 thành các đoạn đã unescape; `""` ⇒ gốc.
/// Pointer phải rỗng hoặc bắt đầu `/`; escape `~` hỏng ⇒ `Err`.
fn tach_pointer(p: &str) -> Result<Vec<String>, String> {
    if p.is_empty() {
        return Ok(Vec::new());
    }
    let rest = p
        .strip_prefix('/')
        .ok_or_else(|| "pointer phải bắt đầu bằng `/` (hoặc rỗng cho gốc)".to_string())?;
    let mut out = Vec::new();
    for raw in rest.split('/') {
        let seg = giai_doan(raw)
            .ok_or_else(|| format!("pointer hỏng: escape `~` không hợp lệ trong `{raw}`"))?;
        out.push(seg);
    }
    if out.len() > 128 {
        return Err("pointer quá sâu (> 128 đoạn)".to_string());
    }
    Ok(out)
}

/// **ST-603 (VD-671)** — đặt giá trị tại **JSON Pointer** (RFC 6901), trả cây mới.
/// `pointer=""` ⇒ thay gốc; trung gian thiếu chỉ tạo `Obj` (không đoán `Arr`); `Arr` chỉ
/// `idx < len`; `-` (append) ⇒ `Err` (nhất quán `set_path` v1 — không có append); đoạn rỗng
/// hợp lệ cho khoá `Obj`; đi qua scalar/`Null` ⇒ `Err`; trần 128 đoạn.
pub fn set_pointer(root: &Value, pointer: &str, val: &Value) -> Result<Value, String> {
    let segs = tach_pointer(pointer)?;
    if segs.is_empty() {
        return Ok(val.clone());
    }
    dat_pointer(root, &segs, val, 0)
}

fn dat_pointer(cur: &Value, segs: &[String], val: &Value, sau: usize) -> Result<Value, String> {
    let seg = segs[sau].as_str();
    let cuoi = sau + 1 == segs.len();
    let (variant, args) = parts(cur).ok_or_else(|| "giá trị không phải Json".to_string())?;
    match variant {
        "Obj" => {
            let Value::Map(m) = args.first().ok_or_else(|| "Json.Obj hỏng".to_string())? else {
                return Err("Json.Obj hỏng".to_string());
            };
            let mut base = m.as_ref().clone();
            if cuoi {
                base.insert(Value::Str(seg.to_string()), val.clone());
            } else {
                let cu = base
                    .get_str(seg)
                    .cloned()
                    .unwrap_or_else(|| obj(VisMap::new()));
                let moi = dat_pointer(&cu, segs, val, sau + 1)?;
                base.insert(Value::Str(seg.to_string()), moi);
            }
            Ok(obj(base))
        }
        "Arr" => {
            let Value::List(xs) = args.first().ok_or_else(|| "Json.Arr hỏng".to_string())? else {
                return Err("Json.Arr hỏng".to_string());
            };
            if seg == "-" {
                return Err("phần tử `-` (append) chưa hỗ trợ trong `set_pointer`".to_string());
            }
            let idx = chi_so_chinh_tac(seg)
                .ok_or_else(|| format!("chỉ số mảng `{seg}` không chính tắc"))?;
            if idx >= xs.len() {
                return Err(format!(
                    "chỉ số {idx} ngoài phạm vi mảng (độ dài {})",
                    xs.len()
                ));
            }
            let mut out = xs.to_vec();
            if cuoi {
                out[idx] = val.clone();
            } else {
                out[idx] = dat_pointer(&out[idx], segs, val, sau + 1)?;
            }
            Ok(Value::enum_val("Json", "Arr", vec![Value::list(out)]))
        }
        other => Err(format!("không đi qua được `Json.{other}`")),
    }
}

/// **ST-603 (VD-671)** — xoá nút tại **JSON Pointer** (RFC 6901), trả cây mới. Strict như
/// `remove_path`: `pointer=""`, đoạn thiếu, Arr OOB/`-`/không chính tắc, scalar/`Null` ⇒ `Err`;
/// Arr xoá dịch trái; đoạn rỗng hợp lệ cho khoá `Obj`; trần 128 đoạn.
pub fn remove_pointer(root: &Value, pointer: &str) -> Result<Value, String> {
    let segs = tach_pointer(pointer)?;
    if segs.is_empty() {
        return Err("không thể xoá gốc bằng pointer rỗng".to_string());
    }
    xoa_pointer(root, &segs, 0)
}

fn xoa_pointer(cur: &Value, segs: &[String], sau: usize) -> Result<Value, String> {
    let seg = segs[sau].as_str();
    let cuoi = sau + 1 == segs.len();
    let (variant, args) = parts(cur).ok_or_else(|| "giá trị không phải Json".to_string())?;
    match variant {
        "Obj" => {
            let Value::Map(m) = args.first().ok_or_else(|| "Json.Obj hỏng".to_string())? else {
                return Err("Json.Obj hỏng".to_string());
            };
            let mut base = m.as_ref().clone();
            if cuoi {
                if base.remove(&Value::Str(seg.to_string())).is_none() {
                    return Err(format!("không tìm thấy khoá `{seg}`"));
                }
            } else {
                let cu = base
                    .get_str(seg)
                    .cloned()
                    .ok_or_else(|| format!("không tìm thấy khoá `{seg}`"))?;
                let moi = xoa_pointer(&cu, segs, sau + 1)?;
                base.insert(Value::Str(seg.to_string()), moi);
            }
            Ok(obj(base))
        }
        "Arr" => {
            let Value::List(xs) = args.first().ok_or_else(|| "Json.Arr hỏng".to_string())? else {
                return Err("Json.Arr hỏng".to_string());
            };
            if seg == "-" {
                return Err("phần tử `-` không xoá được".to_string());
            }
            let idx = chi_so_chinh_tac(seg)
                .ok_or_else(|| format!("chỉ số mảng `{seg}` không chính tắc"))?;
            if idx >= xs.len() {
                return Err(format!(
                    "chỉ số {idx} ngoài phạm vi mảng (độ dài {})",
                    xs.len()
                ));
            }
            let mut out = xs.to_vec();
            if cuoi {
                out.remove(idx);
            } else {
                out[idx] = xoa_pointer(&out[idx], segs, sau + 1)?;
            }
            Ok(Value::enum_val("Json", "Arr", vec![Value::list(out)]))
        }
        other => Err(format!("không đi qua được `Json.{other}`")),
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
