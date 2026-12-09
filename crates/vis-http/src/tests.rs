// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-311d (VD-286)** — test đơn vị của HTTP client (`crates/vis-http/src/{lib,async_http}.rs`).

use super::{
    chuan_hoa_target, doc_header, doc_header_day_du, ghep_chunked, noi_location, tach_url, GiaoThuc,
};

#[test]
fn tach_url_dung_va_chan_ngoai_loopback() {
    let u = tach_url("http://127.0.0.1:8080/a?b=1").unwrap();
    assert_eq!(u.giao_thuc, GiaoThuc::Http);
    assert_eq!(u.authority(), "127.0.0.1:8080");
    assert_eq!(u.target, "/a?b=1");
    assert_eq!(u.host, "127.0.0.1");
    assert_eq!(u.cong, 8080);
    assert_eq!(
        tach_url("http://localhost").unwrap().authority(),
        "localhost".to_string()
    );
    assert_eq!(
        tach_url("http://localhost").unwrap().dia_chi(),
        "localhost:80".to_string()
    );
    assert_eq!(
        tach_url("http://127.0.0.1:81").unwrap().target,
        "/".to_string()
    );
    assert!(tach_url("http://example.com/").is_err());
    assert!(tach_url("http://127.0.0.1:99999/").is_err());
    // **ST-314a (W3 H1)**: CRLF trong URL không được vào request-target.
    assert!(tach_url("http://127.0.0.1/x\r\nHost: evil").is_err());
    assert!(tach_url("http://127.0.0.1/x\nY: z").is_err());
    assert!(tach_url("http://127.0.0.1/x\r\n\r\nGET / HTTP/1.1").is_err());
    assert!(tach_url("ftp://127.0.0.1/").is_err());
    assert!(tach_url("http://user@127.0.0.1/").is_err());
    assert!(tach_url("http://[::1]:8080/").is_ok());
    assert!(tach_url("http://127.0.0.2:8080/").is_ok());
    assert!(tach_url("http://10.0.0.1/").is_err());
}

/// **VS3-4a**: `https://` cho host bất kỳ; cổng mặc định 443; IPv6 bọc `[]` khi dựng authority.
#[test]
fn tach_url_https_va_cong_mac_dinh() {
    let u = tach_url("https://example.com/a?x=1").unwrap();
    assert_eq!(u.giao_thuc, GiaoThuc::Https);
    assert_eq!(u.authority(), "example.com");
    assert_eq!(u.target, "/a?x=1");
    assert_eq!(u.url(), "https://example.com/a?x=1");
    assert_eq!(u.dia_chi(), "example.com:443");

    let u = tach_url("https://127.0.0.1:8443").unwrap();
    assert_eq!(u.authority(), "127.0.0.1:8443");
    assert_eq!(u.target, "/");
    assert_eq!(u.url(), "https://127.0.0.1:8443/");

    let u = tach_url("https://[::1]:8443/x").unwrap();
    assert_eq!(u.host, "::1");
    assert_eq!(u.cong, 8443);
    assert_eq!(u.authority(), "[::1]:8443");
    assert_eq!(u.url(), "https://[::1]:8443/x");
    assert!(tach_url("https://[::1/x").is_err());
    assert!(tach_url("https://").is_err());
}

/// `..`/`.` chuẩn hoá, query-only giữ path, fragment/rỗng ⇒ **không theo**.
#[test]
fn chuan_hoa_va_location_day_du() {
    assert_eq!(chuan_hoa_target("/a/b/../c?x=1"), "/a/c?x=1");
    assert_eq!(chuan_hoa_target("/a/./b/"), "/a/b/");
    assert_eq!(chuan_hoa_target("/../x"), "/x");
    let co_so = tach_url("http://127.0.0.1:1/a").unwrap();
    assert_eq!(
        noi_location(&co_so, "/a/b/../c?x=1").unwrap(),
        Some("http://127.0.0.1:1/a/c?x=1".to_string())
    );
    let co_so_query = tach_url("http://127.0.0.1:1/a?old=1").unwrap();
    assert_eq!(
        noi_location(&co_so_query, "?y=2").unwrap(),
        Some("http://127.0.0.1:1/a?y=2".to_string())
    );
    assert_eq!(
        noi_location(&co_so, "b/c").unwrap(),
        Some("http://127.0.0.1:1/b/c".to_string())
    );
    assert_eq!(noi_location(&co_so, "#f").unwrap(), None);
    assert_eq!(noi_location(&co_so, "").unwrap(), None);
    assert_eq!(
        noi_location(&co_so, "http://127.0.0.1:2/x/../y").unwrap(),
        Some("http://127.0.0.1:2/y".to_string())
    );
}

/// **VS3-4a**: redirect giữ scheme; nâng cấp HTTP → HTTPS được, **hạ cấp** HTTPS → HTTP thì không.
#[test]
fn location_giu_scheme_va_chan_ha_cap() {
    let https = tach_url("https://127.0.0.1:1/a").unwrap();
    assert_eq!(
        noi_location(&https, "/x").unwrap(),
        Some("https://127.0.0.1:1/x".to_string())
    );
    let e = noi_location(&https, "http://127.0.0.1:2/x").unwrap_err();
    assert!(e.contains("HTTPS → HTTP"), "lỗi hạ cấp sai: {e}");
    let http = tach_url("http://127.0.0.1:1/a").unwrap();
    assert_eq!(
        noi_location(&http, "https://example.com/x").unwrap(),
        Some("https://example.com/x".to_string())
    );
}

/// **VS3-4b**: userinfo `user:pass@` → Basic auth; không lộ credential trong lỗi/authority.
#[test]
fn tach_url_userinfo_basic_auth() {
    let u = tach_url("http://user:pass@127.0.0.1:8080/a").unwrap();
    assert_eq!(u.authority(), "127.0.0.1:8080");
    assert_eq!(u.authorization().as_deref(), Some("Basic dXNlcjpwYXNz"));
    assert_eq!(u.host, "127.0.0.1");
    let e = tach_url("http://user@127.0.0.1/").unwrap_err();
    assert!(!e.contains("user@"), "lỗi không được lộ userinfo: {e}");
    let e = tach_url("http://user:pa\r\nss@127.0.0.1/").unwrap_err();
    assert!(!e.contains("pa"), "lỗi không được lộ credential: {e}");
}

#[test]
fn doc_header_doc_status_va_content_length() {
    assert_eq!(
        doc_header(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\nX: y").unwrap(),
        (200, Some(9))
    );
    assert_eq!(
        doc_header(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0").unwrap(),
        (404, Some(0))
    );
    assert_eq!(doc_header(b"HTTP/1.1 204 No Content").unwrap(), (204, None));
    assert!(doc_header(b"rac").is_err());
    assert!(doc_header(b"HTTP/1.1 200 OK\r\nContent-Length: x").is_err());
}

/// **VS3-4b**: mặc định HTTP/1.1 giữ kết nối; `Connection: close`/HTTP1.0 không header thì không;
/// HTTP/1.0 + `keep-alive` thì có.
#[test]
fn header_giu_ket_noi_theo_phien_ban_va_connection() {
    assert!(
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nContent-Length: 0")
            .unwrap()
            .giu_ket_noi
    );
    assert!(
        !doc_header_day_du(b"HTTP/1.1 200 OK\r\nConnection: close")
            .unwrap()
            .giu_ket_noi
    );
    assert!(
        !doc_header_day_du(b"HTTP/1.0 200 OK\r\nContent-Length: 0")
            .unwrap()
            .giu_ket_noi
    );
    assert!(
        doc_header_day_du(b"HTTP/1.0 200 OK\r\nConnection: keep-alive")
            .unwrap()
            .giu_ket_noi
    );
    assert!(
        !doc_header_day_du(b"HTTP/1.1 101 Switching Protocols")
            .unwrap()
            .giu_ket_noi
    );
}

/// **VS3-4b**: đọc hết **trailer** để kết nối chunked có thể tái dùng; trả đúng số byte đã dùng.
#[test]
fn chunked_doc_trailer_va_byte_da_dung() {
    let du = b"3\r\nabc\r\n0\r\nX-A: 1\r\n\r\nRAC";
    let (body, dung) = ghep_chunked(du).unwrap().expect("đủ chunk");
    assert_eq!(body, b"abc");
    assert_eq!(dung, du.len() - 3, "3 byte `RAC` phải còn lại");
    let du = b"3\r\nabc\r\n0\r\n\r\n";
    let (body, dung) = ghep_chunked(du).unwrap().expect("đủ chunk");
    assert_eq!(body, b"abc");
    assert_eq!(dung, du.len());
}

#[test]
fn gzip_giai_nen_hop_le() {
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    let raw = b"hello gzip".repeat(10);
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&raw).unwrap();
    let gz = enc.finish().unwrap();
    let out = crate::header::giai_nen_than(&gz, Some("gzip")).unwrap();
    assert_eq!(out, raw);
}

#[test]
fn gzip_du_lieu_hong_tra_loi() {
    let bad = b"not a gzip stream";
    let r = crate::header::giai_nen_than(bad, Some("gzip"));
    assert!(r.is_err(), "{r:?}");
}

#[test]
fn gzip_zip_bomb_bi_chan_tai_tran_max_http() {
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    // compress crate::MAX_HTTP + 64KiB zeros
    let raw = vec![0u8; crate::MAX_HTTP + 64 * 1024];
    let mut enc = GzEncoder::new(Vec::new(), Compression::best());
    enc.write_all(&raw).unwrap();
    let gz = enc.finish().unwrap();
    let r = crate::header::giai_nen_than(&gz, Some("gzip"));
    assert!(r.is_err(), "{r:?}");
    assert!(r.unwrap_err().contains("vượt giới hạn"), "msg");
}

#[test]
fn gzip_none_hoac_identity_giu_nguyen_byte() {
    let raw = b"abc".to_vec();
    assert_eq!(crate::header::giai_nen_than(&raw, None).unwrap(), raw);
    assert_eq!(crate::header::giai_nen_than(&raw, Some("")).unwrap(), raw);
    assert_eq!(
        crate::header::giai_nen_than(&raw, Some("identity")).unwrap(),
        raw
    );
}

/// **Sóng 119 (VD-516)** — request có thân: Content-Length đúng **byte**, header người dùng
/// được ghi, header khung bị bỏ, CR/LF bị từ chối (chống header injection).
#[test]
fn yeu_cau_than_va_chan_header_injection() {
    use crate::request::{yeu_cau_http_than, HeaderThem};
    let hs = vec![
        ("X-Test".to_string(), "một".to_string()),
        ("Host".to_string(), "evil.example".to_string()),
        ("Content-Length".to_string(), "999".to_string()),
    ];
    let req = yeu_cau_http_than(
        "POST",
        "/a?b=1",
        "127.0.0.1:8080",
        HeaderThem::default(),
        &hs,
        "chào 😀".as_bytes(),
    )
    .expect("request hợp lệ");
    assert!(req.starts_with("POST /a?b=1 HTTP/1.1\r\n"));
    assert!(req.contains("X-Test: một\r\n"));
    assert!(!req.contains("evil.example"), "Host người dùng phải bị bỏ");
    assert!(
        req.contains("Content-Length: 10\r\n"),
        "độ dài byte: {req:?}"
    );
    assert!(req.ends_with("\r\n\r\nchào 😀"));

    let xau = vec![("X-Test".to_string(), "a\r\nInjected: 1".to_string())];
    assert!(
        yeu_cau_http_than("GET", "/", "127.0.0.1:1", HeaderThem::default(), &xau, b"").is_err()
    );
    let ten_xau = vec![("X Test".to_string(), "1".to_string())];
    assert!(yeu_cau_http_than(
        "GET",
        "/",
        "127.0.0.1:1",
        HeaderThem::default(),
        &ten_xau,
        b""
    )
    .is_err());
}
