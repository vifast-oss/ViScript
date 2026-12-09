// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 135 (VD-533)** — `std.log`: mức log + định dạng **thuần**, không host.
//!
//! Dispatch đọc `VIS_LOG_LEVEL`/`VIS_LOG_FORMAT` qua [`crate::host::EnvHost`], lọc bằng
//! [`enabled`], rồi ghi một dòng qua `IoHost::eprintln`; module này chỉ chứa logic tất định
//! (không timestamp, không trạng thái toàn cục).
//!
//! # Quy ước
//!
//! - Mức: `debug < info < warn < error`; `off` tắt hết. Mặc định (không đặt env) là `info`.
//!   So khớp **không phân biệt hoa thường**, cắt khoảng trắng; giá trị lạ ⇒ `Err`.
//! - Định dạng: `text` (mặc định) hoặc `json`; giá trị lạ ⇒ `Err`.
//! - Text: `[level] msg` + mỗi field ` key=value` theo khoá **sắp tăng dần**; value chỉ để
//!   trần khi "an toàn" (không rỗng, không khoảng trắng/`"`/`\`/ký tự điều khiển), ngược lại
//!   bọc `"..."` và escape kiểu JSON.
//! - JSON: `{"level":"info","msg":"…","fields":{…}}` một dòng, `fields` luôn có mặt (có thể
//!   rỗng), khoá fields sắp tăng dần, escape JSON chuẩn (giữ Unicode thô).
//! - Không timestamp: log tất định giữa interp/VM và giữa các lần chạy; caller tự thêm nếu cần.

/// Mức log. `Off` chỉ dùng cho ngưỡng từ env, không dùng để phát log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
    Off,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
            Level::Off => "off",
        }
    }
}

/// `debug|info|warn|error|off` (không phân biệt hoa thường, cắt khoảng trắng).
pub fn parse_level(s: &str) -> Option<Level> {
    match s.trim().to_ascii_lowercase().as_str() {
        "debug" => Some(Level::Debug),
        "info" => Some(Level::Info),
        "warn" => Some(Level::Warn),
        "error" => Some(Level::Error),
        "off" => Some(Level::Off),
        _ => None,
    }
}

/// `None` (không đặt env) ⇒ ngưỡng `info`. Giá trị lạ ⇒ `Err` rõ ràng.
pub fn nguong(env: Option<&str>) -> Result<Level, String> {
    match env {
        None => Ok(Level::Info),
        Some(s) if s.trim().is_empty() => Ok(Level::Info),
        Some(s) => parse_level(s)
            .ok_or_else(|| format!("VIS_LOG_LEVEL `{s}` không hợp lệ (debug|info|warn|error|off)")),
    }
}

/// `true` ⇔ log mức `level` được phát với ngưỡng `env`.
pub fn enabled(env: Option<&str>, level: Level) -> Result<bool, String> {
    let n = nguong(env)?;
    Ok(level >= n)
}

/// `true` ⇔ `VIS_LOG_FORMAT=json`; `None`/rỗng ⇒ text. Giá trị lạ ⇒ `Err`.
pub fn dung_json(env: Option<&str>) -> Result<bool, String> {
    match env {
        None => Ok(false),
        Some(s) if s.trim().is_empty() => Ok(false),
        Some(s) => match s.trim().to_ascii_lowercase().as_str() {
            "text" => Ok(false),
            "json" => Ok(true),
            _ => Err(format!("VIS_LOG_FORMAT `{s}` không hợp lệ (text|json)")),
        },
    }
}

fn la_an_toan(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| !c.is_whitespace() && c != '"' && c != '\\' && !c.is_control())
}

fn text_gia_tri(s: &str) -> String {
    if la_an_toan(s) {
        s.to_string()
    } else {
        format!("\"{}\"", crate::json::esc(s))
    }
}

fn sap_xep(fields: &[(String, String)]) -> Vec<&(String, String)> {
    let mut v: Vec<_> = fields.iter().collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// Một dòng text **không** kèm `\n`.
pub fn text_line(level: Level, msg: &str, fields: &[(String, String)]) -> String {
    let mut out = format!("[{}] {msg}", level.as_str());
    for (k, v) in sap_xep(fields) {
        out.push(' ');
        out.push_str(&text_gia_tri(k));
        out.push('=');
        out.push_str(&text_gia_tri(v));
    }
    out
}

/// Một dòng JSON **không** kèm `\n`.
pub fn json_line(level: Level, msg: &str, fields: &[(String, String)]) -> String {
    let mut out = format!(
        "{{\"level\":\"{}\",\"msg\":\"{}\",\"fields\":{{",
        level.as_str(),
        crate::json::esc(msg)
    );
    for (i, (k, v)) in sap_xep(fields).into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&crate::json::esc(k));
        out.push_str("\":\"");
        out.push_str(&crate::json::esc(v));
        out.push('"');
    }
    out.push_str("}}");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(k: &str, v: &str) -> (String, String) {
        (k.to_string(), v.to_string())
    }

    #[test]
    fn muc_va_loc() {
        assert_eq!(parse_level(" DEBUG "), Some(Level::Debug));
        assert_eq!(parse_level("Warn"), Some(Level::Warn));
        assert_eq!(parse_level("trace"), None);
        assert!(enabled(None, Level::Info).unwrap());
        assert!(!enabled(None, Level::Debug).unwrap());
        assert!(enabled(Some("debug"), Level::Debug).unwrap());
        assert!(!enabled(Some("warn"), Level::Info).unwrap());
        assert!(enabled(Some("warn"), Level::Error).unwrap());
        assert!(!enabled(Some("off"), Level::Error).unwrap());
        assert!(enabled(Some(""), Level::Info).unwrap());
        assert!(nguong(Some("bogus")).is_err());
        assert!(!dung_json(None).unwrap());
        assert!(dung_json(Some("JSON")).unwrap());
        assert!(dung_json(Some("xml")).is_err());
    }

    #[test]
    fn text_va_json_tat_dinh() {
        let fields = vec![f("z", "1"), f("a", "x y"), f("q", "a\"b")];
        assert_eq!(
            text_line(Level::Warn, "xin chào", &fields),
            "[warn] xin chào a=\"x y\" q=\"a\\\"b\" z=1"
        );
        assert_eq!(
            json_line(Level::Info, "a\nb", &fields),
            "{\"level\":\"info\",\"msg\":\"a\\nb\",\"fields\":{\"a\":\"x y\",\"q\":\"a\\\"b\",\"z\":\"1\"}}"
        );
        assert_eq!(text_line(Level::Error, "m", &[]), "[error] m");
        assert_eq!(
            json_line(Level::Debug, "m", &[]),
            "{\"level\":\"debug\",\"msg\":\"m\",\"fields\":{}}"
        );
    }

    #[test]
    fn unicode_va_control() {
        assert_eq!(
            text_line(Level::Info, "ố", &[f("k", "")]),
            "[info] ố k=\"\""
        );
        assert_eq!(
            json_line(Level::Info, "ố", &[f("k", "a\tb")]),
            "{\"level\":\"info\",\"msg\":\"ố\",\"fields\":{\"k\":\"a\\tb\"}}"
        );
        assert!(json_line(Level::Info, "\u{1}", &[]).contains("\\u0001"));
    }
}
