// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-404b (ADR-011 Pha 2)** — bộ tải HTTP/1.1 gọn (HTTPS qua `net-sig`).
mod json;
pub use json::{parse_json, JVal};

use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

pub const GIOI_HAN_TAI: usize = 64 * 1024 * 1024;
/// **ST-888**: deadline tổng cho một lượt tải (một hop HTTP/HTTPS) — chống server nhỏ giọt.
const HAN_TAI_TONG: Duration = Duration::from_secs(300);
/// **ST-1028** — hạn pha connect (trước khi kịp đặt read/write timeout).
const HAN_KET_NOI: Duration = Duration::from_secs(10);
pub const DEFAULT_DIST: &str = "https://github.com/vifast-oss/ViScript/releases/latest/download";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResp {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResp {
    pub fn header(&self, name: &str) -> Option<&str> {
        let n = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| k.to_ascii_lowercase() == n)
            .map(|(_, v)| v.as_str())
    }
}

/// GET URL, theo redirect tối đa 5 lần.
pub fn get(url: &str) -> Result<HttpResp, String> {
    get_gioi_han(url, GIOI_HAN_TAI)
}

/// S6: từ chối redirect hạ cấp https -> http.
pub fn kiem_redirect_khong_ha_cap(from: &str, to: &str) -> Result<(), String> {
    // **ST-1040**: so scheme không phân biệt hoa/thường để không lách chặn hạ cấp.
    if from.to_ascii_lowercase().starts_with("https://")
        && to.to_ascii_lowercase().starts_with("http://")
    {
        return Err(format!(
            "visup: từ chối redirect hạ cấp https -> http: {from} -> {to}"
        ));
    }
    Ok(())
}

/// **ST-887**: host loopback (`localhost`, `127.0.0.0/8`, `::1` dạng có/không ngoặc).
pub fn la_loopback_host(host: &str) -> bool {
    let h = host.trim_start_matches('[').trim_end_matches(']');
    h.eq_ignore_ascii_case("localhost")
        || h.parse::<IpAddr>()
            .map(|ip| ip.is_loopback())
            .unwrap_or(false)
}

/// **ST-887**: chỉ HTTPS; HTTP chỉ cho loopback (mock/test cục bộ).
pub fn kiem_url_an_toan(url: &str) -> Result<(), String> {
    let u = parse_url(url)?;
    if u.scheme == "http" && !la_loopback_host(&u.host) {
        return Err(format!(
            "visup: từ chối `http://` ngoài loopback cho `{url}` — dùng `https://`"
        ));
    }
    Ok(())
}

pub fn get_gioi_han(url: &str, limit: usize) -> Result<HttpResp, String> {
    let mut cur = url.to_string();
    for _ in 0..=5 {
        let resp = get_mot_lan(&cur, limit)?;
        if matches!(resp.status, 301 | 302 | 303 | 307 | 308) {
            let loc = resp
                .header("location")
                .ok_or_else(|| format!("visup: redirect thiếu Location: {cur}"))?;
            let Some(next) = giai_url(&cur, loc)? else {
                return Ok(resp);
            };
            kiem_redirect_khong_ha_cap(&cur, &next)?;
            kiem_url_an_toan(&next)?;
            cur = next;
            continue;
        }
        return Ok(resp);
    }
    Err("visup: quá nhiều redirect (tối đa 5)".to_string())
}

fn get_mot_lan(url: &str, limit: usize) -> Result<HttpResp, String> {
    let u = parse_url(url)?;
    if u.scheme == "http" && !la_loopback_host(&u.host) {
        return Err(format!(
            "visup: từ chối `http://` ngoài loopback cho `{url}` — dùng `https://`"
        ));
    }
    let req = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: visup/{}\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        u.path_q, u.host_header, env!("CARGO_PKG_VERSION")
    );
    let bytes = if u.scheme == "https" {
        get_https(&u, req.as_bytes(), limit)?
    } else if u.scheme == "http" {
        get_http(&u, req.as_bytes(), limit)?
    } else {
        return Err(format!("visup: scheme không hỗ trợ `{}`", u.scheme));
    };
    parse_http_response(&bytes, limit)
}

struct Url {
    scheme: String,
    host: String,
    port: u16,
    path_q: String,
    host_header: String,
}

fn parse_url(url: &str) -> Result<Url, String> {
    use vis_core::parse::url::LoiUrl;
    // S6: từ chối mọi ký tự điều khiển/whitespace để chống header injection.
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(format!(
            "visup: URL chứa ký tự không hợp lệ (điều khiển/whitespace): `{url}`"
        ));
    }
    // **ST-1040/ST-1154/ST-1159/ST-1236**: tách scheme/fragment/authority/path/query qua
    // `vis_core::parse::url` (từ chối userinfo), giữ thông điệp lỗi công khai của vis-up.
    let phan = vis_core::parse::url::tach_url_khong_userinfo(url).map_err(|e| match e {
        LoiUrl::SchemeKhongHoTro => format!("visup: URL không hợp lệ `{url}`"),
        LoiUrl::UserinfoKhongHoTro => format!("visup: URL chứa userinfo không hỗ trợ: {url}"),
        LoiUrl::Ipv6ThieuDong { .. } => format!("visup: URL thiếu `]` đóng IPv6: {url}"),
        LoiUrl::Ipv6SaiDang { .. } => format!("visup: URL không hợp lệ `{url}`"),
        LoiUrl::NhieuHaiCham { .. } => {
            format!("visup: authority chứa `:` phải bọc `[]` (IPv6): {url}")
        }
        LoiUrl::ThieuHostRong | LoiUrl::ThieuHost { .. } => {
            format!("visup: URL thiếu host: {url}")
        }
        LoiUrl::CongKhongHopLe { .. } => format!("visup: port không hợp lệ: {url}"),
        LoiUrl::UserinfoSaiDang | LoiUrl::UserinfoCtl => {
            unreachable!("vis-up từ chối mọi userinfo trước khi kiểm dạng")
        }
    })?;
    // **ST-1153**: `[`/`]` lạc trong host không bọc IPv6 là URL hỏng.
    if !phan.authority.starts_with('[') && (phan.host.contains('[') || phan.host.contains(']')) {
        return Err(format!("visup: host chứa ngoặc vuông không hợp lệ: {url}"));
    }
    let scheme = phan.giao_thuc.ten().to_string();
    let host = if phan.ipv6 {
        format!("[{}]", phan.host)
    } else {
        phan.host
    };
    let port = phan.cong;
    let host_header = if (scheme == "https" && port == 443) || (scheme == "http" && port == 80) {
        host.clone()
    } else {
        format!("{host}:{port}")
    };
    Ok(Url {
        scheme,
        host,
        port,
        path_q: phan.target,
        host_header,
    })
}

fn giai_url(base: &str, loc: &str) -> Result<Option<String>, String> {
    // **ST-1094**: bỏ fragment khỏi Location; rỗng/fragment-only ⇒ không theo redirect
    // (soi gương vis-http::noi_location).
    let loc = loc.split('#').next().unwrap_or("");
    if loc.is_empty() {
        return Ok(None);
    }
    // **ST-1040**: scheme hoa/thường và protocol-relative `//host/...`.
    let lower = loc.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return Ok(Some(loc.to_string()));
    }
    let b = parse_url(base)?;
    if loc.starts_with("//") {
        return Ok(Some(format!("{}:{}", b.scheme, loc)));
    }
    if loc.starts_with('/') {
        return Ok(Some(format!("{}://{}{}", b.scheme, b.host_header, loc)));
    }
    if loc.starts_with('?') {
        // Query-only: giữ path cũ, thay query.
        let path = b.path_q.split('?').next().unwrap_or("/");
        return Ok(Some(format!(
            "{}://{}{}{}",
            b.scheme, b.host_header, path, loc
        )));
    }
    // relative
    let base_path = &b.path_q;
    let dir = match base_path.rfind('/') {
        Some(i) => &base_path[..=i],
        None => "/",
    };
    Ok(Some(format!(
        "{}://{}{}{}",
        b.scheme, b.host_header, dir, loc
    )))
}

/// **ST-1028** — connect có hạn tổng (mọi SocketAddr dùng chung deadline 10 s).
fn ket_noi_co_han(addr: &str) -> Result<TcpStream, String> {
    let ds: Vec<_> = addr
        .to_socket_addrs()
        .map_err(|e| format!("visup: không phân giải được {addr}: {e}"))?
        .collect();
    let han = Instant::now() + HAN_KET_NOI;
    let mut loi = "không có địa chỉ".to_string();
    for sa in ds {
        let con = han.saturating_duration_since(Instant::now());
        if con.is_zero() {
            break;
        }
        match TcpStream::connect_timeout(&sa, con) {
            Ok(s) => return Ok(s),
            Err(e) => loi = e.to_string(),
        }
    }
    Err(format!("visup: không kết nối {addr}: {loi}"))
}

fn get_http(u: &Url, req: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    let addr = format!("{}:{}", u.host, u.port);
    let mut stream = ket_noi_co_han(&addr)?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    stream
        .write_all(req)
        .map_err(|e| format!("visup: lỗi gửi HTTP: {e}"))?;
    doc_toan_bo(&mut stream, limit, Instant::now() + HAN_TAI_TONG)
}

fn doc_toan_bo<R: Read>(r: &mut R, limit: usize, han: Instant) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        if Instant::now() >= han {
            return Err(format!(
                "visup: tải quá hạn tổng {} giây",
                HAN_TAI_TONG.as_secs()
            ));
        }
        let n = r
            .read(&mut buf)
            .map_err(|e| format!("visup: lỗi đọc HTTP: {e}"))?;
        if n == 0 {
            break;
        }
        if out.len() + n > limit {
            return Err(format!("visup: phản hồi vượt giới hạn {limit} byte"));
        }
        out.extend_from_slice(&buf[..n]);
    }
    Ok(out)
}

#[cfg(not(feature = "net-sig"))]
fn get_https(_u: &Url, _req: &[u8], _limit: usize) -> Result<Vec<u8>, String> {
    Err("visup: tải HTTPS yêu cầu build với feature `net-sig` (fail-closed)".to_string())
}

#[cfg(feature = "net-sig")]
fn doc_pem_certs(pem: &str) -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, String> {
    const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
    const END: &str = "-----END CERTIFICATE-----";
    let mut out = Vec::new();
    let mut rest = pem;
    while let Some(b) = rest.find(BEGIN) {
        rest = &rest[b + BEGIN.len()..];
        let e = rest
            .find(END)
            .ok_or_else(|| "visup: PEM thiếu END CERTIFICATE".to_string())?;
        let b64: String = rest[..e].chars().filter(|c| !c.is_whitespace()).collect();
        rest = &rest[e + END.len()..];
        let der = base64_decode_std(&b64)
            .ok_or_else(|| "visup: PEM base64 không hợp lệ trong VISUP_CA_CERT".to_string())?;
        out.push(rustls::pki_types::CertificateDer::from(der));
    }
    if out.is_empty() {
        return Err("visup: VISUP_CA_CERT không chứa chứng chỉ PEM hợp lệ".to_string());
    }
    Ok(out)
}

#[cfg(feature = "net-sig")]
fn base64_decode_std(s: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes: Vec<u8> = s
        .bytes()
        .filter(|b| *b != b'=' && !b.is_ascii_whitespace())
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let a = val(bytes[i])?;
        let b = val(bytes[i + 1])?;
        let c = val(bytes[i + 2])?;
        let d = val(bytes[i + 3])?;
        let n = ((a as u32) << 18) | ((b as u32) << 12) | ((c as u32) << 6) | (d as u32);
        out.push(((n >> 16) & 0xff) as u8);
        out.push(((n >> 8) & 0xff) as u8);
        out.push((n & 0xff) as u8);
        i += 4;
    }
    let rem = bytes.len() - i;
    if rem == 1 {
        return None;
    }
    if rem == 2 {
        let a = val(bytes[i])?;
        let b = val(bytes[i + 1])?;
        let n = ((a as u32) << 18) | ((b as u32) << 12);
        out.push(((n >> 16) & 0xff) as u8);
    } else if rem == 3 {
        let a = val(bytes[i])?;
        let b = val(bytes[i + 1])?;
        let c = val(bytes[i + 2])?;
        let n = ((a as u32) << 18) | ((b as u32) << 12) | ((c as u32) << 6);
        out.push(((n >> 16) & 0xff) as u8);
        out.push(((n >> 8) & 0xff) as u8);
    }
    Some(out)
}

#[cfg(feature = "net-sig")]
fn server_name_tls(host: &str) -> Result<rustls::pki_types::ServerName<'static>, String> {
    let h = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = h.parse::<std::net::IpAddr>() {
        return Ok(rustls::pki_types::ServerName::IpAddress(
            rustls::pki_types::IpAddr::from(ip),
        ));
    }
    rustls::pki_types::ServerName::try_from(host.to_string())
        .map_err(|e| format!("visup: tên server TLS không hợp lệ `{host}`: {e}"))
}

#[cfg(feature = "net-sig")]
fn get_https(u: &Url, req: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    use std::sync::Arc;
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    if let Ok(ca_path) = std::env::var("VISUP_CA_CERT") {
        let ca_path = ca_path.trim().to_string();
        if !ca_path.is_empty() {
            // **ST-1054**: trần 4 MiB + chỉ tệp thường, chặn FIFO/OOM từ biến môi trường.
            let pem =
                crate::archive::doc_chuoi_co_tran(std::path::Path::new(&ca_path), 4 * 1024 * 1024)
                    .map_err(|e| format!("visup: không đọc VISUP_CA_CERT `{ca_path}`: {e}"))?;
            let certs = doc_pem_certs(&pem)?;
            for c in certs {
                roots.add(c).map_err(|e| {
                    format!("visup: chứng chỉ VISUP_CA_CERT không hợp lệ `{ca_path}`: {e}")
                })?;
            }
        }
    }
    let config = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let server_name = server_name_tls(&u.host)?;
    let addr = format!("{}:{}", u.host, u.port);
    let mut sock = ket_noi_co_han(&addr)?;
    let _ = sock.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = sock.set_write_timeout(Some(Duration::from_secs(30)));
    let mut conn = rustls::ClientConnection::new(Arc::new(config), server_name)
        .map_err(|e| format!("visup: lỗi TLS: {e}"))?;
    let mut tls = rustls::Stream::new(&mut conn, &mut sock);
    tls.write_all(req)
        .map_err(|e| format!("visup: lỗi gửi HTTPS: {e}"))?;
    doc_toan_bo(&mut tls, limit, Instant::now() + HAN_TAI_TONG)
}

/// **ST-1028/ST-1235** — tên header token RFC 9110 chuyển tiếp `vis_core::parse::http_header`.
fn la_token_header(s: &str) -> bool {
    vis_core::parse::http_header::la_token(s)
}

fn parse_http_response(raw: &[u8], limit: usize) -> Result<HttpResp, String> {
    let sep = tim_crlfcrlf(raw).ok_or_else(|| "visup: phản hồi HTTP không hợp lệ".to_string())?;
    let head = &raw[..sep];
    let mut body = raw[sep + 4..].to_vec();
    let head_str = String::from_utf8_lossy(head);
    let mut lines = head_str.split("\r\n");
    let status_line = lines
        .next()
        .ok_or_else(|| "visup: thiếu status line".to_string())?;
    if status_line.bytes().any(|b| b == b'\r' || b == b'\n') {
        return Err("visup: status line chứa CR/LF trần".to_string());
    }
    let tok = status_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| "visup: status line không hợp lệ".to_string())?;
    if tok.len() != 3 || !vis_core::parse::so::chi_chu_so(tok) {
        return Err("visup: status line không hợp lệ".to_string());
    }
    let status: u16 = vis_core::parse::so::parse_u16(tok)
        .ok_or_else(|| "visup: status code không hợp lệ".to_string())?;
    let mut headers: Vec<(String, String)> = Vec::new();
    let mut location_dau: Option<String> = None;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if line.bytes().any(|b| b == b'\r' || b == b'\n') {
            return Err("visup: header chứa CR/LF trần".to_string());
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            return Err("visup: header obs-fold không hợp lệ".to_string());
        }
        let Some((k, v)) = line.split_once(':') else {
            return Err(format!("visup: header thiếu dấu `:`: `{line}`"));
        };
        if !la_token_header(k) {
            return Err(format!("visup: tên header không hợp lệ: `{k}`"));
        }
        // **ST-1166/ST-1235**: field-value RFC 9110 không chứa CTL trừ HTAB (kiểm trước trim).
        if vis_core::parse::http_header::co_ctl(v) {
            return Err(format!("visup: header `{k}` chứa ký tự điều khiển"));
        }
        let v = v.trim();
        if k.eq_ignore_ascii_case("location") {
            if let Some(cu) = &location_dau {
                if cu != v {
                    return Err("visup: Location lặp khác giá trị".to_string());
                }
            } else {
                location_dau = Some(v.to_string());
            }
        }
        headers.push((k.to_string(), v.to_string()));
    }
    let co_te = headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("transfer-encoding"));
    let mut chunked = false;
    let mut so_chunked = 0usize;
    for (_, v) in headers
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case("transfer-encoding"))
    {
        for x in v.split(',') {
            let x = x.trim();
            if x.is_empty() {
                continue;
            }
            let (ten, co_ts) = match x.split_once(';') {
                Some((n, _)) => (n.trim(), true),
                None => (x, false),
            };
            if !la_token_header(ten) {
                return Err(format!("visup: Transfer-Encoding không hợp lệ: `{v}`"));
            }
            if ten.eq_ignore_ascii_case("chunked") {
                if co_ts {
                    return Err("visup: Transfer-Encoding: chunked không được có tham số".into());
                }
                so_chunked += 1;
                if so_chunked > 1 {
                    return Err("visup: Transfer-Encoding: chunked lặp".into());
                }
                chunked = true;
            }
        }
    }
    let mut cl: Option<usize> = None;
    for (_, v) in headers
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case("content-length"))
    {
        let v = v.trim();
        if !vis_core::parse::so::chi_chu_so(v) {
            return Err("visup: Content-Length không hợp lệ".to_string());
        }
        let n: usize = vis_core::parse::so::parse_usize(v)
            .ok_or_else(|| "visup: Content-Length không hợp lệ".to_string())?;
        if let Some(cu) = cl {
            if cu != n {
                return Err("visup: Content-Length lặp khác giá trị".to_string());
            }
        } else {
            cl = Some(n);
        }
    }
    if co_te && cl.is_some() {
        return Err("visup: Content-Length và Transfer-Encoding không được cùng có".to_string());
    }
    if chunked {
        body = decode_chunked(&body, limit)?;
    } else if let Some(n) = cl {
        if n > limit {
            return Err(format!("visup: phản hồi vượt giới hạn {limit} byte"));
        }
        if body.len() < n {
            return Err("visup: phản hồi bị cắt ngắn".to_string());
        }
        body.truncate(n);
    }
    if body.len() > limit {
        return Err(format!("visup: phản hồi vượt giới hạn {limit} byte"));
    }
    Ok(HttpResp {
        status,
        headers,
        body,
    })
}

fn tim_crlfcrlf(b: &[u8]) -> Option<usize> {
    b.windows(4).position(|w| w == b"\r\n\r\n")
}

fn decode_chunked(mut data: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let line_end = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or_else(|| "visup: chunked không hợp lệ".to_string())?;
        let line = &data[..line_end];
        if line.iter().any(|b| *b == b'\r' || *b == b'\n') {
            return Err("visup: chunk size chứa CR/LF trần".to_string());
        }
        let size_str = String::from_utf8_lossy(line);
        let size_str = size_str.split(';').next().unwrap_or("").trim();
        if !vis_core::parse::so::chi_hex(size_str) {
            return Err("visup: chunk size không hợp lệ".to_string());
        }
        let size = vis_core::parse::so::parse_hex_usize(size_str)
            .ok_or_else(|| "visup: chunk size không hợp lệ".to_string())?;
        data = &data[line_end + 2..];
        if size == 0 {
            break;
        }
        // **ST-1036**: tránh tràn cộng khi chunk-size khổng lồ (usize::MAX).
        if size > limit.saturating_sub(out.len()) {
            return Err(format!("visup: phản hồi vượt giới hạn {limit} byte"));
        }
        if data.len() < size.saturating_add(2) {
            return Err("visup: chunk bị cắt ngắn".to_string());
        }
        if &data[size..size + 2] != b"\r\n" {
            return Err("visup: chunk thiếu CRLF sau dữ liệu".to_string());
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
    Ok(out)
}

/// Chọn dist server: VISUP_DIST_SERVER > settings.dist_server > mặc định GitHub Releases.
pub fn dist_server(st: &crate::settings::Settings) -> String {
    if let Ok(v) = std::env::var("VISUP_DIST_SERVER") {
        let t = v.trim().to_string();
        if !t.is_empty() {
            return t;
        }
    }
    if let Some(v) = &st.dist_server {
        let t = v.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    DEFAULT_DIST.to_string()
}

pub use crate::manifest::{
    kiem_ten_archive_an_toan, kiem_ten_tep_an_toan, la_version_hop_le, parse_channel_manifest,
    ung_vien_manifest, ChannelAsset, ChannelManifest, ChannelTarget,
};

#[cfg(test)]
#[path = "../net_tests.rs"]
mod tests;
