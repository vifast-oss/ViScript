// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — test HTTP client nhóm `header` tách cơ cấu từ `tests.rs`.

use crate::{doc_header, doc_header_day_du, ghep_chunked};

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
    // **ST-1272**: CTL trong value trailer (trừ HTAB) ⇒ Err như server.
    assert!(ghep_chunked(b"0\r\nX: a\x01b\r\n\r\n").is_err());
    assert!(ghep_chunked(b"0\r\nX: a\x7fb\r\n\r\n").is_err());
    assert!(ghep_chunked(b"0\r\nX: a\tb\r\n\r\n").is_ok());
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
    // **ST-1272**: NBSP/Unicode whitespace không được cắt như OWS (chỉ SP/HTAB).
    for bad in [
        "HTTP/1.1 200 OK\r\n\u{00a0}Content-Length: 5".as_bytes(),
        "HTTP/1.1 200 OK\r\nContent-Length:\u{00a0}5".as_bytes(),
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\u{00a0}".as_bytes(),
    ] {
        assert!(
            doc_header_day_du(bad).is_err(),
            "NBSP phải bị từ chối: {bad:?}"
        );
    }
}
