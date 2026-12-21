// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 132 (VD-529)** — helper `std.json` trên enum dựng sẵn `Json`
//! (`Value::Enum { name: "Json", variant: Null|Bool|Num|Str|Arr|Obj }`).
//!
//! `get_path` dùng **dot-path** (`a.b.0`): đoạn toàn chữ số là **chỉ số mảng** khi
//! node hiện tại là `Arr`; với `Obj` đoạn luôn là **khoá** (kể cả `"0"`). Đường dẫn
//! rỗng trả chính gốc; khoá thiếu/index sai/đi nhầm kiểu ⇒ `None`. `as_int` chỉ nhận
//! `Num(Int)`; `as_float` nhận cả `Num(Int)`/`Num(Float)` hữu hạn; các `as_*` khác
//! đúng biến thể ⇒ `Some`, sai ⇒ `None`; `is_null` ⇔ biến thể `Null`.

use super::super::*;

fn json_enum(v: &Value) -> Option<(&str, &[Value])> {
    match v.as_enum() {
        Some((e, variant, args)) if e == "Json" => Some((variant, args)),
        _ => None,
    }
}

fn json_arg<'a>(args: &'a [Value], i: usize, ten: &str) -> (&'a str, &'a [Value]) {
    match json_enum(&args[i]) {
        Some((variant, a)) => (variant, a),
        None => unreachable!("`{ten}`: đối số {} đã được kiểm là Json", i + 1),
    }
}

/// **ST-1454 (0.16-4A/VD-1047)** — mượn node con theo đoạn (không clone trung gian, tra map
/// bằng `get_str` không cấp chuỗi khoá), giữ nguyên ngữ nghĩa `get_path`.
fn tra<'a>(cur: &'a Value, seg: &str) -> Option<&'a Value> {
    let (variant, a) = json_enum(cur)?;
    match variant {
        "Arr" => {
            let Value::List(xs) = a.first()? else {
                return None;
            };
            // Chỉ số chính tắc: toàn chữ số, không dấu, không số 0 đứng đầu (trừ "0").
            if seg.is_empty() || (seg.len() > 1 && seg.starts_with('0')) {
                return None;
            }
            if !seg.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let idx: usize = seg.parse().ok()?;
            xs.get(idx)
        }
        "Obj" => {
            let Value::Map(kv) = a.first()? else {
                return None;
            };
            kv.get_str(seg)
        }
        _ => None,
    }
}

/// **ST-579 (VD-651)** — phân giải dot-path tới node; rỗng ⇒ gốc, sai/thiếu ⇒ `None`.
fn lay_node(args: &[Value], name: &str) -> Option<Value> {
    let path = match &args[1] {
        Value::Str(s) => s,
        _ => unreachable!("`{name}`: đối số 2 đã được kiểm là str"),
    };
    let mut cur = &args[0];
    if !path.is_empty() {
        for seg in path.split('.') {
            if seg.is_empty() {
                return None;
            }
            cur = tra(cur, seg)?;
        }
    }
    Some(cur.clone())
}

/// **ST-580 (VD-652)** — phân giải RFC 6901 tới node; `None` nếu pointer hỏng/thiếu.
fn lay_pointer(args: &[Value], name: &str) -> Option<Value> {
    let ptr = match &args[1] {
        Value::Str(s) => s,
        _ => unreachable!("`{name}`: đối số 2 đã được kiểm là str"),
    };
    vis_core::json::patch::pointer(&args[0], ptr)
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::JsonGetPath => Ok(Value::opt(lay_node(args, name))),
        // **ST-579 (VD-651)**: `get_path` + `as_*` trong một lời gọi; thiếu khoá/đi sai
        // kiểu/đường dẫn hỏng ⇒ `None` (giữ phân biệt với giá trị sai kiểu).
        StdId::JsonGetPathStr => {
            let Some(node) = lay_node(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Str", Some(Value::Str(s))) => Ok(Value::opt(Some(Value::Str(s.clone())))),
                _ => Ok(Value::none()),
            }
        }
        // **ST-594 (VD-663)**: bản typed cho `Arr`/`Obj` — thiếu/sai kiểu ⇒ `None`.
        StdId::JsonGetPathList => {
            let Some(node) = lay_node(args, name) else {
                return Ok(Value::none());
            };
            match json_enum(&node) {
                Some(("Arr", a)) => match a.first() {
                    Some(Value::List(xs)) => Ok(Value::opt(Some(Value::list(xs.to_vec())))),
                    _ => Ok(Value::none()),
                },
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonGetPathMap => {
            let Some(node) = lay_node(args, name) else {
                return Ok(Value::none());
            };
            match json_enum(&node) {
                Some(("Obj", a)) => match a.first() {
                    Some(Value::Map(kv)) => Ok(Value::opt(Some(Value::Map(kv.clone())))),
                    _ => Ok(Value::none()),
                },
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonGetPathInt => {
            let Some(node) = lay_node(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Num", Some(Value::Int(n))) => Ok(Value::opt(Some(Value::Int(*n)))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonGetPathBool => {
            let Some(node) = lay_node(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Bool", Some(Value::Bool(b))) => Ok(Value::opt(Some(Value::Bool(*b)))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonGetPathFloat => {
            let Some(node) = lay_node(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Num", Some(Value::Int(n))) => Ok(Value::opt(Some(Value::Float(*n as f64)))),
                ("Num", Some(Value::Float(f))) if f.is_finite() => {
                    Ok(Value::opt(Some(Value::Float(*f))))
                }
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonAsStr => {
            let (variant, a) = json_arg(args, 0, name);
            match (variant, a.first()) {
                ("Str", Some(Value::Str(s))) => Ok(Value::opt(Some(Value::Str(s.clone())))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonAsInt => {
            let (variant, a) = json_arg(args, 0, name);
            match (variant, a.first()) {
                ("Num", Some(Value::Int(n))) => Ok(Value::opt(Some(Value::Int(*n)))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonAsFloat => {
            let (variant, a) = json_arg(args, 0, name);
            match (variant, a.first()) {
                ("Num", Some(Value::Int(n))) => Ok(Value::opt(Some(Value::Float(*n as f64)))),
                ("Num", Some(Value::Float(f))) if f.is_finite() => {
                    Ok(Value::opt(Some(Value::Float(*f))))
                }
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonAsBool => {
            let (variant, a) = json_arg(args, 0, name);
            match (variant, a.first()) {
                ("Bool", Some(Value::Bool(b))) => Ok(Value::opt(Some(Value::Bool(*b)))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonAsList => {
            let (variant, a) = json_arg(args, 0, name);
            match (variant, a.first()) {
                ("Arr", Some(Value::List(xs))) => Ok(Value::opt(Some(Value::list(xs.to_vec())))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonAsMap => {
            let (variant, a) = json_arg(args, 0, name);
            match (variant, a.first()) {
                ("Obj", Some(Value::Map(kv))) => Ok(Value::opt(Some(Value::Map(kv.clone())))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonPointer => {
            let _ = json_arg(args, 0, name);
            Ok(Value::opt(lay_pointer(args, name)))
        }
        // **ST-580 (VD-652)**: `pointer` + `as_*` một lời gọi; thiếu/sai kiểu ⇒ `None`.
        StdId::JsonPointerStr => {
            let Some(node) = lay_pointer(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Str", Some(Value::Str(s))) => Ok(Value::opt(Some(Value::Str(s.clone())))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonPointerInt => {
            let Some(node) = lay_pointer(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Num", Some(Value::Int(n))) => Ok(Value::opt(Some(Value::Int(*n)))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonPointerBool => {
            let Some(node) = lay_pointer(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Bool", Some(Value::Bool(b))) => Ok(Value::opt(Some(Value::Bool(*b)))),
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonPointerFloat => {
            let Some(node) = lay_pointer(args, name) else {
                return Ok(Value::none());
            };
            let Some((variant, a)) = json_enum(&node) else {
                return Ok(Value::none());
            };
            match (variant, a.first()) {
                ("Num", Some(Value::Int(n))) => Ok(Value::opt(Some(Value::Float(*n as f64)))),
                ("Num", Some(Value::Float(f))) if f.is_finite() => {
                    Ok(Value::opt(Some(Value::Float(*f))))
                }
                _ => Ok(Value::none()),
            }
        }
        StdId::JsonMergePatch => {
            let _ = json_arg(args, 0, name);
            let _ = json_arg(args, 1, name);
            Ok(vis_core::json::patch::merge_patch(&args[0], &args[1]))
        }
        // **ST-597 (VD-664)**: đặt giá trị tại dot-path; lỗi dữ liệu ⇒ `Err(Error)`.
        StdId::JsonSetPath => {
            let _ = json_arg(args, 0, name);
            let path = chuoi(name, &args[1], 1, span)?;
            let _ = json_arg(args, 2, name);
            match vis_core::json::patch::set_path(&args[0], path, &args[2]) {
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(crate::stdlib::helper::chung::err_std(
                    name,
                    format!("`{name}`: {e}"),
                )),
            }
        }
        // **ST-600 (VD-667)**: xoá nút tại dot-path (strict); lỗi dữ liệu ⇒ `Err(Error)`.
        StdId::JsonRemovePath => {
            let _ = json_arg(args, 0, name);
            let path = chuoi(name, &args[1], 1, span)?;
            match vis_core::json::patch::remove_path(&args[0], path) {
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(crate::stdlib::helper::chung::err_std(
                    name,
                    format!("`{name}`: {e}"),
                )),
            }
        }
        // **ST-603 (VD-671)**: sửa/xoá theo JSON Pointer — khoá chứa `.`/`/`/`~`; strict.
        StdId::JsonSetPointer => {
            let _ = json_arg(args, 0, name);
            let ptr = chuoi(name, &args[1], 1, span)?;
            match vis_core::json::patch::set_pointer(&args[0], ptr, &args[2]) {
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(crate::stdlib::helper::chung::err_std(
                    name,
                    format!("`{name}`: {e}"),
                )),
            }
        }
        StdId::JsonRemovePointer => {
            let _ = json_arg(args, 0, name);
            let ptr = chuoi(name, &args[1], 1, span)?;
            match vis_core::json::patch::remove_pointer(&args[0], ptr) {
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(crate::stdlib::helper::chung::err_std(
                    name,
                    format!("`{name}`: {e}"),
                )),
            }
        }
        StdId::JsonIsNull => {
            let (variant, a) = json_arg(args, 0, name);
            Ok(Value::Bool(variant == "Null" && a.is_empty()))
        }
        _ => unreachable!("dispatch::json::goi chỉ nhận StdId::JsonGetPath/As*/IsNull"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(s: &str) -> Value {
        vis_core::json::decode_strict_boc(s).expect("JSON hợp lệ")
    }

    fn goi1(id: StdId, a: Value) -> Value {
        goi(id, &[a], Span::new(0, 0)).unwrap()
    }

    fn goi2(id: StdId, a: Value, b: Value) -> Value {
        goi(id, &[a, b], Span::new(0, 0)).unwrap()
    }

    fn bang(a: Value, b: Value) {
        assert!(a.eq_value(&b), "{} != {}", a.show(), b.show());
    }

    #[test]
    fn get_path_obj_arr_va_loi() {
        let v = j(r#"{"a":1,"b":[true,null,"x"],"c":{"d":2.5},"0":"zero"}"#);
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("a".into())),
            Value::opt(Some(j("1"))),
        );
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("b.1".into())),
            Value::opt(Some(j("null"))),
        );
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("c.d".into())),
            Value::opt(Some(j("2.5"))),
        );
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("0".into())),
            Value::opt(Some(j(r#""zero""#))),
        );
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("".into())),
            Value::opt(Some(v.clone())),
        );
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("b.9".into())),
            Value::none(),
        );
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("a.b".into())),
            Value::none(),
        );
        bang(
            goi2(StdId::JsonGetPath, v.clone(), Value::Str("b.01".into())),
            Value::none(),
        );
        bang(
            goi2(StdId::JsonGetPath, v, Value::Str("a..b".into())),
            Value::none(),
        );
    }

    #[test]
    fn as_str_int_float_bool() {
        bang(
            goi1(StdId::JsonAsStr, j(r#""x""#)),
            Value::opt(Some(Value::Str("x".into()))),
        );
        bang(goi1(StdId::JsonAsStr, j("1")), Value::none());
        bang(
            goi1(StdId::JsonAsInt, j("7")),
            Value::opt(Some(Value::Int(7))),
        );
        bang(goi1(StdId::JsonAsInt, j("7.0")), Value::none());
        bang(
            goi1(StdId::JsonAsFloat, j("7")),
            Value::opt(Some(Value::Float(7.0))),
        );
        bang(
            goi1(StdId::JsonAsFloat, j("2.5")),
            Value::opt(Some(Value::Float(2.5))),
        );
        bang(
            goi1(StdId::JsonAsBool, j("true")),
            Value::opt(Some(Value::Bool(true))),
        );
        bang(
            goi1(StdId::JsonAsBool, j("false")),
            Value::opt(Some(Value::Bool(false))),
        );
        bang(goi1(StdId::JsonAsBool, j("0")), Value::none());
    }

    #[test]
    fn as_list_as_map_is_null() {
        let arr = j("[1, true, null]");
        let Value::Enum(_) = goi1(StdId::JsonAsList, arr.clone()) else {
            panic!("as_list phải trả Option");
        };
        let map = j(r#"{"a":1,"b":2}"#);
        let Value::Enum(_) = goi1(StdId::JsonAsMap, map.clone()) else {
            panic!("as_map phải trả Option");
        };
        bang(goi1(StdId::JsonAsList, j("null")), Value::none());
        bang(goi1(StdId::JsonAsMap, j("[]")), Value::none());
        bang(goi1(StdId::JsonIsNull, j("null")), Value::Bool(true));
        bang(goi1(StdId::JsonIsNull, j("false")), Value::Bool(false));
        bang(goi1(StdId::JsonIsNull, j("0")), Value::Bool(false));
        // Đối số không phải Json (unit test trực tiếp) phải không panic.
        assert!(json_enum(&Value::Int(1)).is_none());
        let _ = (arr, map);
    }
}
