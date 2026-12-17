// SPDX-License-Identifier: MIT OR Apache-2.0
//! Unit tests của `server.rs` (tách khỏi `server.rs` để giữ R1 ≤1000 khi thêm test ST-972).

use super::*;

fn dau(s: &str) -> Result<DauYeuCau, Loi> {
    doc_dau(s.as_bytes())
}

#[test]
fn doc_yeu_cau_co_ban_va_query_giai_ma() {
    let d = dau("GET /a%20b?x=1&y=hai+ba&z=%E2%9C%93 HTTP/1.1\r\nHost: x\r\nX-A: 1\r\nx-a: 2\r\n")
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
    // **ST-1272**: absolute-form thiếu authority/fragment; dòng request dư space/tab/target CTL.
    assert_eq!(
        dau("GET http:///x HTTP/1.1\r\nHost: x\r\n").unwrap_err().0,
        400
    );
    assert_eq!(
        dau("GET http://?q=1 HTTP/1.1\r\nHost: x\r\n")
            .unwrap_err()
            .0,
        400
    );
    assert_eq!(
        dau("GET http://host/x#frag HTTP/1.1\r\nHost: x\r\n")
            .unwrap_err()
            .0,
        400
    );
    assert_eq!(
        dau("GET /#frag HTTP/1.1\r\nHost: x\r\n").unwrap_err().0,
        400
    );
    assert_eq!(dau(" GET / HTTP/1.1\r\nHost: x\r\n").unwrap_err().0, 400);
    assert_eq!(dau("GET  / HTTP/1.1\r\nHost: x\r\n").unwrap_err().0, 400);
    assert_eq!(dau("GET /\t HTTP/1.1\r\nHost: x\r\n").unwrap_err().0, 400);
    let nb = "GET / HTTP/1.1\r\nHost: x\r\n\u{00a0}X: 1\r\n";
    assert_eq!(dau(nb).unwrap_err().0, 400);
    let nb2 = "GET / HTTP/1.1\r\nHost: x\r\nContent-Length:\u{00a0}5\r\n";
    assert_eq!(dau(nb2).unwrap_err().0, 400);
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
    assert!(dau("GET / HTTP/1.1\r\nHost: x\r\nX-A:\t1\r\nX-B:  2\r\nX-C:3\r\nX-D:\r\n").is_ok());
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
    for te in [
        "gzip, chunked",
        "chunked, chunked",
        "gzip",
        "chunked;ext=1",
        "chunked,",
        ", chunked",
    ] {
        let r = dau(&format!(
            "POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: {te}\r\n"
        ));
        assert_eq!(r.unwrap_err().0, 501, "{te}");
    }
    // CL + TE ⇒ 400; CL âm ⇒ 400 (gộp một dòng để giữ R1 ≤1000).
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
    for st in [101u16, 103] {
        let d = String::from_utf8_lossy(&dung_dap_co_than(st, &[], "", false, true)).into_owned();
        assert!(d.contains("Connection: close\r\n"), "{st}: {d}");
    }
    let d204g = String::from_utf8_lossy(&dung_dap_co_than(204, &[], "x", false, true)).into_owned();
    assert!(
        d204g.contains("Content-Length: 0\r\n") && d204g.contains("Connection: keep-alive\r\n"),
        "{d204g}"
    );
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
        !dau("POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n")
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
