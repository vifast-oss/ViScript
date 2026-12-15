// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{decode_chunked, doc_toan_bo, parse_http_response, parse_json};
use std::io::{self, Read};
use std::time::{Duration, Instant};

struct Cham;
impl Read for Cham {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        std::thread::sleep(Duration::from_millis(2));
        if buf.is_empty() {
            return Ok(0);
        }
        buf[0] = b'x';
        Ok(1)
    }
}

#[test]
fn doc_toan_bo_chan_deadline_tong() {
    let han = Instant::now() + Duration::from_millis(15);
    let e = doc_toan_bo(&mut Cham, 1_000_000, han).unwrap_err();
    assert!(e.contains("hạn"), "{e}");
}

#[test]
fn st890_json_surrogate_hop_le_va_loi() {
    for bad in [
        "\"\\uD800\\u0041\"",
        "\"\\uD800\"",
        "\"\\uDC00\"",
        "\"\\uD800\\uD800\"",
        "\"\\uD800\\u12\"",
        "\"\\uD800\\u123\"",
    ] {
        let e = parse_json(bad).unwrap_err();
        assert!(e.contains("surrogate") || e.contains("\\u"), "{bad}: {e}");
    }
    assert!(parse_json("\"\\uD83D\\uDE00\"").is_ok());
    assert!(parse_json("\"\\u0041\\uDFFF\"").is_err());
}

#[test]
fn st890_http_chunked_va_json_fuzz_khong_panic() {
    let mut s: u64 = 0x1234_5678_9ABC_DEF0;
    let corpus = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";
    let chunk = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\n\r\n";
    for ca in 0..1200u32 {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let mut v = if ca % 2 == 0 {
            corpus.as_bytes().to_vec()
        } else {
            chunk.as_bytes().to_vec()
        };
        let i = (s as usize) % v.len();
        v[i] = b"0123456789abcdef\r\n :"[((s >> 8) as usize) % 20];
        let r = std::panic::catch_unwind(|| {
            let _ = parse_http_response(&v, 1024);
            let _ = decode_chunked(&v, 64);
        });
        assert!(r.is_ok(), "panic ca={ca}");
        let mut j = b"{\"a\":[1,true,null,\"\\uD83D\\uDE00\"]}".to_vec();
        let k = (s as usize) % j.len();
        j[k] = b"{}\"\\u01[]:,"[(s as usize) % 11];
        let text = String::from_utf8_lossy(&j).to_string();
        let r = std::panic::catch_unwind(|| {
            let _ = parse_json(&text);
        });
        assert!(r.is_ok(), "panic json ca={ca}");
    }
}
#[test]
fn st1028_ket_noi_co_han_va_parser_chat() {
    use super::{ket_noi_co_han, parse_http_response as p};
    let e = ket_noi_co_han("127.0.0.1:1").unwrap_err();
    assert!(e.contains("không kết nối"), "{e}");
    for bad in [
        b"HTTP/1.1 99 X\r\n\r\n".as_slice(),
        b"HTTP/1.1 0200 X\r\n\r\n",
        b"HTTP/1.1 +200 X\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nRac\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nBad Name: x\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nX : y\r\n\r\n",
        b"HTTP/1.1 200 OK\r\n X: y\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nContent-Length: +5\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\nhello",
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 5\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nLocation: /a\r\nLocation: /b\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabcXX0\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n+3\r\nabc\r\n0\r\n\r\n",
    ] {
        assert!(p(bad, 1024).is_err(), "phải Err: {bad:?}");
    }
    assert_eq!(
        p(b"HTTP/1.1 200 OK\r\nContent-Length: 05\r\n\r\nhello", 1024)
            .unwrap()
            .body,
        b"hello"
    );
    assert_eq!(
        p(
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello",
            1024
        )
        .unwrap()
        .body,
        b"hello"
    );
    assert_eq!(p(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\n\r\n", 1024).unwrap().body, b"abc");
    for bad in ["http://user@127.0.0.1/x", "http://127.0.0.1:abc/x"] {
        assert!(super::parse_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn st1036_chunk_size_khong_tran_so_hoc() {
    // Chunk size usize::MAX sau chunk hợp lệ không được panic.
    let raw =
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1\r\na\r\nffffffffffffffff\r\n";
    assert!(parse_http_response(raw, 64).is_err());
    let raw2 =
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1\r\na\r\nfffffffffffffffe\r\n";
    assert!(parse_http_response(raw2, 64).is_err());
}

#[test]
fn st1040_url_scheme_hoa_thuong_va_protocol_relative() {
    let u = super::parse_url("HTTPS://Example.COM:8443/a?b=1").unwrap();
    assert_eq!(u.scheme, "https");
    assert_eq!(u.host, "Example.COM");
    assert_eq!(u.port, 8443);
    assert_eq!(
        super::giai_url("https://a.example/x/y", "//b.example/z")
            .unwrap()
            .unwrap(),
        "https://b.example/z"
    );
    assert_eq!(
        super::giai_url("https://a.example/x/y", "HTTPS://C.example/q")
            .unwrap()
            .unwrap(),
        "HTTPS://C.example/q"
    );
    assert!(
        super::kiem_redirect_khong_ha_cap("HTTPS://a.example/x", "http://a.example/y").is_err()
    );
}

#[test]
fn st1094_giai_url_query_fragment_rong() {
    let base = "https://a.example/x/y?old=1";
    assert_eq!(
        super::giai_url(base, "?new=2").unwrap().as_deref(),
        Some("https://a.example/x/y?new=2")
    );
    assert_eq!(super::giai_url(base, "#frag").unwrap(), None);
    assert_eq!(super::giai_url(base, "").unwrap(), None);
    assert_eq!(
        super::giai_url(base, "z").unwrap().as_deref(),
        Some("https://a.example/x/z")
    );
    assert_eq!(
        super::giai_url(base, "z#frag").unwrap().as_deref(),
        Some("https://a.example/x/z")
    );
}

#[test]
fn st1104_json_number_chuan_va_ky_tu_dieu_khien() {
    for bad in [
        "01", "00", "-01", "1.", "1.e5", "1e999", "-1e999", ".5", "+1",
    ] {
        assert!(parse_json(bad).is_err(), "phải từ chối số `{bad}`");
    }
    for good in ["0", "-0", "1", "1.5", "1e3", "-12.5e-2"] {
        assert!(parse_json(good).is_ok(), "phải nhận số `{good}`");
    }
    assert!(
        parse_json("\"a\nb\"").is_err(),
        "control thô trong string phải Err"
    );
    assert!(parse_json("\"a\\nb\"").is_ok());
}

#[test]
fn st1166_parse_http_response_tu_choi_ctl_giu_htab() {
    for bad in [
        b"HTTP/1.1 200 OK\r\nX-A: a\x01b\r\nContent-Length: 0\r\n\r\n".as_slice(),
        b"HTTP/1.1 200 OK\r\nX-A: a\x7fb\r\nContent-Length: 0\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nX-A: a\x0bb\r\nContent-Length: 0\r\n\r\n",
    ] {
        assert!(parse_http_response(bad, 1024).is_err(), "{bad:?}");
    }
    assert!(parse_http_response(
        b"HTTP/1.1 200 OK\r\nX-A: a\tb\r\nContent-Length: 0\r\n\r\n",
        1024
    )
    .is_ok());
}

#[test]
fn st1159_url_fragment_ctl_va_json_unicode_plus() {
    let u = super::parse_url("https://example.com/base#frag").unwrap();
    assert_eq!(u.path_q, "/base");
    let u = super::parse_url("https://example.com?x=1#frag").unwrap();
    assert_eq!(u.path_q, "/?x=1");
    let u = super::parse_url("https://example.com#frag/x").unwrap();
    assert_eq!((u.host.as_str(), u.path_q.as_str()), ("example.com", "/"));
    for bad in [
        "https://example.com/a\x01b",
        "https://example.com/a\x7fb",
        "https://example.com/a\x0bb",
    ] {
        assert!(super::parse_url(bad).is_err(), "{bad:?}");
    }
    assert!(parse_json("\"\\u+041\"").is_err());
    assert!(parse_json("\"\\u0041\"").is_ok());
}

#[test]
fn st1111_parse_url_tu_choi_ipv6_tran_va_thieu_ngoac() {
    let ok = super::parse_url("http://[::1]:8080/x").unwrap();
    assert_eq!(ok.host, "[::1]");
    assert_eq!(ok.port, 8080);
    let ok2 = super::parse_url("https://[2001:db8::1]/").unwrap();
    assert_eq!(ok2.host, "[2001:db8::1]");
    assert_eq!(ok2.port, 443);
    for bad in [
        "http://::1/x",
        "http://::1:8080/x",
        "https://2001:db8::1/x",
        "http://[::1/x",
        "http://[::1:8080/x",
    ] {
        let e = match super::parse_url(bad) {
            Ok(_) => panic!("{bad}: phải Err"),
            Err(e) => e,
        };
        assert!(
            e.contains("bọc `[]`") || e.contains("thiếu `]`"),
            "{bad}: {e}"
        );
    }
    for bad in ["http://foo]bar/x", "https://foo[bar/x", "https://a]b:443/"] {
        assert!(super::parse_url(bad).is_err(), "{bad}");
    }
    let u = super::parse_url("http://127.0.0.1:8080/x").unwrap();
    assert_eq!((u.host.as_str(), u.port), ("127.0.0.1", 8080));
    let q = super::parse_url("https://example.com?x=1").unwrap();
    assert_eq!(
        (q.host.as_str(), q.path_q.as_str()),
        ("example.com", "/?x=1")
    );
}
