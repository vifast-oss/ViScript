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
    assert_eq!(chuan_hoa_target("/a//b"), "/a//b");
    assert_eq!(chuan_hoa_target("/a/b/."), "/a/b/");
    assert_eq!(chuan_hoa_target("/a/b/.."), "/a/");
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
fn st1002_chunked_size_line_qua_tran_va_cr_tran() {
    // Đủ CRLF nhưng quá trần (8193 chữ số hex, toàn '0' lẽ ra là chunk 0)
    let mut dai = vec![b'0'; 8193];
    dai.extend_from_slice(b"\r\n\r\n");
    assert!(ghep_chunked(&dai).unwrap_err().contains("quá dài"));
    // Biên 8192 vẫn nhận: chunk 0 + trailer trống
    let mut dung = vec![b'0'; 8192];
    dung.extend_from_slice(b"\r\n\r\n");
    assert_eq!(
        ghep_chunked(&dung).unwrap().unwrap(),
        (Vec::new(), dung.len())
    );
    // Chưa CRLF đã vượt trần ⇒ Err ngay, không phải Ok(None)
    assert!(ghep_chunked(&vec![b'1'; 8193])
        .unwrap_err()
        .contains("quá dài"));
    // 8192 byte + '\r' chờ '\n' (cắt giữa hai lần đọc) ⇒ Ok(None), không Err oan
    let mut cat = vec![b'0'; 8192];
    cat.push(b'\r');
    assert!(ghep_chunked(&cat).unwrap().is_none());
    // CR trần trước CRLF kết thúc: trước đây trim_ascii nuốt `\r` và nhận size 3
    assert!(ghep_chunked(b"3\r\r\nabc\r\n0\r\n\r\n").is_err());
    assert!(ghep_chunked(b"3\nabc\r\n0\r\n\r\n").is_err());
    // BWS + chunk mở rộng giữ nguyên tương thích
    let (body, _) = ghep_chunked(b" 3 ;ext=1\r\nabc\r\n0\r\n\r\n")
        .unwrap()
        .expect("đủ chunk");
    assert_eq!(body, b"abc");
}

#[test]
fn st1002_chunked_trailer_qua_tran_truoc_khi_nhan_dong_trong() {
    use crate::MAX_HEADER;
    // Chưa CRLF đã vượt trần ⇒ Err (trước: Ok(None))
    let mut chua_xong = b"0\r\n".to_vec();
    chua_xong.extend_from_slice(&vec![b'a'; MAX_HEADER + 1]);
    assert!(ghep_chunked(&chua_xong)
        .unwrap_err()
        .contains("trailer quá lớn"));
    // Dòng trailer chạm đúng trần, dòng trống đẩy vượt ⇒ Err trước khi nhận
    let mut day = b"0\r\n".to_vec();
    day.extend_from_slice(&vec![b'a'; MAX_HEADER - 2]);
    day.extend_from_slice(b"\r\n\r\n");
    assert!(ghep_chunked(&day).unwrap_err().contains("trailer quá lớn"));
    // Trailer hợp lệ dưới trần + trailer thiếu CRLF cuối vẫn Ok(None) như cũ
    assert!(ghep_chunked(b"0\r\nX-A: 1\r\n\r\n").is_ok());
    assert!(ghep_chunked(b"0\r\nX-A: 1").unwrap().is_none());
    // CR trần trong trailer ⇒ Err như DocChunked
    assert!(ghep_chunked(b"0\r\nX: a\rb\r\n\r\n").is_err());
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

#[test]
fn tach_url_cat_fragment_va_tu_choi_khoang_trang() {
    let u = tach_url("http://127.0.0.1:8080/echo#frag").unwrap();
    assert_eq!(u.target, "/echo");
    let u = tach_url("http://127.0.0.1:8080#frag").unwrap();
    assert_eq!(u.target, "/");
    assert_eq!(u.authority(), "127.0.0.1:8080");
    let e = tach_url("http://127.0.0.1:8080/x y").unwrap_err();
    assert!(e.contains("khoảng trắng"), "{e}");
    let e = tach_url("http://127.0.0.1:8080/a b#x").unwrap_err();
    assert!(e.contains("khoảng trắng"), "{e}");
}

#[test]
fn header_tu_choi_content_length_trung_khac_va_cl_te() {
    assert!(
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Length: 6").is_err()
    );
    assert!(
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Length: 5").is_ok()
    );
    assert!(doc_header_day_du(
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nTransfer-Encoding: chunked"
    )
    .is_err());
}

#[test]
fn gzip_da_member_giai_nen_du() {
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    let mut gz = Vec::new();
    for part in [b"PART1-".as_slice(), b"PART2".as_slice()] {
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(part).unwrap();
        gz.extend_from_slice(&enc.finish().unwrap());
    }
    let out = crate::header::giai_nen_than(&gz, Some("gzip")).unwrap();
    assert_eq!(out, b"PART1-PART2");
}

/// **ST-883**: mock NetHost cho retry HTTP/1.1 — POST không được gửi lại, GET không retry
/// khi đã nhận một phần phản hồi; kết nối idle chết hẳn (0 byte) vẫn retry cho GET.
#[test]
fn http_request_khong_retry_post_va_khong_retry_phan_hoi_do() {
    use std::collections::{BTreeMap, VecDeque};

    struct MockNet {
        connect_count: usize,
        write_count: usize,
        pooled: Option<String>,
        partial_on_reuse: bool,
        reads: BTreeMap<String, VecDeque<Result<Vec<u8>, String>>>,
    }
    impl MockNet {
        fn moi(partial_on_reuse: bool) -> Self {
            Self {
                connect_count: 0,
                write_count: 0,
                pooled: None,
                partial_on_reuse,
                reads: BTreeMap::new(),
            }
        }
    }
    impl vis_core::host::NetHost for MockNet {
        fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn connect_http(
            &mut self,
            _: &str,
            _: bool,
            cho_phep_pool: bool,
            _: u64,
        ) -> Result<(String, bool), String> {
            self.connect_count += 1;
            if cho_phep_pool {
                if let Some(t) = self.pooled.take() {
                    if self.partial_on_reuse {
                        self.reads.entry(t.clone()).or_default().push_back(Ok(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: keep-alive\r\n\r\nok"
                                .to_vec(),
                        ));
                    }
                    return Ok((t, true));
                }
            }
            let t = format!("t{}", self.connect_count);
            let resp = if self.connect_count == 1 {
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok".to_vec()
            } else {
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec()
            };
            self.reads.entry(t.clone()).or_default().push_back(Ok(resp));
            Ok((t, false))
        }
        fn tra_http(&mut self, tay: &str, giu_lai: bool) -> Result<(), String> {
            if giu_lai {
                self.pooled = Some(tay.to_string());
            } else {
                self.reads.remove(tay);
            }
            Ok(())
        }
        fn listen(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn local_addr(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn read(&mut self, tay: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
            let q = self.reads.get_mut(tay).ok_or("no handle")?;
            Ok(q.pop_front().and_then(Result::ok).unwrap_or_default())
        }
        fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
            self.write_count += 1;
            Ok(())
        }
        fn close(&mut self, _: &str) -> Result<(), String> {
            Ok(())
        }
    }

    // POST + phản hồi dở: request 1 thành công; request 2 nhận dở rồi EOF ⇒ KHÔNG retry.
    let mut net = MockNet::moi(true);
    assert_eq!(
        crate::http_request(
            &mut net,
            "POST",
            "http://127.0.0.1:1/x",
            &[],
            "PAYLOAD",
            2000
        )
        .unwrap()
        .body,
        "ok"
    );
    assert!(crate::http_request(
        &mut net,
        "POST",
        "http://127.0.0.1:1/x",
        &[],
        "PAYLOAD",
        2000
    )
    .is_err());
    assert_eq!(net.connect_count, 2, "POST dở không mở kết nối thứ 3");
    assert_eq!(net.write_count, 2, "POST dở không gửi lại");

    // GET + phản hồi dở: cũng không retry vì đã có byte phản hồi.
    let mut net = MockNet::moi(true);
    assert_eq!(
        crate::http_get(&mut net, "http://127.0.0.1:1/x", 2000).unwrap(),
        "ok"
    );
    assert!(crate::http_get(&mut net, "http://127.0.0.1:1/x", 2000).is_err());
    assert_eq!(net.connect_count, 2, "GET dở không retry");
    assert_eq!(net.write_count, 2);

    // GET + kết nối idle chết hẳn (0 byte): retry một lần và thành công.
    let mut net = MockNet::moi(false);
    assert_eq!(
        crate::http_get(&mut net, "http://127.0.0.1:1/x", 2000).unwrap(),
        "ok"
    );
    assert_eq!(
        crate::http_get(&mut net, "http://127.0.0.1:1/x", 2000).unwrap(),
        "ok"
    );
    assert_eq!(net.connect_count, 3, "GET stale retry đúng một lần");
    assert_eq!(net.write_count, 3);

    // POST + kết nối idle chết hẳn (0 byte): KHÔNG retry vì không idempotent.
    let mut net = MockNet::moi(false);
    assert_eq!(
        crate::http_request(
            &mut net,
            "POST",
            "http://127.0.0.1:1/x",
            &[],
            "PAYLOAD",
            2000
        )
        .unwrap()
        .body,
        "ok"
    );
    assert!(crate::http_request(
        &mut net,
        "POST",
        "http://127.0.0.1:1/x",
        &[],
        "PAYLOAD",
        2000
    )
    .is_err());
    assert_eq!(net.connect_count, 2, "POST stale không retry");
    assert_eq!(net.write_count, 2);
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

/// **ST-953 (H4)** — client sync coi 304/204 là không-thân: trả ngay, không chờ CL.
#[test]
fn st953_h4_sync_khong_than_304_204() {
    use std::collections::VecDeque;
    struct Mock {
        reads: VecDeque<Vec<u8>>,
        tra_giu: Option<bool>,
    }
    impl vis_core::host::NetHost for Mock {
        fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn connect_http(
            &mut self,
            _: &str,
            _: bool,
            _: bool,
            _: u64,
        ) -> Result<(String, bool), String> {
            Ok(("t1".into(), false))
        }
        fn tra_http(&mut self, _: &str, giu_lai: bool) -> Result<(), String> {
            self.tra_giu = Some(giu_lai);
            Ok(())
        }
        fn listen(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn local_addr(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn read(&mut self, _: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
            Ok(self.reads.pop_front().unwrap_or_default())
        }
        fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
            Ok(())
        }
        fn close(&mut self, _: &str) -> Result<(), String> {
            Ok(())
        }
    }
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 304 Not Modified\r\nContent-Length: 4\r\nConnection: keep-alive\r\n\r\n"
                .to_vec(),
        ]),
        tra_giu: None,
    };
    let r = crate::http_get_bytes(&mut m, "http://127.0.0.1:1/x", &[], 1000).unwrap();
    assert_eq!(r.status, 304);
    assert!(r.body.is_empty());
    assert_eq!(m.tra_giu, Some(true), "304 không thân sạch ⇒ tái dùng được");
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 204 No Content\r\nContent-Length: 4\r\nConnection: keep-alive\r\n\r\nrak!"
                .to_vec(),
        ]),
        tra_giu: None,
    };
    let r = crate::http_get_bytes(&mut m, "http://127.0.0.1:1/x", &[], 1000).unwrap();
    assert_eq!(r.status, 204);
    assert!(r.body.is_empty());
    assert_eq!(
        m.tra_giu,
        Some(false),
        "có byte lậu sau header ⇒ không tái dùng"
    );
}

/// **ST-984** — sync `http_request("HEAD")` coi đáp HEAD không có thân (dù `Content-Length`
/// đúng bằng độ dài thân GET) thay vì chờ đủ CL rồi báo lỗi/treo.
#[test]
fn st984_sync_request_head_khong_doi_than() {
    use std::collections::VecDeque;
    struct Mock {
        reads: VecDeque<Vec<u8>>,
        tra_giu: Option<bool>,
        da_ghi: Vec<u8>,
    }
    impl vis_core::host::NetHost for Mock {
        fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn connect_http(
            &mut self,
            _: &str,
            _: bool,
            _: bool,
            _: u64,
        ) -> Result<(String, bool), String> {
            Ok(("t1".into(), false))
        }
        fn tra_http(&mut self, _: &str, giu_lai: bool) -> Result<(), String> {
            self.tra_giu = Some(giu_lai);
            Ok(())
        }
        fn listen(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn local_addr(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn read(&mut self, _: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
            Ok(self.reads.pop_front().unwrap_or_default())
        }
        fn write(&mut self, _: &str, w: &[u8]) -> Result<(), String> {
            self.da_ghi.extend_from_slice(w);
            Ok(())
        }
        fn close(&mut self, _: &str) -> Result<(), String> {
            Ok(())
        }
    }
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: keep-alive\r\n\r\n".to_vec(),
        ]),
        tra_giu: None,
        da_ghi: Vec::new(),
    };
    let r = crate::http_request(&mut m, "head", "http://127.0.0.1:1/x", &[], "", 1000).unwrap();
    assert_eq!(r.status, 200);
    assert!(r.body.is_empty(), "HEAD không có thân");
    assert_eq!(m.tra_giu, Some(true), "HEAD sạch ⇒ tái dùng được");
    let req = String::from_utf8_lossy(&m.da_ghi).to_string();
    assert!(req.starts_with("HEAD /x HTTP/1.1\r\n"), "{req}");
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: keep-alive\r\n\r\nrak".to_vec(),
        ]),
        tra_giu: None,
        da_ghi: Vec::new(),
    };
    let r = crate::http_request(&mut m, "HEAD", "http://127.0.0.1:1/x", &[], "", 1000).unwrap();
    assert_eq!(r.status, 200);
    assert!(r.body.is_empty());
    assert_eq!(
        m.tra_giu,
        Some(false),
        "byte lậu sau header ⇒ không tái dùng"
    );
    // CL > trần 8 MiB trên HEAD vẫn hợp lệ (không có thân để đọc).
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 200 OK\r\nContent-Length: 8388609\r\nConnection: close\r\n\r\n".to_vec(),
        ]),
        tra_giu: None,
        da_ghi: Vec::new(),
    };
    let r = crate::http_request(&mut m, "HEAD", "http://127.0.0.1:1/x", &[], "", 1000).unwrap();
    assert_eq!(r.status, 200);
    assert!(r.body.is_empty());
    assert_eq!(
        r.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
            .map(|(_, v)| v.as_str()),
        Some("8388609")
    );
}

/// **ST-997** — `noi_location` hiểu network-path `//host` và scheme hoa/thường, vẫn chặn hạ cấp.
#[test]
fn st997_location_network_path_va_scheme_hoa() {
    let http = tach_url("http://127.0.0.1:1/a").unwrap();
    assert_eq!(
        noi_location(&http, "//127.0.0.1:2/x/../y?q=1").unwrap(),
        Some("http://127.0.0.1:2/y?q=1".to_string())
    );
    assert_eq!(
        noi_location(&http, "//127.0.0.1:2").unwrap(),
        Some("http://127.0.0.1:2/".to_string())
    );
    assert_eq!(
        noi_location(&http, "//127.0.0.1:2/x#frag").unwrap(),
        Some("http://127.0.0.1:2/x".to_string())
    );
    let https = tach_url("https://127.0.0.1:1/a").unwrap();
    assert_eq!(
        noi_location(&https, "//example.com/x").unwrap(),
        Some("https://example.com/x".to_string())
    );
    assert!(noi_location(&http, "//example.com/x").is_err());
    assert_eq!(
        noi_location(&http, "HTTP://127.0.0.1:2/x").unwrap(),
        Some("http://127.0.0.1:2/x".to_string())
    );
    assert_eq!(
        noi_location(&http, "HtTpS://example.com/x").unwrap(),
        Some("https://example.com/x".to_string())
    );
    for loc in ["HTTP://127.0.0.1:2/x", "Http://127.0.0.1:2/x"] {
        assert!(
            noi_location(&https, loc)
                .unwrap_err()
                .contains("HTTPS → HTTP"),
            "{loc}"
        );
    }
}

/// **ST-997** — sync `http_get` theo redirect `//host` và scheme hoa, nhưng 304 có Location
/// vẫn không phải redirect (Err HTTP 304, chỉ một lần kết nối).
#[test]
fn st997_sync_redirect_network_path_va_304() {
    use std::collections::VecDeque;
    struct Mock {
        reads: VecDeque<Vec<u8>>,
        connects: Vec<String>,
        writes: Vec<String>,
    }
    impl vis_core::host::NetHost for Mock {
        fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn connect_http(
            &mut self,
            dia_chi: &str,
            _: bool,
            _: bool,
            _: u64,
        ) -> Result<(String, bool), String> {
            self.connects.push(dia_chi.to_string());
            Ok((format!("t{}", self.connects.len()), false))
        }
        fn tra_http(&mut self, _: &str, _: bool) -> Result<(), String> {
            Ok(())
        }
        fn listen(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn local_addr(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn read(&mut self, _: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
            Ok(self.reads.pop_front().unwrap_or_default())
        }
        fn write(&mut self, tay: &str, w: &[u8]) -> Result<(), String> {
            self.writes
                .push(format!("{tay}:{}", String::from_utf8_lossy(w)));
            Ok(())
        }
        fn close(&mut self, _: &str) -> Result<(), String> {
            Ok(())
        }
    }
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 302 Found\r\nLocation: //127.0.0.1:9/dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec(),
        ]),
        connects: Vec::new(),
        writes: Vec::new(),
    };
    assert_eq!(
        crate::http_get(&mut m, "http://127.0.0.1:1/a", 2000).unwrap(),
        "ok"
    );
    assert_eq!(
        m.connects,
        vec!["127.0.0.1:1".to_string(), "127.0.0.1:9".to_string()]
    );
    assert!(m.writes[1].contains("GET /dich HTTP/1.1"), "{:?}", m.writes);
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 302 Found\r\nLocation: HTTP://127.0.0.1:9/hoa\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec(),
        ]),
        connects: Vec::new(),
        writes: Vec::new(),
    };
    assert_eq!(
        crate::http_get(&mut m, "http://127.0.0.1:1/a", 2000).unwrap(),
        "ok"
    );
    assert_eq!(
        m.connects,
        vec!["127.0.0.1:1".to_string(), "127.0.0.1:9".to_string()]
    );
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 304 Not Modified\r\nLocation: /dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        ]),
        connects: Vec::new(),
        writes: Vec::new(),
    };
    let e = crate::http_get(&mut m, "http://127.0.0.1:1/a", 2000).unwrap_err();
    assert_eq!(e, "HTTP 304");
    assert_eq!(m.connects.len(), 1, "304 không được theo redirect");
}

/// **ST-999** — nhiều dòng `Transfer-Encoding`/`Connection` được gộp theo danh sách
/// (RFC 9110 §5.3): không dòng sau nào đè mất `chunked`/`close`.
#[test]
fn st999_header_trung_te_va_connection_gop() {
    let d = doc_header_day_du(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTransfer-Encoding: identity\r\n",
    )
    .unwrap();
    assert!(d.chunked);
    let d = doc_header_day_du(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: identity\r\nTransfer-Encoding: chunked\r\n",
    )
    .unwrap();
    assert!(d.chunked);
    let d = doc_header_day_du(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\nTransfer-Encoding: chunked\r\n",
    )
    .unwrap();
    assert!(d.chunked);
    assert!(
        doc_header_day_du(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTransfer-Encoding: identity\r\nContent-Length: 5\r\n",
        )
        .is_err(),
        "TE chunked ở dòng đầu + CL phải Err như một dòng gộp"
    );
    let d = doc_header_day_du(b"HTTP/1.1 200 OK\r\nX-A: 1\r\n").unwrap();
    assert!(!d.chunked);
    let d = doc_header_day_du(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip, chunked\r\n").unwrap();
    assert!(d.chunked);

    let d =
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nConnection: close\r\nConnection: keep-alive\r\n")
            .unwrap();
    assert!(!d.giu_ket_noi, "close ở dòng đầu không bị keep-alive rửa");
    let d =
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nConnection: keep-alive\r\nConnection: close\r\n")
            .unwrap();
    assert!(!d.giu_ket_noi);
    let d =
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nConnection: keep-alive\r\nConnection: upgrade\r\n")
            .unwrap();
    assert!(d.giu_ket_noi);
    // HTTP/1.0: close thắng keep-alive (RFC 9112 §9.3) và tương đương dạng gộp.
    let d1 =
        doc_header_day_du(b"HTTP/1.0 200 OK\r\nConnection: keep-alive\r\nConnection: close\r\n")
            .unwrap();
    let d2 = doc_header_day_du(b"HTTP/1.0 200 OK\r\nConnection: keep-alive, close\r\n").unwrap();
    assert_eq!(d1.giu_ket_noi, d2.giu_ket_noi);
    assert!(!d1.giu_ket_noi);

    let d = doc_header_day_du(
        b"HTTP/1.1 200 OK\r\nConnection: close\r\nConnection: keep-alive\r\nTransfer-Encoding: chunked\r\nTransfer-Encoding: identity\r\n",
    )
    .unwrap();
    assert_eq!(
        d.headers.iter().filter(|(k, _)| k == "connection").count(),
        2,
        "headers giữ đủ từng dòng theo thứ tự"
    );
    assert_eq!(
        d.headers
            .iter()
            .filter(|(k, _)| k == "transfer-encoding")
            .count(),
        2
    );
}

/// **ST-999** — sync nhận đúng thân chunked + không tái dùng kết nối khi TE/Connection trùng.
#[test]
fn st999_sync_te_trung_dong_dau_chunked() {
    use std::collections::VecDeque;
    struct Mock {
        reads: VecDeque<Vec<u8>>,
        tra_giu: Option<bool>,
    }
    impl vis_core::host::NetHost for Mock {
        fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn connect_http(
            &mut self,
            _: &str,
            _: bool,
            _: bool,
            _: u64,
        ) -> Result<(String, bool), String> {
            Ok(("t1".into(), false))
        }
        fn tra_http(&mut self, _: &str, giu_lai: bool) -> Result<(), String> {
            self.tra_giu = Some(giu_lai);
            Ok(())
        }
        fn listen(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn local_addr(&mut self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }
        fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("unused".into())
        }
        fn read(&mut self, _: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
            Ok(self.reads.pop_front().unwrap_or_default())
        }
        fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
            Ok(())
        }
        fn close(&mut self, _: &str) -> Result<(), String> {
            Ok(())
        }
    }
    let mut m = Mock {
        reads: VecDeque::from([
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTransfer-Encoding: identity\r\nConnection: close\r\nConnection: keep-alive\r\n\r\n2\r\nok\r\n0\r\n\r\n".to_vec(),
        ]),
        tra_giu: None,
    };
    assert_eq!(
        crate::http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap(),
        "ok"
    );
    assert_eq!(
        m.tra_giu,
        Some(false),
        "Connection close ở dòng đầu + keep-alive dòng sau ⇒ không tái dùng"
    );
}

/// **ST-1004** (RFC 9112 §5/§5.2, đối xứng ST-996 server) — client từ chối BWS trước
/// `:` và obs-fold ở response; OWS sau `:` vẫn hợp lệ.
#[test]
fn st1004_client_tu_choi_bws_va_obs_fold() {
    for bad in [
        b"HTTP/1.1 200 OK\r\nContent-Length : 5".as_slice(),
        b"HTTP/1.1 200 OK\r\nContent-Length\t: 5".as_slice(),
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding : chunked".as_slice(),
        b"HTTP/1.1 200 OK\r\nX-A : 1".as_slice(),
    ] {
        assert!(
            doc_header_day_du(bad).is_err(),
            "BWS phải bị từ chối: {bad:?}"
        );
    }
    for bad in [
        b"HTTP/1.1 200 OK\r\nX-A: 1\r\n folded".as_slice(),
        b"HTTP/1.1 200 OK\r\nX-A: 1\r\n\t2".as_slice(),
        b"HTTP/1.1 200 OK\r\nX-A: 1\r\n Content-Length: 999".as_slice(),
        b"HTTP/1.1 200 OK\r\n X-A: 1".as_slice(),
    ] {
        assert!(
            doc_header_day_du(bad).is_err(),
            "obs-fold phải bị từ chối: {bad:?}"
        );
    }
    let d = doc_header_day_du(b"HTTP/1.1 200 OK\r\nX-A:\t1\r\nX-B:  2\r\nX-D:\r\n").unwrap();
    assert_eq!(d.headers[0], ("x-a".into(), "1".into()));
    let d = doc_header_day_du(b"HTTP/1.1 200 OK\r\nContent-Length:\t5").unwrap();
    assert_eq!(d.cl, Some(5));
}
