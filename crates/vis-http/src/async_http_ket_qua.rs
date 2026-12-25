// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844/ST-843 (VD-875)** — helper kết quả HTTP async tách khỏi `async_http.rs` để giữ
//! R1-mềm ≤ 1.000 dòng (state machine chính ở module cha).
//!
//! Một nguồn cho map `{status, headers, body}` (`phan_hoi_map`), header/cookie/log request và
//! các helper `Result`/timeout — không đổi byte trên dây hay ngữ nghĩa sync.

use vis_core::value::Value;

use super::{AsyncHttpEnv, PhuongThuc};
use crate::{DauHttp, GiaoThuc, UrlHttp};

pub(super) fn ket_qua_head_meta(status: u16, headers: &[(String, String)]) -> Value {
    let headers = Value::map(
        headers
            .iter()
            .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
            .collect(),
    );
    Value::ok(Value::map(vec![
        (Value::Str("status".to_string()), Value::Int(status as i64)),
        (Value::Str("headers".to_string()), headers),
    ]))
}

/// Map `{status, headers, body}` — một nguồn cho async và sync (`http_request`).
pub(crate) fn phan_hoi_map(status: u16, headers: &[(String, String)], body: &[u8]) -> Value {
    let headers = Value::map(
        headers
            .iter()
            .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
            .collect(),
    );
    Value::ok(Value::map(vec![
        (Value::Str("status".to_string()), Value::Int(status as i64)),
        (Value::Str("headers".to_string()), headers),
        (
            Value::Str("body".to_string()),
            Value::Str(String::from_utf8_lossy(body).into_owned()),
        ),
    ]))
}

/// **ST-1482 (0.17-1/VD-1058)** — map `{status, headers, body: bytes}` cho `http.request_bytes*`
/// (mọi mã HTTP, body giữ nguyên byte).
pub(crate) fn phan_hoi_bytes_map(status: u16, headers: &[(String, String)], body: &[u8]) -> Value {
    let headers = Value::map(
        headers
            .iter()
            .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
            .collect(),
    );
    Value::ok(Value::map(vec![
        (Value::Str("status".to_string()), Value::Int(status as i64)),
        (Value::Str("headers".to_string()), headers),
        (Value::Str("body".to_string()), Value::Bytes(body.to_vec())),
    ]))
}

pub(super) fn ket_qua_head(d: &DauHttp) -> Value {
    let headers = Value::map(
        d.headers
            .iter()
            .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
            .collect(),
    );
    Value::ok(Value::map(vec![
        (
            Value::Str("status".to_string()),
            Value::Int(d.status as i64),
        ),
        (Value::Str("headers".to_string()), headers),
    ]))
}

pub(super) fn ok_body(bytes: &[u8]) -> Value {
    Value::ok(Value::Str(String::from_utf8_lossy(bytes).into_owned()))
}

/// **ST-1453** — thân nhị phân giữ nguyên byte cho `http.get_bytes*` trên frame async.
pub(super) fn ok_bytes(bytes: &[u8]) -> Value {
    Value::ok(Value::Bytes(bytes.to_vec()))
}

pub(super) fn loi_http(msg: impl Into<String>) -> Value {
    Value::err(Value::ban_ghi_error(msg, None))
}

pub(super) fn nhan_ok(v: &Value) -> Option<&str> {
    if let Some((ea, va, ag)) = v.as_enum() {
        if ea == "Result" && va == "Ok" {
            if let Some(Value::Str(s)) = ag.first() {
                return Some(s.as_str());
            }
        }
    }
    None
}

/// Bóc `message` của `Err(Error)` để nhận diện timeout do lớp reactor trả.
pub(super) fn la_het_gio(v: &Value) -> bool {
    if let Some((ea, va, ag)) = v.as_enum() {
        if ea == "Result" && va == "Err" {
            if let Some(Value::Record(rec)) = ag.first() {
                if rec.name == "Error" {
                    for (k, val) in &rec.fields {
                        if k == "message" {
                            if let Value::Str(s) = val {
                                return s.contains("quá thời gian");
                            }
                        }
                    }
                }
            }
        }
    }
    false
}

pub(super) fn thong_tin(
    host: &mut dyn AsyncHttpEnv,
    u: &UrlHttp,
) -> (Option<String>, Option<String>) {
    let auth = u.authorization();
    let path = u.target.split('?').next().unwrap_or("/");
    let secure = u.giao_thuc == GiaoThuc::Https;
    let cookie = host
        .net()
        .and_then(|n| n.cookie_jar().and_then(|j| j.header(&u.host, path, secure)));
    (auth, cookie)
}

/// **VS3-W2** — lưu `Set-Cookie` của response vào jar async (giống `xu_ly_h2` sync).
pub(super) fn luu_set_cookie(
    host: &mut dyn AsyncHttpEnv,
    u: &UrlHttp,
    headers: &[(String, String)],
) {
    let set_cookie: Vec<String> = headers
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie"))
        .map(|(_, v)| v.clone())
        .collect();
    if set_cookie.is_empty() {
        return;
    }
    let path = u.target.split('?').next().unwrap_or("/");
    if let Some(n) = host.net() {
        if let Some(j) = n.cookie_jar() {
            j.nhan_set_cookie(&u.host, path, &set_cookie);
        }
    }
}

pub(super) fn ghi_log(host: &mut dyn AsyncHttpEnv, method: &str, u: &UrlHttp) {
    if let Some(n) = host.net() {
        n.ghi_nhat_ky(&format!(
            "NET {} {} {}{}",
            u.giao_thuc.ten(),
            method,
            u.authority(),
            u.target
        ));
    }
}

pub(super) fn yeu_cau(
    phuong_thuc: PhuongThuc,
    target: &str,
    authority: &str,
    auth: Option<String>,
    cookie: Option<String>,
    keep_alive: bool,
) -> String {
    let conn = if keep_alive { "keep-alive" } else { "close" };
    let mut req = format!(
        "{} {target} HTTP/1.1\r\nHost: {authority}\r\nConnection: {conn}\r\n",
        phuong_thuc.ten()
    );
    if phuong_thuc == PhuongThuc::Get {
        req.push_str("Accept-Encoding: gzip\r\n");
    }
    if let Some(a) = auth {
        req.push_str("Authorization: ");
        req.push_str(&a);
        req.push_str("\r\n");
    }
    if let Some(c) = cookie {
        req.push_str("Cookie: ");
        req.push_str(&c);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    req
}
