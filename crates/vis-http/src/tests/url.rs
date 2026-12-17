// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — test HTTP client nhóm `url` tách cơ cấu từ `tests.rs`.

use crate::{chuan_hoa_target, noi_location, tach_url, GiaoThuc};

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
