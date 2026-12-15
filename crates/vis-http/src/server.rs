// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-732a (ADR-018/VD-765)** — phía **server** của HTTP/1.1: đọc một yêu cầu, dựng một đáp.
//!
//! Thuần byte, **không** socket (socket do `vis-runtime` gọi qua `NetHost`); dùng chung cho
//! interp ↔ VM. Keep-alive nhiều yêu cầu + chunked đứng một mình (ST-972); không TLS.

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

/// Đọc dòng yêu cầu + header (khối **không** gồm `\r\n\r\n` cuối).
pub fn doc_dau(dau: &[u8]) -> Result<DauYeuCau, Loi> {
    if dau.len() > MAX_HEADER {
        return Err((431, "header yêu cầu quá lớn (> 64 KiB)".to_string()));
    }
    let text = String::from_utf8_lossy(dau);
    let mut lines = text.split("\r\n");
    let dong_dau = lines.next().unwrap_or("");
    // **ST-1024** (RFC 9112 §2.2): bare CR/LF trong dòng yêu cầu/header ⇒ 400.
    if dong_dau.bytes().any(|b| b == b'\r' || b == b'\n') {
        return Err((400, "dòng yêu cầu chứa CR/LF trần".to_string()));
    }
    let mut phan = dong_dau.split(' ').filter(|x| !x.is_empty());
    let method = phan.next().unwrap_or("").to_string();
    let target = phan.next().unwrap_or("").to_string();
    let phien_ban = phan.next().unwrap_or("");
    if method.is_empty() || target.is_empty() || phan.next().is_some() {
        return Err((400, "dòng yêu cầu không hợp lệ".to_string()));
    }
    if !crate::request::la_method_hop_le(&method) {
        return Err((400, format!("method không hợp lệ: `{method}`")));
    }
    if !matches!(phien_ban, "HTTP/1.1" | "HTTP/1.0") {
        return Err((400, format!("phiên bản HTTP không hỗ trợ: `{phien_ban}`")));
    }
    // absolute-form (`http://host/path`) vẫn nhận: bỏ scheme + authority (**ST-1118** helper
    // không phân biệt hoa/thường, giữ query khi thiếu `/`).
    let chuan_hoa;
    let mut duong = target.as_str();
    if let Some(sau) = crate::url::target_absolute(&target) {
        chuan_hoa = sau;
        duong = chuan_hoa.as_str();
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
    let mut co_te = false;
    let mut so_dong = 0usize;
    // **ST-1022** (RFC 9112 §3.2): hơn một dòng Host ⇒ 400.
    let mut so_host = 0usize;
    let mut host_rong = false;
    for dong in lines {
        if dong.is_empty() {
            continue;
        }
        if dong.bytes().any(|b| b == b'\r' || b == b'\n') {
            return Err((400, "dòng header chứa CR/LF trần".to_string()));
        }
        // **ST-996** (RFC 9112 §5.2): obs-fold — dòng header bắt đầu bằng SP/HTAB — bị từ
        // chối 400 thay vì gộp vào giá trị trước hoặc đọc thành header mới.
        if dong.starts_with(' ') || dong.starts_with('\t') {
            return Err((
                400,
                "obs-fold không được hỗ trợ: dòng header bắt đầu bằng khoảng trắng".to_string(),
            ));
        }
        let Some((k, v)) = dong.split_once(':') else {
            return Err((400, format!("header thiếu `:`: `{dong}`")));
        };
        // **ST-996** (RFC 9112 §5): không khoảng trắng (BWS) giữa tên header và dấu `:`.
        if k.ends_with(' ') || k.ends_with('\t') {
            return Err((
                400,
                format!("khoảng trắng giữa tên header và dấu `:`: `{k}`"),
            ));
        }
        if crate::request::co_ctl_header(v) {
            return Err((400, format!("header `{k}` chứa ký tự điều khiển")));
        }
        let v = v.trim();
        if !hop_le_ten_header(k) {
            return Err((400, format!("tên header không hợp lệ: `{k}`")));
        }
        so_dong += 1;
        if so_dong > MAX_HEADERS {
            return Err((431, "quá 100 header".to_string()));
        }
        let kl = k.to_ascii_lowercase();
        if kl == "host" {
            so_host += 1;
            if so_host > 1 {
                return Err((400, "nhiều dòng Host".to_string()));
            }
            if v.is_empty() {
                host_rong = true;
            }
        }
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
            co_te = true;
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
    // **ST-972** (VD-927): chỉ nhận `Transfer-Encoding: chunked` đứng một mình; mọi TE
    // khác (rỗng/gộp/lạ/lặp/tham số) ⇒ 501 và đóng (fail-closed).
    let chunked = te.len() == 1 && te[0] == "chunked";
    if co_te && content_length.is_some() {
        return Err((
            400,
            "Content-Length và Transfer-Encoding không được cùng có".to_string(),
        ));
    }
    if co_te && !chunked {
        return Err((501, "Transfer-Encoding chưa hỗ trợ".to_string()));
    }
    if let Some(n) = content_length {
        if n > MAX_BODY {
            return Err((413, format!("thân yêu cầu quá lớn ({n} > {MAX_BODY} byte)")));
        }
    }
    // **ST-1096** (RFC 9112 §3.2): HTTP/1.1 bắt buộc đúng một Host không rỗng; đặt sau các
    // kiểm TE/CL để giữ ưu tiên 501/413 hiện hành. HTTP/1.0 không bắt buộc Host.
    if phien_ban == "HTTP/1.1" && (so_host == 0 || host_rong) {
        return Err((400, "thiếu header Host cho HTTP/1.1".to_string()));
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
    // **ST-1008** (RFC 9112 §9.3, đối xứng client ST-1006): `close` thắng tuyệt đối;
    // HTTP/1.1 mặc định giữ, HTTP/1.0 chỉ giữ khi có `keep-alive` (và không `close`).
    // HTTP/1.0 mang chunked: giải mã xong rồi đóng (khớp luật client `header.rs`).
    let giu_ket_noi =
        !co_close && (http11 || (phien_ban == "HTTP/1.0" && co_keep)) && !(chunked && !http11);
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

/// **ST-953 (H2)** — bộ giải `Transfer-Encoding: chunked` tăng dần thuần byte.
///
/// Mỗi lần [`DocChunked::doc`] tiêu thụ một lát byte; trả [`KetQuaChunked::CanThem`] khi
/// chưa xong, hoặc [`KetQuaChunked::Xong`] kèm `du_lai` sau chunk 0 (cho pipelining).
#[derive(Debug)]
pub struct DocChunked {
    than: Vec<u8>,
    trang: TrangChunk,
}

#[derive(Debug)]
enum TrangChunk {
    KichThuoc(Vec<u8>),
    DuLieu { con: usize },
    XuongDongSauDuLieu { da_thay_cr: bool },
    Trailer { dong: Vec<u8>, tong: usize },
}

/// Kết quả một lát giải chunked.
#[derive(Debug, PartialEq, Eq)]
pub enum KetQuaChunked {
    CanThem,
    Xong(Vec<u8>),
}

impl DocChunked {
    pub fn moi() -> Self {
        Self {
            than: Vec::new(),
            trang: TrangChunk::KichThuoc(Vec::new()),
        }
    }

    /// Thân đã giải mã tới thời điểm hiện tại (chỉ đầy đủ khi [`KetQuaChunked::Xong`]).
    pub fn than(&self) -> &[u8] {
        &self.than
    }

    /// Ghi chú hợp đồng: sau khi nhận `Xong`, caller không gọi `doc` tiếp trên cùng đối tượng.
    pub fn doc(&mut self, du: &[u8]) -> Result<KetQuaChunked, Loi> {
        let mut i = 0usize;
        while i < du.len() {
            match &mut self.trang {
                TrangChunk::KichThuoc(buf) => {
                    let b = du[i];
                    i += 1;
                    if buf.last() == Some(&b'\r') {
                        if b != b'\n' {
                            return Err((400, "chunked: CRLF dòng kích thước không hợp lệ".into()));
                        }
                        buf.pop();
                        let dong = std::mem::take(buf);
                        let co = dong.split(|&c| c == b';').next().unwrap_or(&[]);
                        if co.is_empty() || !co.iter().all(|c| c.is_ascii_hexdigit()) {
                            return Err((400, "chunked: kích thước chunk không hợp lệ".into()));
                        }
                        let mut n: u64 = 0;
                        for c in co {
                            let v = (*c as char).to_digit(16).unwrap() as u64;
                            n = n
                                .checked_mul(16)
                                .and_then(|x| x.checked_add(v))
                                .ok_or_else(|| (400, "chunked: kích thước chunk tràn".into()))?;
                        }
                        if n == 0 {
                            self.trang = TrangChunk::Trailer {
                                dong: Vec::new(),
                                tong: 0,
                            };
                        } else {
                            let con = usize::try_from(n)
                                .ok()
                                .filter(|&k| k <= MAX_BODY - self.than.len())
                                .ok_or_else(|| {
                                    (413, format!("thân chunked quá lớn (> {MAX_BODY} byte)"))
                                })?;
                            self.trang = TrangChunk::DuLieu { con };
                        }
                    } else if b == b'\n' {
                        return Err((400, "chunked: LF trần trong dòng kích thước".into()));
                    } else {
                        buf.push(b);
                        if buf.len() > 8192 {
                            return Err((400, "chunked: dòng kích thước quá dài".into()));
                        }
                    }
                }
                TrangChunk::DuLieu { con } => {
                    let lay = (*con).min(du.len() - i);
                    self.than.extend_from_slice(&du[i..i + lay]);
                    i += lay;
                    *con -= lay;
                    if *con == 0 {
                        self.trang = TrangChunk::XuongDongSauDuLieu { da_thay_cr: false };
                    }
                }
                TrangChunk::XuongDongSauDuLieu { da_thay_cr } => {
                    let b = du[i];
                    i += 1;
                    if !*da_thay_cr {
                        if b != b'\r' {
                            return Err((400, "chunked: thiếu CR sau dữ liệu chunk".into()));
                        }
                        *da_thay_cr = true;
                    } else {
                        if b != b'\n' {
                            return Err((400, "chunked: thiếu LF sau dữ liệu chunk".into()));
                        }
                        self.trang = TrangChunk::KichThuoc(Vec::new());
                    }
                }
                TrangChunk::Trailer { dong, tong } => {
                    let b = du[i];
                    i += 1;
                    *tong += 1;
                    if *tong > MAX_HEADER {
                        return Err((431, "chunked: trailer quá lớn (> 64 KiB)".into()));
                    }
                    if dong.last() == Some(&b'\r') {
                        if b != b'\n' {
                            return Err((400, "chunked: CRLF trailer không hợp lệ".into()));
                        }
                        dong.pop();
                        if dong.is_empty() {
                            return Ok(KetQuaChunked::Xong(du[i..].to_vec()));
                        }
                        kiem_trailer_server(dong).map_err(|m| (400, m))?;
                        dong.clear();
                    } else if b == b'\n' {
                        return Err((400, "chunked: LF trần trong trailer".into()));
                    } else {
                        dong.push(b);
                    }
                }
            }
        }
        Ok(KetQuaChunked::CanThem)
    }
}

/// **ST-1024** (RFC 9112 §6.5) — trailer phải là field-line hợp lệ (không lưu nội dung).
fn kiem_trailer_server(dong: &[u8]) -> Result<(), String> {
    let s = String::from_utf8_lossy(dong);
    if s.starts_with(' ') || s.starts_with('\t') {
        return Err("chunked: trailer obs-fold".to_string());
    }
    let Some((k, _)) = s.split_once(':') else {
        return Err("chunked: trailer thiếu dấu `:`".to_string());
    };
    if k.ends_with(' ') || k.ends_with('\t') {
        return Err("chunked: trailer có khoảng trắng trước `:`".to_string());
    }
    if !hop_le_ten_header(k) {
        return Err(format!("chunked: trailer tên header không hợp lệ: `{k}`"));
    }
    Ok(())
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
/// `Connection: keep-alive` khi `giu_ket_noi` (chỉ `101` buộc đóng — ST-972).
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
    // **ST-984**: không-thân thắng HEAD — đáp 1xx/204/304 luôn `Content-Length: 0` kể cả khi
    // handler HEAD trả thân (trước đây nhánh HEAD thắng nên phát CL = độ dài thân mà không có thân).
    let cl = if khong_than { 0 } else { body.len() };
    // **ST-972 C1a** (RFC 9112 §9.3): 204/304 có khung biết trước (CL 0, không thân) nên
    // được giữ kết nối; chỉ 101 (nâng giao thức) buộc đóng.
    let conn = if giu_ket_noi && status != 101 {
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
        if !hop_le_ten_header(k)
            || v.contains('\r')
            || v.contains('\n')
            || crate::request::co_ctl_header(v)
        {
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
        let d2 = dau("GET HTTP://host:8080?q=1 HTTP/1.1\r\nHost: host\r\n").unwrap();
        assert_eq!(d2.path, "/");
        assert_eq!(d2.query, vec![("q".to_string(), "1".to_string())]);
    }

    #[test]
    fn tu_choi_dong_yeu_cau_hong() {
        assert_eq!(dau("GET / HTTP/1.1\r\nX: y\r\nz\r\n").unwrap_err().0, 400);
        assert_eq!(dau("GET / HTTP/2\r\n").unwrap_err().0, 400);
        assert_eq!(dau("get / HTTP/1.1\r\n").unwrap_err().0, 400);
        assert_eq!(dau("GET no-slash HTTP/1.1\r\n").unwrap_err().0, 400);
        assert_eq!(dau("GET /%XY HTTP/1.1\r\n").unwrap_err().0, 400);
    }

    /// **ST-996** — BWS trước `:` và obs-fold bị từ chối 400; OWS sau `:` vẫn hợp lệ.
    #[test]
    fn tu_choi_bws_truoc_hai_cham_va_obs_fold() {
        assert_eq!(
            dau("POST / HTTP/1.1\r\nContent-Length : 5\r\n")
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(
            dau("POST / HTTP/1.1\r\nContent-Length\t: 5\r\n")
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(dau("GET / HTTP/1.1\r\nX-A : 1\r\n").unwrap_err().0, 400);
        assert_eq!(
            dau("GET / HTTP/1.1\r\nX-A: 1\r\n Y: 2\r\n").unwrap_err().0,
            400
        );
        assert_eq!(
            dau("GET / HTTP/1.1\r\nX-A: 1\r\n\t2\r\n").unwrap_err().0,
            400
        );
        assert_eq!(
            dau("GET / HTTP/1.1\r\nHost: x\r\n folded\r\n")
                .unwrap_err()
                .0,
            400
        );
        assert!(
            dau("GET / HTTP/1.1\r\nHost: x\r\nX-A:\t1\r\nX-B:  2\r\nX-C:3\r\nX-D:\r\n").is_ok()
        );
        assert_eq!(
            dau("POST / HTTP/1.1\r\nHost: x\r\nContent-Length:\t5\r\n")
                .unwrap()
                .content_length,
            Some(5)
        );
    }

    #[test]
    fn trung_gioi_han_va_chunked() {
        let mut s = String::from("POST / HTTP/1.1\r\n");
        for i in 0..101 {
            s.push_str(&format!("X-{i}: v\r\n"));
        }
        assert_eq!(dau(&s).unwrap_err().0, 431);
        let d_ch = dau("POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n").unwrap();
        assert!(d_ch.chunked && d_ch.content_length.is_none());
        for te in ["gzip, chunked", "chunked, chunked", "gzip", "chunked;ext=1"] {
            let r = dau(&format!(
                "POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: {te}\r\n"
            ));
            assert_eq!(r.unwrap_err().0, 501, "{te}");
        }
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
        let d = dau("GET / HTTP/1.1\r\nHost: x\r\n").unwrap();
        assert!(d.http11 && d.giu_ket_noi);
        let d = dau("GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n").unwrap();
        assert!(!d.giu_ket_noi);
        let d = dau("GET / HTTP/1.0\r\n").unwrap();
        assert!(!d.giu_ket_noi);
        let d = dau("GET / HTTP/1.0\r\nConnection: Keep-Alive\r\n").unwrap();
        assert!(d.giu_ket_noi);
        let mut trung = String::from("GET / HTTP/1.1\r\nHost: x\r\n");
        for _ in 0..99 {
            trung.push_str("X-A: 1\r\n");
        }
        assert!(dau(&trung).is_ok());
        trung.push_str("X-A: 1\r\n");
        assert_eq!(dau(&trung).unwrap_err().0, 431);
        assert_eq!(
            dau("POST / HTTP/1.1\r\nContent-Length:\r\n").unwrap_err().0,
            400
        );
        assert_eq!(
            dau("POST / HTTP/1.1\r\nTransfer-Encoding:\r\n")
                .unwrap_err()
                .0,
            501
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
        assert!(s.contains("Connection: keep-alive\r\n"), "{s}");
        let d204g = dung_dap_co_than(204, &[], "x", false, true);
        let s = String::from_utf8_lossy(&d204g);
        assert!(s.contains("Content-Length: 0\r\n"), "{s}");
        assert!(s.contains("Connection: keep-alive\r\n"), "{s}");
        let d101 = dung_dap_co_than(101, &[], "", false, true);
        let s = String::from_utf8_lossy(&d101);
        assert!(s.contains("Connection: close\r\n"), "{s}");
        let d200 = dung_dap_co_than(200, &[], "ok", false, false);
        assert_eq!(d200, dung_dap(200, &[], "ok"));
        // **ST-984**: HEAD kết hợp 204 — CL 0 như mọi đáp không-thân, không thân theo sau.
        let dhead204 = dung_dap_co_than(204, &[], "thân", true, false);
        let s = String::from_utf8_lossy(&dhead204);
        assert!(s.contains("Content-Length: 0\r\n"), "{s}");
        assert!(s.ends_with("\r\n\r\n"), "{s:?}");
    }

    #[test]
    fn st953_h2_chunked_cat_moi_diem_va_bien() {
        let mau = b"4;ext=1\r\nWiki\r\n5\r\npedia\r\n0\r\nX-T: 1\r\n\r\nGET /2 HTTP/1.1\r\n";
        let mut dc = DocChunked::moi();
        assert_eq!(
            dc.doc(mau).unwrap(),
            KetQuaChunked::Xong(b"GET /2 HTTP/1.1\r\n".to_vec())
        );
        assert_eq!(dc.than(), b"Wikipedia");
        let het = mau.len() - b"GET /2 HTTP/1.1\r\n".len();
        for cat in 0..het {
            let mut d = DocChunked::moi();
            let r1 = d.doc(&mau[..cat]).unwrap();
            assert_eq!(r1, KetQuaChunked::CanThem, "cat {cat}");
            let r2 = d.doc(&mau[cat..]).unwrap();
            assert_eq!(
                r2,
                KetQuaChunked::Xong(b"GET /2 HTTP/1.1\r\n".to_vec()),
                "cat {cat}"
            );
            assert_eq!(d.than(), b"Wikipedia", "cat {cat}");
        }
        let mut d = DocChunked::moi();
        assert_eq!(d.doc(&mau[..het]).unwrap(), KetQuaChunked::Xong(Vec::new()));
        let mut d = DocChunked::moi();
        let qua = format!("{:x}\r\n", MAX_BODY + 1);
        assert_eq!(d.doc(qua.as_bytes()).unwrap_err().0, 413);
        assert_eq!(d.doc(b"zz\r\n").unwrap_err().0, 400);
        assert_eq!(d.doc(b"1\n").unwrap_err().0, 400);
        let mut d = DocChunked::moi();
        assert_eq!(
            d.doc(b"1\r\naX\r\n").unwrap_err().0,
            400,
            "thiếu CRLF sau dữ liệu"
        );
        let mut d = DocChunked::moi();
        assert_eq!(d.doc(b"0\r\n").unwrap(), KetQuaChunked::CanThem);
        let lon: Vec<u8> = vec![b'a'; MAX_HEADER + 1];
        assert_eq!(d.doc(&lon).unwrap_err().0, 431);
        let mut d = DocChunked::moi();
        let mot = b"1\r\nx\r\n";
        for _ in 0..MAX_BODY {
            assert_eq!(d.doc(mot).unwrap(), KetQuaChunked::CanThem);
        }
        assert_eq!(d.doc(b"1\r\n").unwrap_err().0, 413);
        let mut d = DocChunked::moi();
        let dai = vec![b'0'; 8193];
        let mut qua_dai = dai;
        qua_dai.extend_from_slice(b"\r\n");
        assert_eq!(d.doc(&qua_dai).unwrap_err().0, 400);
        let mut d = DocChunked::moi();
        assert_eq!(
            d.doc(b"fffffffffffffffff\r\n").unwrap_err().0,
            400,
            "hex tràn u64"
        );
        let mut d = DocChunked::moi();
        assert_eq!(d.doc(b"1\r\na\rX").unwrap_err().0, 400);
        let mut d = DocChunked::moi();
        assert_eq!(d.doc(b"0\r\nX: 1\n\n").unwrap_err().0, 400);
        // Dữ liệu cắt đúng sau \r của dòng kích thước / CRLF sau dữ liệu.
        let mut d = DocChunked::moi();
        assert_eq!(d.doc(b"3\r").unwrap(), KetQuaChunked::CanThem);
        assert_eq!(d.doc(b"\nabc\r").unwrap(), KetQuaChunked::CanThem);
        assert_eq!(
            d.doc(b"\n0\r\n\r\n").unwrap(),
            KetQuaChunked::Xong(Vec::new())
        );
        // **ST-984**: `than()` từng phần trước `Xong` là tiền tố đã giải mã.
        let mut d = DocChunked::moi();
        assert_eq!(
            d.doc(b"4\r\nWiki\r\n5\r\nped").unwrap(),
            KetQuaChunked::CanThem
        );
        // `than()` phản ánh byte đã nhận vào bộ giải, kể cả phần dữ liệu chunk dở (`ped`).
        assert_eq!(d.than(), b"Wikiped");
        assert_eq!(
            d.doc(b"ia\r\n0\r\n\r\n").unwrap(),
            KetQuaChunked::Xong(Vec::new())
        );
        assert_eq!(d.than(), b"Wikipedia");
        // Chunk cuối có extension; dòng kích thước vỡ CRLF thành `\rX` ⇒ 400.
        let mut d = DocChunked::moi();
        assert_eq!(
            d.doc(b"0;ext\r\n\r\n").unwrap(),
            KetQuaChunked::Xong(Vec::new())
        );
        assert_eq!(d.than(), b"");
        let mut d = DocChunked::moi();
        assert_eq!(d.doc(b"1\rX\n").unwrap_err().0, 400);
    }
    /// **ST-1008** (RFC 9112 §9.3) — `close` thắng `keep-alive` ở cả HTTP/1.0 và 1.1.
    #[test]
    fn st1008_close_thang_keep_alive_o_server() {
        assert!(
            !dau("GET / HTTP/1.0\r\nConnection: keep-alive, close\r\n")
                .unwrap()
                .giu_ket_noi
        );
        assert!(
            !dau("GET / HTTP/1.0\r\nConnection: keep-alive\r\nConnection: close\r\n")
                .unwrap()
                .giu_ket_noi
        );
        assert!(
            dau("GET / HTTP/1.0\r\nConnection: keep-alive\r\n")
                .unwrap()
                .giu_ket_noi
        );
        assert!(!dau("GET / HTTP/1.0\r\n").unwrap().giu_ket_noi);
        assert!(
            !dau("GET / HTTP/1.1\r\nHost: x\r\nConnection: keep-alive, close\r\n")
                .unwrap()
                .giu_ket_noi
        );
        assert!(dau("GET / HTTP/1.1\r\nHost: x\r\n").unwrap().giu_ket_noi);
        assert!(
            !dau("POST / HTTP/1.0\r\nConnection: keep-alive\r\nTransfer-Encoding: chunked\r\n")
                .unwrap()
                .giu_ket_noi
        );
        assert!(
            dau("POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n")
                .unwrap()
                .giu_ket_noi
        );
        assert!(
            !dau(
                "POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n"
            )
            .unwrap()
            .giu_ket_noi
        );
        assert_eq!(dau("GET / HTTP/1.1\r\n").unwrap_err().0, 400);
        assert_eq!(dau("GET / HTTP/1.1\r\nHost:\r\n").unwrap_err().0, 400);
        assert!(
            dau("GET / HTTP/1.0\r\n").is_ok(),
            "HTTP/1.0 không bắt buộc Host"
        );
    }

    #[test]
    fn st1164_server_tu_choi_ctl_trong_header() {
        for bad in [
            "GET / HTTP/1.1\r\nHost: x\r\nX-Ctl: a\x01b\r\n",
            "GET / HTTP/1.1\r\nHost: x\r\nX-Ctl: a\x7fb\r\n",
            "GET / HTTP/1.1\r\nHost: x\r\nX-Ctl: a\x0bb\r\n",
        ] {
            assert_eq!(dau(bad).unwrap_err().0, 400, "{bad:?}");
        }
        assert!(dau("GET / HTTP/1.1\r\nHost: x\r\nX-OK: a\tb\r\n").is_ok());
        let dap = dung_dap_bytes_co_than(
            200,
            &[
                ("X-Ctl".into(), "a\x01b".into()),
                ("X-OK".into(), "ok".into()),
            ],
            b"x",
            false,
            false,
        );
        let s = String::from_utf8_lossy(&dap);
        assert!(!s.contains("X-Ctl"), "{s}");
        assert!(s.contains("X-OK: ok"), "{s}");
    }
}
