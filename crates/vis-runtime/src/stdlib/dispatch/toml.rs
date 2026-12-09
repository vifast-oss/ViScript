// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 133 (VD-530)** — `std.toml`: wrapper mỏng quanh `vis_core::toml`.
//! Parser/encoder thuần nằm ở `vis-core`, không phụ thuộc host.

use super::super::*;

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::TomlDecode => {
            let s = chuoi(name, &args[0], 0, span)?;
            match vis_core::toml::decode(s) {
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(e, None))),
            }
        }
        StdId::TomlEncode => match vis_core::toml::encode(&args[0]) {
            Ok(s) => Ok(Value::ok(Value::Str(s))),
            Err(e) => Ok(Value::err(Value::ban_ghi_error(e, None))),
        },
        _ => unreachable!("dispatch::toml::goi chỉ nhận StdId::Toml*"),
    }
}
