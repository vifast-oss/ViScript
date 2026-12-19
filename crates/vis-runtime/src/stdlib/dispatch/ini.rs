// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 141 (VD-539)** — `std.ini`: wrapper mỏng quanh `vis_core::ini` (thuần, 0 host).
//! `ini.parse` lỗi cú pháp ⇒ `Err(Error)` dữ liệu; `ini.encode` khoá/NUL sai ⇒ `Err(Error)`.

use super::super::*;

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::IniParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            match vis_core::ini::parse(s) {
                Ok(cap) => Ok(Value::ok(Value::map(
                    cap.into_iter()
                        .map(|(k, v)| (Value::Str(k), Value::Str(v)))
                        .collect(),
                ))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::IniEncode => {
            let m = ban_do(name, &args[0], 0, span)?;
            let mut cap = Vec::with_capacity(m.iter().count());
            for (k, v) in m.iter() {
                let Value::Str(k) = k else {
                    return Ok(err_std(name, format!("`{name}`: khoá phải là `str`")));
                };
                let Value::Str(v) = v else {
                    return Ok(err_std(
                        name,
                        format!("`{name}`: giá trị của `{k}` phải là `str`"),
                    ));
                };
                cap.push((k.clone(), v.clone()));
            }
            match vis_core::ini::encode(&cap) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        _ => unreachable!("dispatch::ini::goi chỉ nhận StdId::Ini*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1189_encode_khoa_va_gia_tri_khong_phai_str_la_err() {
        for (m, needle) in [
            (
                vec![(Value::Int(1), Value::Str("v".into()))],
                "khoá phải là",
            ),
            (
                vec![(Value::Str("k".into()), Value::Int(2))],
                "giá trị của `k` phải là",
            ),
        ] {
            let v = goi(StdId::IniEncode, &[Value::map(m)], Span::default()).unwrap();
            match v {
                Value::Enum(e) if e.variant == "Err" => {
                    let msg = e.args[0].show();
                    assert!(msg.contains(needle), "{msg} không chứa {needle}");
                }
                other => panic!("cần Err, được {other:?}"),
            }
        }
    }
}
