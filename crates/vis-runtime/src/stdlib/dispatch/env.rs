// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — dispatch `std.env.*` (chỉ qua [`Host::env`](crate::builtin::Host::env)).
//!
//! `get`/`home_dir` trả `str?`: thiếu biến **hoặc** giá trị không phải UTF-8 ⇒ `None`;
//! `has` phân biệt được trường hợp "có biến nhưng không đọc được". `vars` sắp theo tên
//! **byte** trước khi dựng `map[str, str]` để kết quả tất định. `temp_dir` trả
//! `Result[str, Error]` vì đường dẫn tạm có thể lỗi/không UTF-8.

use super::super::*;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::EnvGet => {
            let ten = chuoi(name, &args[0], 0, span)?;
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            Ok(Value::opt(h.get(ten).map(Value::Str)))
        }
        StdId::EnvHas => {
            let ten = chuoi(name, &args[0], 0, span)?;
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            Ok(Value::Bool(h.has(ten)))
        }
        StdId::EnvVars => {
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            let mut ds = h.vars();
            // Tất định: host có thể trả thứ tự tuỳ ý (Windows/Unix khác nhau).
            ds.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(Value::map(
                ds.into_iter()
                    .map(|(k, v)| (Value::Str(k), Value::Str(v)))
                    .collect(),
            ))
        }
        StdId::EnvOs => {
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            Ok(Value::Str(h.os()))
        }
        StdId::EnvArch => {
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            Ok(Value::Str(h.arch()))
        }
        StdId::EnvHomeDir => {
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            Ok(Value::opt(h.home_dir().map(Value::Str)))
        }
        StdId::EnvTempDir => {
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            let r = h.temp_dir();
            hop_nhat_fs(r.map(Value::Str), span)
        }
        StdId::EnvGetOr => {
            let ten = chuoi(name, &args[0], 0, span)?;
            let mac = chuoi(name, &args[1], 1, span)?;
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            Ok(Value::Str(h.get(ten).unwrap_or_else(|| mac.to_string())))
        }
        StdId::EnvRequire => {
            let ten = chuoi(name, &args[0], 0, span)?;
            let h = host.env().ok_or_else(|| khong_host(name, span))?;
            match h.get(ten) {
                Some(v) => Ok(Value::ok(Value::Str(v))),
                None => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: thiếu biến môi trường `{ten}`"),
                    None,
                ))),
            }
        }
        StdId::EnvParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            match vis_core::env::parse_dotenv(s) {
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
        _ => unreachable!("dispatch::env::goi chỉ nhận StdId::Env*"),
    }
}
