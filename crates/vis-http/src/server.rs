// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-732a (ADR-018/VD-765)** — phía **server** của HTTP/1.1: đọc một yêu cầu, dựng một đáp.
//!
//! Thuần byte, **không** socket (socket do `vis-runtime` gọi qua `NetHost`) nên test được bằng
//! unit test và dùng chung cho interp ↔ VM. Phạm vi PA-A: **một yêu cầu một kết nối**, không TLS,
//! không chunked, không keep-alive; mọi trần theo ADR-018 §3.

use crate::{MAX_HEADER, MAX_HTTP};

/// Trần **thân** yêu cầu (8 MiB, cùng `MAX_HTTP` của client).
pub const MAX_BODY: usize = MAX_HTTP;
/// Trần **số header** trong một yêu cầu.
pub const MAX_HEADERS: usize = 100;

/// Lỗi trả đáp: `(status HTTP, thông điệp ngắn)` — không phải trap.
pub type Loi = (u16, String);

/// Vị trí **byte đầu** của `\r\n\r\n`; `None` = chưa đủ header.
pub fn tim_header(du: &[u8]) -> Option<usize> {
    crate::header::tim_header(du)
}

/// Phần **đầu** đã parse (chưa có thân) — runtime đọc thân theo `content_length`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DauYeuCau {
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub content_length: Option<usize>,
    pub chunked: bool,
    /// **ST-953 (H1)**: phiên bản HTTP/1.1 (đã kiểm khi parse).
    pub http11: bool,
    /// **ST-953 (H1)**: kết nối được phép tái dùng theo Connection + version.
    pub giu_ket_noi: bool,
}

/// Yêu cầu hoàn chỉnh đưa vào handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YeuCau {
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// Ghép phần đầu + thân đã đọc thành yêu cầu.
pub fn dung_yeu_cau(dau: DauYeuCau, body: Vec<u8>) -> YeuCau {
    YeuCau {
        method: dau.method,
        path: dau.path,
        query: dau.query,
        headers: dau.headers,
        body,
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Giải mã percent; `cong` ⇒ `+` thành space (query). `%` hỏng/UTF-8 hỏng ⇒ `Err`.
fn giai_ma(s: &str, cong: bool) -> Result<String, String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => {
                let h = b
                    .get(i + 1)
                    .and_then(|&x| hex_val(x))
                    .ok_or_else(|| format!("`%` không hợp lệ tại byte {i}"))?;
                let l = b
                    .get(i + 2)
                    .and_then(|&x| hex_val(x))
                    .ok_or_else(|| format!("`%` không hợp lệ tại byte {i}"))?;
                out.push((h << 4) | l);
                i += 3;
            }
            b'+' if cong => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| "chuỗi sau percent-decode không phải UTF-8".to_string())
}

fn hop_le_ten_header(s: &str) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
}

fn hop_le_method(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_uppercase() || b == b'-')
}

/// Đọc dòng yêu cầu + header (khối **không** gồm `\r\n\r\n` cuối).
pub fn doc_dau(dau: &[u8]) -> Result<DauYeuCau, Loi> {
    if dau.len() > MAX_HEADER {
        return Err((431, "header yêu cầu quá lớn (> 64 KiB)".to_string()));
    }
    let text = String::from_utf8_lossy(dau);
    let mut lines = text.split("\r\n");
    let dong_dau = lines.next().unwrap_or("");
    let mut phan = dong_dau.split(' ').filter(|x| !x.is_empty());
    let method = phan.next().unwrap_or("").to_string();
    let target = phan.next().unwrap_or("").to_string();
    let phien_ban = phan.next().unwrap_or("");
    if method.is_empty() || target.is_empty() || phan.next().is_some() {
        return Err((400, "dòng yêu cầu không hợp lệ".to_string()));
    }
    if !hop_le_method(&method) {
        return Err((400, format!("method không hợp lệ: `{method}`")));
    }
    if !matches!(phien_ban, "HTTP/1.1" | "HTTP/1.0") {
        return Err((400, format!("phiên bản HTTP không hỗ trợ: `{phien_ban}`")));
    }
    // absolute-form (`http://host/path`) vẫn nhận: bỏ scheme + authority.
    let mut duong = target.as_str();
    if let Some(sau) = duong
        .strip_prefix("http://")
        .or_else(|| duong.strip_prefix("https://"))
    {
        duong = match sau.find('/') {
            Some(i) => &sau[i..],
            None => "/",
        };
    }
    if !duong.starts_with('/') {
        return Err((400, format!("target không hợp lệ: `{target}`")));
    }
    let (raw_path, raw_query) = match duong.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (duong, None),
    };
    let path = giai_ma(raw_path, false).map_err(|e| (400, format!("path: {e}")))?;
    let mut query = Vec::new();
    if let Some(q) = raw_query {
        for cap in q.split('&') {
            if cap.is_empty() {
                continue;
            }
            let (k, v) = cap.split_once('=').unwrap_or((cap, ""));
            let k = giai_ma(k, true).map_err(|e| (400, format!("query: {e}")))?;
            let v = giai_ma(v, true).map_err(|e| (400, format!("query: {e}")))?;
            query.push((k, v));
        }
    }

    let mut headers: Vec<(String, String)> = Vec::new();
    let mut content_length: Option<usize> = None;
    let mut te: Vec<String> = Vec::new();
    let mut so_dong = 0usize;
    for dong in lines {
        if dong.is_empty() {
            continue;
        }
        let Some((k, v)) = dong.split_once(':') else {
            return Err((400, format!("header thiếu `:`: `{dong}`")));
        };
        let k = k.trim();
        let v = v.trim();
        if !hop_le_ten_header(k) {
            return Err((400, format!("tên header không hợp lệ: `{k}`")));
        }
        so_dong += 1;
        if so_dong > MAX_HEADERS {
            return Err((431, "quá 100 header".to_string()));
        }
        let kl = k.to_ascii_lowercase();
        if kl == "content-length" {
            if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
                return Err((400, format!("Content-Length không hợp lệ: `{v}`")));
            }
            let n: usize = v
                .parse()
                .map_err(|_| (400, format!("Content-Length tràn: `{v}`")))?;
            if let Some(cu) = content_length {
                if cu != n {
                    return Err((400, "Content-Length lặp khác giá trị".to_string()));
                }
            }
            content_length = Some(n);
        } else if kl == "transfer-encoding" {
            for x in v.split(',') {
                let x = x.trim().to_ascii_lowercase();
                if !x.is_empty() {
                    te.push(x);
                }
            }
        }
        if let Some((_, cu)) = headers.iter_mut().find(|(a, _)| *a == kl) {
            cu.push_str(", ");
            cu.push_str(v);
        } else {
            headers.push((kl, v.to_string()));
        }
    }
    let co_te = !te.is_empty();
    let chunked = te.iter().any(|x| x == "chunked");
    if co_te && content_length.is_some() {
        return Err((
            400,
            "Content-Length và Transfer-Encoding không được cùng có".to_string(),
        ));
    }
    if chunked {
        return Err((501, "Transfer-Encoding: chunked chưa hỗ trợ".to_string()));
    }
    if co_te {
        return Err((501, "Transfer-Encoding chưa hỗ trợ".to_string()));
    }
    if let Some(n) = content_length {
        if n > MAX_BODY {
            return Err((413, format!("thân yêu cầu quá lớn ({n} > {MAX_BODY} byte)")));
        }
    }
    let conn = headers
        .iter()
        .find(|(k, _)| k == "connection")
        .map(|(_, v)| v.as_str())
        .unwrap_or("");
    let co_close = conn
        .split(',')
        .any(|x| x.trim().eq_ignore_ascii_case("close"));
    let co_keep = conn
        .split(',')
        .any(|x| x.trim().eq_ignore_ascii_case("keep-alive"));
    let http11 = phien_ban == "HTTP/1.1";
    let giu_ket_noi = if http11 { !co_close } else { co_keep };
    Ok(DauYeuCau {
        method,
        path,
        query,
        headers,
        content_length,
        chunked,
        http11,
        giu_ket_noi,
    })
}

/// Câu lý do chuẩn (rỗng nếu mã lạ — vẫn hợp lệ).
pub fn ly_do(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        422 => "Unprocessable Entity",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        503 => "Service Unavailable",
        _ => "",
    }
}

/// Dựng đáp HTTP/1.1: tự tính `Content-Length`, bỏ `Content-Length`/`Transfer-Encoding`/
/// `Connection` do handler đặt (chống response splitting), thêm `Connection: close`.
pub fn dung_dap(status: u16, headers: &[(String, String)], body: &str) -> Vec<u8> {
    dung_dap_bytes_co_than(status, headers, body.as_bytes(), false, false)
}

/// Như [`dung_dap`] nhưng thân là byte thô — dùng cho ảnh/font nhị phân mà máy chủ ViScript
/// phục vụ trực tiếp (xem `X-Vis-Body-Encoding: base64` ở `web/server/README.md`).
pub fn dung_dap_bytes(status: u16, headers: &[(String, String)], body: &[u8]) -> Vec<u8> {
    dung_dap_bytes_co_than(status, headers, body, false, false)
}

/// **ST-953 (H1)** — dựng đáp có kiểm `HEAD` / trạng thái không thân (1xx/204/304) và
/// `Connection: keep-alive` khi `giu_ket_noi` (vẫn đóng nếu trạng thái không thân).
pub fn dung_dap_co_than(
    status: u16,
    headers: &[(String, String)],
    body: &str,
    la_head: bool,
    giu_ket_noi: bool,
) -> Vec<u8> {
    dung_dap_bytes_co_than(status, headers, body.as_bytes(), la_head, giu_ket_noi)
}

/// Như [`dung_dap_co_than`] nhưng thân là byte thô.
pub fn dung_dap_bytes_co_than(
    status: u16,
    headers: &[(String, String)],
    body: &[u8],
    la_head: bool,
    giu_ket_noi: bool,
) -> Vec<u8> {
    let status = if (100..=599).contains(&status) {
        status
    } else {
        500
    };
    let khong_than = (100..=199).contains(&status) || status == 204 || status == 304;
    let cl = if la_head {
        body.len()
    } else if khong_than {
        0
    } else {
        body.len()
    };
    let conn = if giu_ket_noi && !khong_than {
        "keep-alive"
    } else {
        "close"
    };
    let mut out = format!("HTTP/1.1 {status} {}\r\n", ly_do(status)).into_bytes();
    let mut co_ct = false;
    let mut da: Vec<String> = Vec::new();
    for (k, v) in headers {
        let kl = k.to_ascii_lowercase();
        if matches!(
            kl.as_str(),
            "content-length" | "transfer-encoding" | "connection"
        ) {
            continue;
        }
        if !hop_le_ten_header(k) || v.contains('\r') || v.contains('\n') {
            continue;
        }
        if da.contains(&kl) {
            continue;
        }
        da.push(kl.clone());
        if kl == "content-type" {
            co_ct = true;
        }
        out.extend_from_slice(format!("{k}: {v}\r\n").as_bytes());
    }
    if !co_ct {
        out.extend_from_slice(b"Content-Type: text/plain; charset=utf-8\r\n");
    }
    out.extend_from_slice(format!("Content-Length: {cl}\r\nConnection: {conn}\r\n\r\n").as_bytes());
    if !la_head && !khong_than {
        out.extend_from_slice(body);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dau(s: &str) -> Result<DauYeuCau, Loi> {
        doc_dau(s.as_bytes())
    }

    #[test]
    fn doc_yeu_cau_co_ban_va_query_giai_ma() {
        let d =
            dau("GET /a%20b?x=1&y=hai+ba&z=%E2%9C%93 HTTP/1.1\r\nHost: x\r\nX-A: 1\r\nx-a: 2\r\n")
                .unwrap();
        assert_eq!(d.method, "GET");
        assert_eq!(d.path, "/a b");
        assert_eq!(
            d.query,
            vec![
                ("x".to_string(), "1".to_string()),
                ("y".to_string(), "hai ba".to_string()),
                ("z".to_string(), "✓".to_string())
            ]
        );
        assert_eq!(
            d.headers,
            vec![
                ("host".to_string(), "x".to_string()),
                ("x-a".to_string(), "1, 2".to_string())
            ]
        );
        assert_eq!(d.content_length, None);
        assert!(!d.chunked);
    }

    #[test]
    fn absolute_form_va_khong_query() {
        let d = dau("GET http://host:8080/p HTTP/1.0\r\n").unwrap();
        assert_eq!(d.path, "/p");
        assert!(d.query.is_empty());
        assert_eq!(d.method, "GET");
    }

    #[test]
    fn tu_choi_dong_yeu_cau_hong() {
        assert_eq!(dau("GET / HTTP/1.1\r\nX: y\r\nz\r\n").unwrap_err().0, 400);
        assert_eq!(dau("GET / HTTP/2\r\n").unwrap_err().0, 400);
        assert_eq!(dau("get / HTTP/1.1\r\n").unwrap_err().0, 400);
        assert_eq!(dau("GET no-slash HTTP/1.1\r\n").unwrap_err().0, 400);
        assert_eq!(dau("GET /%XY HTTP/1.1\r\n").unwrap_err().0, 400);
    }

    #[test]
    fn trung_gioi_han_va_chunked() {
        let mut s = String::from("POST / HTTP/1.1\r\n");
        for i in 0..101 {
            s.push_str(&format!("X-{i}: v\r\n"));
        }
        assert_eq!(dau(&s).unwrap_err().0, 431);
        assert_eq!(
            dau("POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n")
                .unwrap_err()
                .0,
            501
        );
        assert_eq!(
            dau("POST / HTTP/1.1\r\nContent-Length: 3\r\nTransfer-Encoding: chunked\r\n")
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(
            dau("POST / HTTP/1.1\r\nContent-Length: -1\r\n")
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(
            dau(&format!(
                "POST / HTTP/1.1\r\nContent-Length: {}\r\n",
                MAX_BODY + 1
            ))
            .unwrap_err()
            .0,
            413
        );
        let mut lon = String::from("GET / HTTP/1.1\r\nX: ");
        lon.push_str(&"a".repeat(MAX_HEADER));
        assert_eq!(dau(&lon).unwrap_err().0, 431);
    }

    #[test]
    fn dap_tu_tinh_content_length_va_bo_header_nguy_hiem() {
        let d = dung_dap(
            201,
            &[
                ("Content-Length".into(), "999".into()),
                ("Transfer-Encoding".into(), "chunked".into()),
                ("X-A".into(), "1".into()),
                ("X-B".into(), "a\r\nInjected: 1".into()),
            ],
            "xin chào",
        );
        let s = String::from_utf8_lossy(&d);
        assert!(s.starts_with("HTTP/1.1 201 Created\r\n"), "{s}");
        assert!(s.contains("Content-Length: 9\r\n"), "{s}");
        assert!(s.contains("Connection: close\r\n"), "{s}");
        assert!(!s.contains("999"), "{s}");
        assert!(!s.contains("Injected"), "{s}");
        assert!(!s.to_ascii_lowercase().contains("transfer-encoding"), "{s}");
        assert!(s.ends_with("\r\n\r\nxin chào"), "{s}");
    }

    #[test]
    fn status_ngoai_mien_thanh_500_va_mac_dinh_content_type() {
        let d = dung_dap(7, &[], "lỗi");
        let s = String::from_utf8_lossy(&d);
        assert!(
            s.starts_with("HTTP/1.1 500 Internal Server Error\r\n"),
            "{s}"
        );
        assert!(
            s.contains("Content-Type: text/plain; charset=utf-8\r\n"),
            "{s}"
        );
    }

    #[test]
    fn dap_nhi_phan_giu_nguyen_byte_va_content_length() {
        let body = [0x89u8, 0x50, 0x4e, 0x47, 0x00, 0xff];
        let d = dung_dap_bytes(200, &[("Content-Type".into(), "image/png".into())], &body);
        let sep = d.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        let (head, tail) = d.split_at(sep);
        let head = String::from_utf8_lossy(head);
        assert!(head.contains("Content-Type: image/png\r\n"), "{head}");
        assert!(head.contains("Content-Length: 6\r\n"), "{head}");
        assert_eq!(tail, body);
    }

    #[test]
    fn st953_h1_connection_va_dem_dong_header() {
        let d = dau("GET / HTTP/1.1\r\n").unwrap();
        assert!(d.http11 && d.giu_ket_noi);
        let d = dau("GET / HTTP/1.1\r\nConnection: close\r\n").unwrap();
        assert!(!d.giu_ket_noi);
        let d = dau("GET / HTTP/1.0\r\n").unwrap();
        assert!(!d.giu_ket_noi);
        let d = dau("GET / HTTP/1.0\r\nConnection: Keep-Alive\r\n").unwrap();
        assert!(d.giu_ket_noi);
        let mut trung = String::from("GET / HTTP/1.1\r\n");
        for _ in 0..100 {
            trung.push_str("X-A: 1\r\n");
        }
        assert!(dau(&trung).is_ok());
        trung.push_str("X-A: 1\r\n");
        assert_eq!(dau(&trung).unwrap_err().0, 431);
        assert_eq!(
            dau("POST / HTTP/1.1\r\nContent-Length:\r\n").unwrap_err().0,
            400
        );
    }

    #[test]
    fn st953_h1_khung_head_204_304_va_giu_ket_noi() {
        let head = dung_dap_co_than(200, &[], "xin chào", true, false);
        let s = String::from_utf8_lossy(&head);
        assert!(s.contains("Content-Length: 9\r\n"), "{s}");
        assert!(s.ends_with("\r\n\r\n"), "HEAD không có thân: {s:?}");
        let d204 = dung_dap_co_than(204, &[], "thân", false, false);
        let s = String::from_utf8_lossy(&d204);
        assert!(s.contains("Content-Length: 0\r\n"), "{s}");
        assert!(s.ends_with("\r\n\r\n"), "{s:?}");
        let d304 = dung_dap_bytes_co_than(304, &[], b"abc", false, true);
        let s = String::from_utf8_lossy(&d304);
        assert!(s.contains("Content-Length: 0\r\n"), "{s}");
        assert!(s.contains("Connection: close\r\n"), "{s}");
        let d200 = dung_dap_co_than(200, &[], "ok", false, false);
        assert_eq!(d200, dung_dap(200, &[], "ok"));
    }
}
