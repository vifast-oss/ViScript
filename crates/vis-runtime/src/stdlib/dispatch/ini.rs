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
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        StdId::IniEncode => {
            let m = ban_do(name, &args[0], 0, span)?;
            let mut cap = Vec::with_capacity(m.iter().count());
            for (k, v) in m.iter() {
                let Value::Str(k) = k else {
                    return Err(loi(format!("`{name}`: khoá phải là `str`"), span));
                };
                let Value::Str(v) = v else {
                    return Err(loi(
                        format!("`{name}`: giá trị của `{k}` phải là `str`"),
                        span,
                    ));
                };
                cap.push((k.clone(), v.clone()));
            }
            match vis_core::ini::encode(&cap) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        _ => unreachable!("dispatch::ini::goi chỉ nhận StdId::Ini*"),
    }
}
