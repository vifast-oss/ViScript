// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 135 (VD-533)** — `std.log`: lọc theo `VIS_LOG_LEVEL`, định dạng theo
//! `VIS_LOG_FORMAT`, ghi **stderr** qua [`Host::io`](crate::builtin::Host::io).
//!
//! Logic lọc/định dạng thuần nằm ở `vis_core::log` (tất định, không timestamp). Thiếu
//! `EnvHost`/`IoHost` ⇒ `VS0604` như `std.io`; env sai (level/format lạ) ⇒ `Err(Error)`
//! dữ liệu, **không** trap và **không** ghi im lặng.

use super::super::*;
use vis_core::log::{dung_json, enabled, json_line, parse_level, text_line, Level};

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    let (level, msg, fields) = match id {
        StdId::LogDebug => (Level::Debug, chuoi(name, &args[0], 0, span)?, Vec::new()),
        StdId::LogInfo => (Level::Info, chuoi(name, &args[0], 0, span)?, Vec::new()),
        StdId::LogWarn => (Level::Warn, chuoi(name, &args[0], 0, span)?, Vec::new()),
        StdId::LogError => (Level::Error, chuoi(name, &args[0], 0, span)?, Vec::new()),
        StdId::LogWithFields => {
            let lv = chuoi(name, &args[0], 0, span)?;
            let Some(level) = parse_level(lv) else {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: mức log `{lv}` không hợp lệ (debug|info|warn|error)"),
                    None,
                )));
            };
            if level == Level::Off {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: mức `off` chỉ dùng cho VIS_LOG_LEVEL, không để phát log"),
                    None,
                )));
            }
            let msg = chuoi(name, &args[1], 1, span)?;
            let fields = match lay_truong(name, &args[2], 2, span)? {
                Ok(f) => f,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            (level, msg, fields)
        }
        _ => unreachable!("dispatch::log::goi chỉ nhận StdId::Log*"),
    };

    let env_level = host
        .env()
        .ok_or_else(|| khong_host(name, span))?
        .get_cau_hinh("VIS_LOG_LEVEL");
    let env_fmt = host
        .env()
        .ok_or_else(|| khong_host(name, span))?
        .get_cau_hinh("VIS_LOG_FORMAT");

    match enabled(env_level.as_deref(), level) {
        Ok(true) => {}
        Ok(false) => return Ok(Value::ok(Value::Unit)),
        Err(e) => {
            return Ok(Value::err(Value::ban_ghi_error(
                format!("`{name}`: {e}"),
                None,
            )))
        }
    }
    let json = match dung_json(env_fmt.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            return Ok(Value::err(Value::ban_ghi_error(
                format!("`{name}`: {e}"),
                None,
            )))
        }
    };
    let line = if json {
        json_line(level, msg, &fields)
    } else {
        text_line(level, msg, &fields)
    };
    let io = host.io().ok_or_else(|| khong_host(name, span))?;
    match io.eprintln(&line) {
        Ok(()) => Ok(Value::ok(Value::Unit)),
        Err(e) => Ok(Value::err(Value::ban_ghi_error(
            format!("`{name}`: ghi stderr lỗi: {e}"),
            None,
        ))),
    }
}

/// **ST-1245** — bóc `map[str, str]`; lỗi khoá/giá trị trả chuỗi để `log.with_fields`
/// (`Result`) phát `Err(Error)` dữ liệu thay vì trap `VS0501`.
fn lay_truong(
    name: &str,
    v: &Value,
    i: usize,
    span: Span,
) -> Result<Result<Vec<(String, String)>, String>, Abort> {
    let m = ban_do(name, v, i, span)?;
    let mut out = Vec::with_capacity(m.iter().count());
    for (k, val) in m.iter() {
        let Value::Str(k) = k else {
            return Ok(Err(format!(
                "`{name}`: khoá của fields phải là `str`, được `{}`",
                k.show()
            )));
        };
        let Value::Str(val) = val else {
            return Ok(Err(format!(
                "`{name}`: giá trị field `{k}` phải là `str`, được `{}`",
                val.show()
            )));
        };
        out.push((k.clone(), val.clone()));
    }
    Ok(Ok(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1245_log_with_fields_sai_kieu_la_err_du_lieu() {
        for m in [
            vec![(Value::Int(1), Value::Str("v".into()))],
            vec![(Value::Str("k".into()), Value::Int(2))],
        ] {
            let v = Value::map(m);
            match lay_truong("log.with_fields", &v, 2, Span::default()).unwrap() {
                Err(msg) => assert!(msg.contains("phải là `str`"), "{msg}"),
                Ok(_) => panic!("fields sai kiểu phải trả Err dữ liệu"),
            }
        }
    }
}
