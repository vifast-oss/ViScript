// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-732a (ADR-018/VD-765)** — `std.http.serve` + `std.http.serve_once`.
//!
//! Vòng lặp PA-A: một kết nối một yêu cầu (HTTP/1.1, không TLS/keep-alive/chunked). Parse + dựng
//! đáp nằm ở `vis_http::server` (thuần byte, test riêng); ở đây chỉ là I/O qua `NetHost` và gọi
//! handler qua `Host::call`. Thiếu host ⇒ trap `VS0604`; lỗi bind ⇒ `Err(Error)` dữ liệu; lỗi
//! từng kết nối ⇒ đáp 4xx/5xx rồi **tiếp tục** vòng lặp (một request hỏng không giết server).

use super::*;
use vis_http::server::{doc_dau, dung_dap, dung_dap_bytes, dung_yeu_cau, tim_header, YeuCau};

/// Thân đáp: chuỗi UTF-8 thông thường, hoặc byte thô (ảnh/font) đã giải mã từ header
/// `X-Vis-Body-Encoding: base64` do handler đặt.
enum ThanDap {
    Chuoi(String),
    NhiPhan(Vec<u8>),
}

/// Đọc header tối đa 64 KiB; mỗi lần `read` chờ tối đa 5 s (chống Slowloris).
const HAN_DOC_MS: u64 = 5_000;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    // **ST-745a (VD-779)**: `http.json(status, value)` — đáp JSON **compact** (không khoảng
    // trắng, khoá sắp theo encoder) + `Content-Type: application/json`; giá trị không mã hoá
    // được (NaN/vô cực, map khoá không phải chuỗi) ⇒ trap như `json.encode`.
    if id == StdId::HttpJson {
        let status = so(name, &args[0], 0, span)?;
        let body = match vis_core::json::json_strict(&args[1], false) {
            Ok(s) => s,
            Err(msg) => return Err(loi(format!("`{name}`: {msg}"), span)),
        };
        return Ok(Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(status)),
            (
                Value::Str("headers".to_string()),
                Value::map(vec![(
                    Value::Str("Content-Type".to_string()),
                    Value::Str("application/json".to_string()),
                )]),
            ),
            (Value::Str("body".to_string()), Value::Str(body)),
        ]));
    }
    if id == StdId::HttpResp {
        let status = so(name, &args[0], 0, span)?;
        let headers = ban_do(name, &args[1], 1, span)?;
        let body = chuoi(name, &args[2], 2, span)?;
        let mut hs = Vec::with_capacity(headers.len());
        for (k, v) in headers.iter() {
            let (Value::Str(k), Value::Str(v)) = (k, v) else {
                return Err(loi(
                    format!("`{name}`: header phải là `map[str, str]`"),
                    span,
                ));
            };
            hs.push((Value::Str(k.clone()), Value::Str(v.clone())));
        }
        return Ok(Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(status)),
            (Value::Str("headers".to_string()), Value::map(hs)),
            (Value::Str("body".to_string()), Value::Str(body.to_string())),
        ]));
    }
    let dia_chi = chuoi(name, &args[0], 0, span)?;
    if !matches!(args[1], Value::Fn(_) | Value::Vm(_) | Value::Builtin(_)) {
        return Err(loi(
            format!("`{name}`: đối số 2 phải là hàm `fn(HttpReq) -> HttpResp`"),
            span,
        ));
    }
    if host.net().is_none() {
        return Err(khong_host(name, span));
    }
    let mot = matches!(id, StdId::HttpServeOnce);
    match phuc_vu(host, dia_chi, &args[1], mot, span) {
        Ok(()) => Ok(Value::ok(Value::Unit)),
        // Cùng quy ước `std.fs`/`std.net`: lỗi `[quyền] …` ⇒ trap `VS0604`; lỗi khác ⇒ `Err`.
        Err(e) => hop_nhat_fs(Err(e), span),
    }
}

fn phuc_vu(
    host: &mut dyn Host,
    dia_chi: &str,
    handler: &Value,
    mot: bool,
    span: Span,
) -> Result<(), String> {
    let listener = host
        .net()
        .ok_or_else(|| "không có host mạng".to_string())?
        .listen(dia_chi)?;
    let kq = vong(host, &listener, handler, mot, span);
    if let Some(net) = host.net() {
        let _ = net.close(&listener);
    }
    kq
}

fn vong(
    host: &mut dyn Host,
    listener: &str,
    handler: &Value,
    mot: bool,
    span: Span,
) -> Result<(), String> {
    loop {
        let conn = host
            .net()
            .ok_or_else(|| "không có host mạng".to_string())?
            .accept(listener, 0)?;
        xu_ly(host, &conn, handler, span);
        if let Some(net) = host.net() {
            let _ = net.close(&conn);
        }
        if mot {
            return Ok(());
        }
    }
}

/// Ghi một đáp ngắn (lỗi giao thức) rồi kết thúc kết nối.
fn dap_loi(host: &mut dyn Host, conn: &str, status: u16, msg: &str) {
    let bytes = dung_dap(status, &[], msg);
    if let Some(net) = host.net() {
        let _ = net.write(conn, &bytes);
    }
}

fn xu_ly(host: &mut dyn Host, conn: &str, handler: &Value, span: Span) {
    // 1) Đọc tới `\r\n\r\n`, trần 64 KiB + hạn 5 s mỗi lần đọc.
    let mut buf = Vec::new();
    let i = loop {
        if buf.len() > vis_http::MAX_HEADER {
            dap_loi(host, conn, 431, "header yêu cầu quá lớn (> 64 KiB)");
            return;
        }
        let doc = match host.net() {
            Some(net) => net.read(conn, 8 * 1024, HAN_DOC_MS),
            None => return,
        };
        match doc {
            Ok(v) if v.is_empty() => return, // EOF trước khi đủ header
            Ok(v) => {
                buf.extend_from_slice(&v);
                if let Some(i) = tim_header(&buf) {
                    break i;
                }
            }
            Err(_) => {
                if !buf.is_empty() {
                    dap_loi(host, conn, 408, "hết thời gian đọc header");
                }
                return;
            }
        }
    };
    let dau = match doc_dau(&buf[..i]) {
        Ok(d) => d,
        Err((status, msg)) => {
            dap_loi(host, conn, status, &msg);
            return;
        }
    };
    // 2) Đọc đúng `Content-Length` (đã kiểm trần ở `doc_dau`).
    let can = dau.content_length.unwrap_or(0);
    let mut body = buf[i + 4..].to_vec();
    if body.len() > can {
        body.truncate(can);
    }
    while body.len() < can {
        let con = (can - body.len()).min(64 * 1024);
        let doc = match host.net() {
            Some(net) => net.read(conn, con, HAN_DOC_MS),
            None => return,
        };
        match doc {
            Ok(v) if v.is_empty() => {
                dap_loi(host, conn, 400, "thân yêu cầu ngắn hơn Content-Length");
                return;
            }
            Ok(v) => body.extend_from_slice(&v),
            Err(_) => {
                dap_loi(host, conn, 408, "hết thời gian đọc thân yêu cầu");
                return;
            }
        }
    }
    // 3) Gọi handler; trap ⇒ 500 + log stderr, **không** giết server.
    let req = dung_yeu_cau(dau, body);
    let kq = host.call(handler, vec![theo_map(&req)], span);
    let (status, headers, body) = match kq {
        Ok(v) => doc_dap(&v),
        Err(_) => {
            if let Some(io) = host.io() {
                let _ = io.eprintln("[http.serve] handler trap ⇒ đáp 500");
            }
            (
                500,
                vec![(
                    "Content-Type".to_string(),
                    "text/plain; charset=utf-8".to_string(),
                )],
                ThanDap::Chuoi("internal server error".to_string()),
            )
        }
    };
    let bytes = match &body {
        ThanDap::Chuoi(s) => dung_dap(status, &headers, s),
        ThanDap::NhiPhan(b) => dung_dap_bytes(status, &headers, b),
    };
    if let Some(net) = host.net() {
        let _ = net.write(conn, &bytes);
    }
}

/// Yêu cầu → map `{method, path, query, headers, body}` (body UTF-8 lossy).
fn theo_map(req: &YeuCau) -> Value {
    let query = req
        .query
        .iter()
        .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
        .collect();
    let headers = req
        .headers
        .iter()
        .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
        .collect();
    Value::map(vec![
        (
            Value::Str("method".to_string()),
            Value::Str(req.method.clone()),
        ),
        (Value::Str("path".to_string()), Value::Str(req.path.clone())),
        (Value::Str("query".to_string()), Value::map(query)),
        (Value::Str("headers".to_string()), Value::map(headers)),
        (
            Value::Str("body".to_string()),
            Value::Str(String::from_utf8_lossy(&req.body).into_owned()),
        ),
    ])
}

/// Handler trả `HttpResp` → `(status, headers, body)`; sai hình dạng ⇒ 500.
///
/// `X-Vis-Body-Encoding: base64`: thân là base64 chuẩn, được giải mã thành byte thô và
/// header bị bỏ trước khi gửi — dùng cho ảnh/font khi máy chủ ViScript phục vụ trực tiếp.
fn doc_dap(v: &Value) -> (u16, Vec<(String, String)>, ThanDap) {
    let Value::Map(m) = v else {
        return (
            500,
            vec![],
            ThanDap::Chuoi("handler không trả HttpResp (map)".to_string()),
        );
    };
    let mut status = 200i64;
    let mut headers = Vec::new();
    let mut body = String::new();
    let mut b64 = false;
    for (k, val) in m.iter() {
        let Value::Str(k) = k else { continue };
        match k.as_str() {
            "status" => {
                if let Value::Int(n) = val {
                    status = *n;
                }
            }
            "headers" => {
                if let Value::Map(h) = val {
                    for (hk, hv) in h.iter() {
                        if let (Value::Str(hk), Value::Str(hv)) = (hk, hv) {
                            if hk.eq_ignore_ascii_case("x-vis-body-encoding") {
                                b64 = hv.eq_ignore_ascii_case("base64");
                                continue;
                            }
                            headers.push((hk.clone(), hv.clone()));
                        }
                    }
                }
            }
            "body" => {
                if let Value::Str(s) = val {
                    body = s.clone();
                }
            }
            _ => {}
        }
    }
    let status = if (100..=599).contains(&status) {
        status as u16
    } else {
        500
    };
    if b64 {
        match super::dispatch::base64::giai_ma_chuan(&body) {
            Ok(b) => (status, headers, ThanDap::NhiPhan(b)),
            Err(e) => (
                500,
                vec![(
                    "Content-Type".to_string(),
                    "text/plain; charset=utf-8".to_string(),
                )],
                ThanDap::Chuoi(format!("lỗi giải mã thân base64: {e}")),
            ),
        }
    } else {
        (status, headers, ThanDap::Chuoi(body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dap(status: i64, headers: Vec<(&str, &str)>, body: &str) -> Value {
        Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(status)),
            (
                Value::Str("headers".to_string()),
                Value::map(
                    headers
                        .into_iter()
                        .map(|(k, v)| (Value::Str(k.to_string()), Value::Str(v.to_string())))
                        .collect(),
                ),
            ),
            (Value::Str("body".to_string()), Value::Str(body.to_string())),
        ])
    }

    #[test]
    fn dap_base64_giai_ma_thanh_byte_va_bo_header() {
        let v = dap(
            200,
            vec![
                ("Content-Type", "image/png"),
                ("X-Vis-Body-Encoding", "base64"),
            ],
            "iVBORw==",
        );
        let (status, headers, body) = doc_dap(&v);
        assert_eq!(status, 200);
        assert!(
            !headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("x-vis-body-encoding")),
            "{headers:?}"
        );
        match body {
            ThanDap::NhiPhan(b) => assert_eq!(b, b"\x89PNG"),
            ThanDap::Chuoi(_) => panic!("phải là byte thô"),
        }
    }

    #[test]
    fn dap_base64_hong_thanh_500() {
        let v = dap(
            200,
            vec![("X-Vis-Body-Encoding", "base64")],
            "không-phải-base64!",
        );
        let (status, _, body) = doc_dap(&v);
        assert_eq!(status, 500);
        assert!(matches!(body, ThanDap::Chuoi(_)));
    }
}
