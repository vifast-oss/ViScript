// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-404b (ADR-011 Pha 2)** — bộ tải HTTP/1.1 gọn (HTTPS qua `net-sig`).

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
    // S6: từ chối mọi ký tự điều khiển/whitespace để chống header injection.
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(format!(
            "visup: URL chứa ký tự không hợp lệ (điều khiển/whitespace): `{url}`"
        ));
    }
    // **ST-1040**: scheme không phân biệt hoa/thường (chuẩn hoá lowercase).
    let lower = url.to_ascii_lowercase();
    let (scheme, rest) = if lower.starts_with("https://") {
        ("https".to_string(), &url[8..])
    } else if lower.starts_with("http://") {
        ("http".to_string(), &url[7..])
    } else {
        return Err(format!("visup: URL không hợp lệ `{url}`"));
    };
    // **ST-1154**: tách authority tại `/`, `?` hoặc `#` đầu tiên; URL chỉ có query
    // (`https://host?x=1`) có path `/`.
    // **ST-1159**: bỏ fragment trước khi tách authority/path; request-target không gửi `#`.
    let rest = rest.split('#').next().unwrap_or("");
    let (auth, path_q) = match rest.find(['/', '?', '#']) {
        Some(i) if rest.as_bytes()[i] == b'/' => (&rest[..i], rest[i..].to_string()),
        Some(i) => (&rest[..i], format!("/{}", &rest[i..])),
        None => (rest, "/".to_string()),
    };
    // **ST-1028**: userinfo không hỗ trợ (tránh hiểu nhầm host).
    if auth.contains('@') {
        return Err(format!("visup: URL chứa userinfo không hỗ trợ: {url}"));
    }
    // S6: hỗ trợ IPv6 bracketed [::1]:port
    let (host, port) = if let Some(sau) = auth.strip_prefix('[') {
        // **ST-1111**: mở `[` phải có `]` đóng; thiếu là URL hỏng, không rơi nhánh host:port.
        let Some(bracket_end) = sau.find(']') else {
            return Err(format!("visup: URL thiếu `]` đóng IPv6: {url}"));
        };
        let host_inner = &auth[1..1 + bracket_end]; // without brackets
        let after = &auth[1 + bracket_end + 1..]; // after ']'
        let port = if let Some(pstr) = after.strip_prefix(':') {
            if pstr.is_empty() || !pstr.chars().all(|c| c.is_ascii_digit()) {
                return Err(format!("visup: port không hợp lệ: {url}"));
            }
            pstr.parse::<u16>()
                .map_err(|_| format!("visup: port không hợp lệ: {url}"))?
        } else if after.is_empty() {
            if scheme == "https" {
                443
            } else {
                80
            }
        } else {
            return Err(format!("visup: URL không hợp lệ `{url}`"));
        };
        (format!("[{host_inner}]"), port)
    } else if auth.matches(':').count() > 1 {
        // **ST-1111**: IPv6 trần không bọc [] (nhiều `:`) bị từ chối, đồng nhất ST-1103.
        return Err(format!(
            "visup: authority chứa `:` phải bọc `[]` (IPv6): {url}"
        ));
    } else if let Some(i) = auth.rfind(':') {
        let pstr = &auth[i + 1..];
        if pstr.is_empty() || !pstr.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("visup: port không hợp lệ: {url}"));
        }
        let p: u16 = pstr
            .parse()
            .map_err(|_| format!("visup: port không hợp lệ: {url}"))?;
        (auth[..i].to_string(), p)
    } else {
        (auth.to_string(), if scheme == "https" { 443 } else { 80 })
    };
    if host.is_empty() || host == "[]" {
        return Err(format!("visup: URL thiếu host: {url}"));
    }
    // **ST-1153**: `[`/`]` lạc trong host không bọc IPv6 là URL hỏng.
    if !auth.starts_with('[') && (host.contains('[') || host.contains(']')) {
        return Err(format!("visup: host chứa ngoặc vuông không hợp lệ: {url}"));
    }
    let host_header = if (scheme == "https" && port == 443) || (scheme == "http" && port == 80) {
        host.clone()
    } else {
        format!("{host}:{port}")
    };
    Ok(Url {
        scheme,
        host,
        port,
        path_q,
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

/// **ST-1028** — tên header phải là token RFC 9110 (tchar), không BWS/trắng.
fn la_token_header(s: &str) -> bool {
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
    if tok.len() != 3 || !tok.bytes().all(|b| b.is_ascii_digit()) {
        return Err("visup: status line không hợp lệ".to_string());
    }
    let status: u16 = tok
        .parse()
        .map_err(|_| "visup: status code không hợp lệ".to_string())?;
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
        // **ST-1166**: field-value RFC 9110 không chứa CTL trừ HTAB (kiểm trước trim).
        if v.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7f) {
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
        if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
            return Err("visup: Content-Length không hợp lệ".to_string());
        }
        let n: usize = v
            .parse()
            .map_err(|_| "visup: Content-Length không hợp lệ".to_string())?;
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
        if size_str.is_empty() || !size_str.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("visup: chunk size không hợp lệ".to_string());
        }
        let size = usize::from_str_radix(size_str, 16)
            .map_err(|_| "visup: chunk size không hợp lệ".to_string())?;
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

// ---- minimal JSON parser ----
#[derive(Debug, Clone, PartialEq)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(std::collections::BTreeMap<String, JVal>),
}
impl JVal {
    pub fn as_str(&self) -> Option<&str> {
        if let JVal::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_obj(&self) -> Option<&std::collections::BTreeMap<String, JVal>> {
        if let JVal::Obj(m) = self {
            Some(m)
        } else {
            None
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        if let JVal::Num(n) = self {
            if *n >= 0.0 {
                Some(*n as u64)
            } else {
                None
            }
        } else {
            None
        }
    }
}

const JSON_MAX_DEPTH: usize = 64;

struct Jp<'a> {
    b: &'a [u8],
    i: usize,
    depth: usize,
}
impl<'a> Jp<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.b.get(self.i).copied()
    }
    fn parse_val(&mut self) -> Result<JVal, String> {
        self.skip_ws();
        match self.peek().ok_or_else(|| "visup: JSON rỗng".to_string())? {
            b'"' => Ok(JVal::Str(self.parse_str()?)),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' => {
                self.expect(b"true")?;
                Ok(JVal::Bool(true))
            }
            b'f' => {
                self.expect(b"false")?;
                Ok(JVal::Bool(false))
            }
            b'n' => {
                self.expect(b"null")?;
                Ok(JVal::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_num(),
            c => Err(format!("visup: JSON ký tự không hợp lệ `{}`", c as char)),
        }
    }
    fn expect(&mut self, s: &[u8]) -> Result<(), String> {
        self.skip_ws();
        if self.b.get(self.i..self.i + s.len()) == Some(s) {
            self.i += s.len();
            Ok(())
        } else {
            Err("visup: JSON token không hợp lệ".to_string())
        }
    }
    fn parse_str(&mut self) -> Result<String, String> {
        self.expect(b"\"")?;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self
                        .b
                        .get(self.i)
                        .ok_or_else(|| "visup: JSON string bị cắt".to_string())?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if self.i + 4 > self.b.len() {
                                return Err("visup: JSON \\u không hợp lệ".to_string());
                            }
                            let hex =
                                std::str::from_utf8(&self.b[self.i..self.i + 4]).unwrap_or("");
                            if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                                return Err("visup: JSON \\u không hợp lệ".to_string());
                            }
                            let cp = u16::from_str_radix(hex, 16)
                                .map_err(|_| "visup: JSON \\u không hợp lệ".to_string())?;
                            self.i += 4;
                            if (0xD800..=0xDBFF).contains(&cp) {
                                // ST-890: bắt buộc cặp surrogate thấp hợp lệ, không panic/trừ tràn.
                                if self.b.get(self.i..self.i + 2) != Some(b"\\u") {
                                    return Err("visup: JSON surrogate không có cặp".to_string());
                                }
                                self.i += 2;
                                if self.i + 4 > self.b.len() {
                                    return Err("visup: JSON surrogate không hợp lệ".to_string());
                                }
                                let hex2 =
                                    std::str::from_utf8(&self.b[self.i..self.i + 4]).unwrap_or("");
                                if !hex2.bytes().all(|b| b.is_ascii_hexdigit()) {
                                    return Err("visup: JSON surrogate".to_string());
                                }
                                let lo = u16::from_str_radix(hex2, 16)
                                    .map_err(|_| "visup: JSON surrogate".to_string())?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return Err("visup: JSON surrogate không hợp lệ".to_string());
                                }
                                self.i += 4;
                                let cp =
                                    0x10000 + (((cp as u32 - 0xD800) << 10) | (lo as u32 - 0xDC00));
                                out.push(
                                    char::from_u32(cp)
                                        .ok_or_else(|| "visup: JSON surrogate".to_string())?,
                                );
                            } else if (0xDC00..=0xDFFF).contains(&cp) {
                                return Err("visup: JSON surrogate lẻ".to_string());
                            } else if let Some(ch) = char::from_u32(cp as u32) {
                                out.push(ch);
                            } else {
                                return Err("visup: JSON \\u ngoài miền".to_string());
                            }
                        }
                        _ => return Err("visup: JSON escape không hợp lệ".to_string()),
                    }
                }
                _ => {
                    // utf-8 byte
                    if c < 0x80 {
                        if c < 0x20 {
                            return Err("visup: JSON string chứa ký tự điều khiển".to_string());
                        }
                        out.push(c as char);
                    } else {
                        // decode utf8 sequence
                        let w = if c & 0xE0 == 0xC0 {
                            2
                        } else if c & 0xF0 == 0xE0 {
                            3
                        } else if c & 0xF8 == 0xF0 {
                            4
                        } else {
                            1
                        };
                        let end = (self.i - 1 + w).min(self.b.len());
                        let s = std::str::from_utf8(&self.b[self.i - 1..end])
                            .map_err(|_| "visup: JSON UTF-8 lỗi".to_string())?;
                        for ch in s.chars() {
                            out.push(ch);
                        }
                        self.i = end;
                    }
                }
            }
        }
        Err("visup: JSON string chưa đóng".to_string())
    }
    fn vao_sau(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > JSON_MAX_DEPTH {
            return Err(format!(
                "visup: JSON lồng quá sâu (tối đa {JSON_MAX_DEPTH})"
            ));
        }
        Ok(())
    }
    fn ra_ngoai(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }
    fn parse_obj(&mut self) -> Result<JVal, String> {
        self.vao_sau()?;
        self.expect(b"{")?;
        let mut m = std::collections::BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            self.ra_ngoai();
            return Ok(JVal::Obj(m));
        }
        loop {
            let k = self.parse_str()?;
            self.skip_ws();
            self.expect(b":")?;
            let v = self.parse_val()?;
            if m.contains_key(&k) {
                self.ra_ngoai();
                return Err(format!("visup: JSON object trùng khoá `{k}`"));
            }
            m.insert(k, v);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b'}') => {
                    self.i += 1;
                    break;
                }
                _ => {
                    self.ra_ngoai();
                    return Err("visup: JSON object lỗi cú pháp".to_string());
                }
            }
        }
        self.ra_ngoai();
        Ok(JVal::Obj(m))
    }
    fn parse_arr(&mut self) -> Result<JVal, String> {
        self.vao_sau()?;
        self.expect(b"[")?;
        let mut a = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            self.ra_ngoai();
            return Ok(JVal::Arr(a));
        }
        loop {
            a.push(self.parse_val()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b']') => {
                    self.i += 1;
                    break;
                }
                _ => {
                    self.ra_ngoai();
                    return Err("visup: JSON array lỗi cú pháp".to_string());
                }
            }
        }
        self.ra_ngoai();
        Ok(JVal::Arr(a))
    }
    fn parse_num(&mut self) -> Result<JVal, String> {
        self.skip_ws();
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        // **ST-1104** (RFC 8259): phần nguyên `0 | [1-9][0-9]*`, không leading zero.
        if self.i >= self.b.len() || !self.b[self.i].is_ascii_digit() {
            return Err("visup: JSON number lỗi".to_string());
        }
        if self.b[self.i] == b'0' {
            self.i += 1;
            if self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                return Err("visup: JSON number lỗi".to_string());
            }
        } else {
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
        }
        if self.i < self.b.len() && self.b[self.i] == b'.' {
            self.i += 1;
            let dau = self.i;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
            if self.i == dau {
                return Err("visup: JSON number lỗi".to_string());
            }
        }
        if self.i < self.b.len() && (self.b[self.i] == b'e' || self.b[self.i] == b'E') {
            self.i += 1;
            if self.i < self.b.len() && (self.b[self.i] == b'+' || self.b[self.i] == b'-') {
                self.i += 1;
            }
            let dau = self.i;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
            if self.i == dau {
                return Err("visup: JSON number lỗi".to_string());
            }
        }
        let s = std::str::from_utf8(&self.b[start..self.i])
            .map_err(|_| "visup: JSON number lỗi".to_string())?;
        let n: f64 = s
            .parse()
            .map_err(|_| "visup: JSON number lỗi".to_string())?;
        if !n.is_finite() {
            return Err("visup: JSON number vượt miền".to_string());
        }
        Ok(JVal::Num(n))
    }
}

pub fn parse_json(s: &str) -> Result<JVal, String> {
    let mut p = Jp {
        b: s.as_bytes(),
        i: 0,
        depth: 0,
    };
    let v = p.parse_val()?;
    p.skip_ws();
    if p.i != p.b.len() {
        return Err("visup: JSON thừa dữ liệu sau giá trị".to_string());
    }
    Ok(v)
}

#[cfg(test)]
#[path = "net_tests.rs"]
mod tests;
