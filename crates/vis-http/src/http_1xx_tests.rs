// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-998** — test đáp tạm 1xx (100/103) bị bỏ qua để đọc đáp cuối ở client sync/HEAD;
//! giữ nguyên 101, 204, 304, redirect, HEAD và trần số đáp tạm.

use crate::{http_get, http_get_bytes, http_head, http_request};
use std::collections::VecDeque;
use vis_core::host::NetHost;

struct Mock {
    reads: VecDeque<Vec<u8>>,
    connects: Vec<String>,
    tra_giu: Option<bool>,
    writes: Vec<Vec<u8>>,
}

impl Mock {
    fn moi(reads: Vec<Vec<u8>>) -> Self {
        Self {
            reads: VecDeque::from(reads),
            connects: Vec::new(),
            tra_giu: None,
            writes: Vec::new(),
        }
    }
}

impl NetHost for Mock {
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
    fn write(&mut self, tay: &str, w: &[u8]) -> Result<(), String> {
        self.writes.push(
            format!("{tay}:")
                .into_bytes()
                .into_iter()
                .chain(w.iter().copied())
                .collect(),
        );
        Ok(())
    }
    fn close(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
}

fn chuoi_103(n: usize) -> String {
    "HTTP/1.1 103 Early Hints\r\nLink: </x>; rel=preload\r\n\r\n".repeat(n)
}

#[test]
fn st998_sync_1xx_bo_qua_doc_dap_cuoi() {
    // Một lần đọc chứa cả 103 lẫn 200 (đáp cuối cùng buffer) ⇒ không đọc thừa.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\nLink: </x>; rel=preload\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok".to_vec(),
    ]);
    assert_eq!(
        http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap(),
        "ok"
    );
    assert_eq!(m.tra_giu, Some(true), "theo Connection của đáp cuối");

    // 100 Continue + 201 qua POST có thân.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 201 Created\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello".to_vec(),
    ]);
    let r = http_request(&mut m, "POST", "http://127.0.0.1:1/x", &[], "abc", 1000).unwrap();
    assert_eq!((r.status, r.body.as_str()), (201, "hello"));

    // Đáp tạm bị cắt lát giữa header, đáp cuối tới ở lần đọc sau.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\nLi".to_vec(),
        b"nk: </x>\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
            .to_vec(),
    ]);
    assert_eq!(
        http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap(),
        "ok"
    );

    // HEAD: chỉ thấy header 200 cuối, không thấy header đáp tạm.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\nX-Tam: 1\r\n\r\nHTTP/1.1 200 OK\r\nX-Cuoi: 2\r\nContent-Length: 9\r\nConnection: keep-alive\r\n\r\n".to_vec(),
    ]);
    let (status, headers) = http_head(&mut m, "http://127.0.0.1:1/x", 1000).unwrap();
    assert_eq!(status, 200);
    assert!(headers.iter().any(|(k, v)| k == "x-cuoi" && v == "2"));
    assert!(!headers.iter().any(|(k, _)| k == "x-tam"));

    // http.request("HEAD") sau 103: thân rỗng, status cuối.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\n".to_vec(),
    ]);
    let r = http_request(&mut m, "HEAD", "http://127.0.0.1:1/x", &[], "", 1000).unwrap();
    assert_eq!(r.status, 200);
    assert!(r.body.is_empty());

    // 103 + 200 chunked: tọa độ thân tính lại sau khi rút đáp tạm.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\n\r\nHTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nabc\r\n0\r\n\r\n".to_vec(),
    ]);
    assert_eq!(
        http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap(),
        "abc"
    );
}

#[test]
fn st998_sync_1xx_bien_va_dap_cuoi_khong_than() {
    // 101 là đáp cuối, không bị bỏ qua.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\n\r\n".to_vec(),
    ]);
    let e = http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap_err();
    assert_eq!(e, "HTTP 101");
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\n\r\n".to_vec(),
    ]);
    let (status, _) = http_head(&mut m, "http://127.0.0.1:1/x", 1000).unwrap();
    assert_eq!(status, 101);

    // 103 + 304 có Location: http.get ⇒ Err HTTP 304, không theo redirect, một kết nối.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\n\r\nHTTP/1.1 304 Not Modified\r\nLocation: /dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    ]);
    let e = http_get(&mut m, "http://127.0.0.1:1/a", 1000).unwrap_err();
    assert_eq!(e, "HTTP 304");
    assert_eq!(m.connects.len(), 1);
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\n\r\nHTTP/1.1 304 Not Modified\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    ]);
    let r = http_get_bytes(&mut m, "http://127.0.0.1:1/a", &[], 1000).unwrap();
    assert_eq!(r.status, 304);

    // Trần 8 đáp tạm: 8 ⇒ Ok, 9 ⇒ Err "đáp tạm".
    let mut m = Mock::moi(vec![format!(
        "{}HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
        chuoi_103(8)
    )
    .into_bytes()]);
    assert_eq!(
        http_get(&mut m, "http://127.0.0.1:1/x", 2000).unwrap(),
        "ok"
    );
    let mut m = Mock::moi(vec![format!(
        "{}HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
        chuoi_103(9)
    )
    .into_bytes()]);
    let e = http_get(&mut m, "http://127.0.0.1:1/x", 2000).unwrap_err();
    assert!(e.contains("đáp tạm"), "{e}");

    // Chỉ 103 rồi EOF ⇒ Err không đủ header.
    let mut m = Mock::moi(vec![b"HTTP/1.1 103 Early Hints\r\n\r\n".to_vec()]);
    let e = http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap_err();
    assert!(e.contains("không đủ header"), "{e}");

    // 103 + 302 redirect ⇒ theo đáp cuối như bình thường.
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 103 Early Hints\r\n\r\nHTTP/1.1 302 Found\r\nLocation: /dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec(),
    ]);
    assert_eq!(
        http_get(&mut m, "http://127.0.0.1:1/a", 2000).unwrap(),
        "ok"
    );
    assert_eq!(m.connects.len(), 2);
    let req2 = String::from_utf8_lossy(&m.writes[1]);
    assert!(req2.contains("GET /dich HTTP/1.1"), "{req2}");
}

/// **ST-1006** (RFC 9112 §6.1/§6.3/§9.3) — TE+CL mọi dạng reject; HTTP/1.0 `close` thắng
/// `keep-alive`; version lạ đóng; HTTP/1.0 có TE đóng sau xử lý; CE lặp khác giá trị reject.
#[test]
fn st1006_header_te_cl_va_keep_alive_theo_rfc9112() {
    use crate::doc_header_day_du;
    // TE không-chunked + CL: trước đây Ok đọc theo CL, nay Err như chunked+CL
    for bad in [
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\nContent-Length: 5".as_slice(),
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: identity\r\nContent-Length: 5".as_slice(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nTransfer-Encoding: br".as_slice(),
    ] {
        assert!(doc_header_day_du(bad).is_err(), "TE+CL phải Err: {bad:?}");
    }
    // TE không CL vẫn qua (chunked cuối / không chunked giữ nguyên hành vi cũ ở lát này)
    assert!(doc_header_day_du(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked").is_ok());
    // HTTP/1.0: close thắng keep-alive (cả dạng hai dòng lẫn một dòng gộp)
    for ok_hdr in [
        b"HTTP/1.0 200 OK\r\nConnection: keep-alive, close".as_slice(),
        b"HTTP/1.0 200 OK\r\nConnection: keep-alive\r\nConnection: close".as_slice(),
    ] {
        assert!(
            !doc_header_day_du(ok_hdr).unwrap().giu_ket_noi,
            "close phải thắng: {ok_hdr:?}"
        );
    }
    // HTTP/1.0 keep-alive thuần vẫn giữ; version lạ đóng dù có keep-alive
    assert!(
        doc_header_day_du(b"HTTP/1.0 200 OK\r\nConnection: keep-alive")
            .unwrap()
            .giu_ket_noi
    );
    assert!(
        !doc_header_day_du(b"FOO/9.9 200 OK\r\nConnection: keep-alive")
            .unwrap()
            .giu_ket_noi
    );
    // HTTP/1.0 + TE chunked: xử lý được nhưng không tái dùng kết nối
    let d = doc_header_day_du(
        b"HTTP/1.0 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: keep-alive",
    )
    .unwrap();
    assert!(d.chunked && !d.giu_ket_noi);
    // CE lặp khác giá trị ⇒ Err (khuôn CL lặp khác); lặp cùng giá trị vẫn qua
    assert!(doc_header_day_du(
        b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Encoding: identity"
    )
    .is_err());
    assert!(doc_header_day_du(
        b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Encoding: gzip"
    )
    .is_ok());
    // Tích hợp: 1.0 keep-alive+close ⇒ tra_http(false) dù thân đọc đủ
    let mut m = Mock::moi(vec![
        b"HTTP/1.0 200 OK\r\nConnection: keep-alive, close\r\nContent-Length: 2\r\n\r\nok".to_vec(),
    ]);
    assert_eq!(
        http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap(),
        "ok"
    );
    assert_eq!(m.tra_giu, Some(false), "close thắng ⇒ không tái dùng");
}

/// **ST-1009** (RFC 9112 §5) — client từ chối dòng header không có `:` và tên header
/// không phải token; tên hợp lệ/OWS sau `:` vẫn nhận, dòng rỗng cuối khối bỏ qua.
#[test]
fn st1009_client_tu_choi_dong_thieu_colon_va_ten_header_khong_token() {
    use crate::doc_header_day_du;
    for bad in [
        b"HTTP/1.1 200 OK\r\nRAC-KHONG-COLON".as_slice(),
        b"HTTP/1.1 200 OK\r\nX A: 1".as_slice(),
        b"HTTP/1.1 200 OK\r\n: v".as_slice(),
        b"HTTP/1.1 200 OK\r\nX(A: 1".as_slice(),
        b"HTTP/1.1 200 OK\r\nX-A: 1\r\nRAC".as_slice(),
    ] {
        assert!(
            doc_header_day_du(bad).is_err(),
            "header hỏng phải Err: {bad:?}"
        );
    }
    let d = doc_header_day_du(b"HTTP/1.1 200 OK\r\nX-A: 1\r\nContent-Length: 2\r\n").unwrap();
    assert_eq!(d.cl, Some(2));
    assert_eq!(
        d.headers,
        vec![
            ("x-a".into(), "1".into()),
            ("content-length".into(), "2".into())
        ]
    );
}

/// **ST-1021** — Location lặp khác giá trị bị từ chối; CE danh sách giải nén ngược thứ tự.
#[test]
fn st1021_location_lap_va_ce_danh_sach() {
    use crate::doc_header_day_du;
    use crate::header::{giai_nen_than, nen_gzip};
    assert!(doc_header_day_du(b"HTTP/1.1 302 Found\r\nLocation: /a\r\nLocation: /b\r\n").is_err());
    assert_eq!(
        doc_header_day_du(b"HTTP/1.1 302 Found\r\nLocation: /a\r\nLocation: /a\r\n")
            .unwrap()
            .location
            .as_deref(),
        Some("/a")
    );
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 302 Found\r\nLocation: /a\r\nLocation: /b\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    ]);
    let e = http_get(&mut m, "http://127.0.0.1:1/x", 1000).unwrap_err();
    assert!(e.contains("Location lặp"), "{e}");
    assert_eq!(m.connects.len(), 1, "không theo redirect nào");

    let goc = b"than goc st1021";
    let mot = nen_gzip(goc);
    assert_eq!(giai_nen_than(&mot, Some("gzip")).unwrap(), goc);
    assert_eq!(giai_nen_than(&mot, Some("identity, gzip")).unwrap(), goc);
    assert_eq!(giai_nen_than(&mot, Some("gzip, identity")).unwrap(), goc);
    let hai = nen_gzip(&mot);
    assert_eq!(giai_nen_than(&hai, Some("gzip, gzip")).unwrap(), goc);
    assert_eq!(giai_nen_than(&mot, Some("br, gzip")).unwrap(), mot);
    assert!(giai_nen_than(b"hong", Some("gzip, identity")).is_err());
}

/// **ST-1022** — TE chunked lặp/có tham số, status không 3 DIGIT, CL dấu `+`, server nhiều Host.
#[test]
fn st1022_te_status_cl_va_host() {
    use crate::doc_header_day_du;
    for bad in [
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked, chunked\r\n".as_slice(),
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTransfer-Encoding: chunked\r\n",
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked;ext=1\r\n",
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked chunked\r\n",
    ] {
        assert!(doc_header_day_du(bad).is_err(), "TE hỏng phải Err: {bad:?}");
    }
    let d = doc_header_day_du(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip, chunked\r\n").unwrap();
    assert!(d.chunked);
    let d =
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked, identity\r\n").unwrap();
    assert!(d.chunked);

    for bad in [
        b"HTTP/1.1 99 OK\r\n".as_slice(),
        b"HTTP/1.1 0200 OK\r\n",
        b"HTTP/1.1 +200 OK\r\n",
        b"HTTP/1.1 200 OK\r\nContent-Length: +5\r\n",
    ] {
        assert!(doc_header_day_du(bad).is_err(), "phải Err: {bad:?}");
    }
    assert_eq!(
        doc_header_day_du(b"HTTP/1.1 200 OK\r\nContent-Length: 05\r\n")
            .unwrap()
            .cl,
        Some(5)
    );

    let e = crate::server::doc_dau(b"GET / HTTP/1.1\r\nHost: a\r\nHost: b\r\n\r\n").unwrap_err();
    assert_eq!(e.0, 400);
    assert!(crate::server::doc_dau(b"GET / HTTP/1.1\r\nHost: a\r\n\r\n").is_ok());
    assert!(crate::server::doc_dau(b"GET / HTTP/1.0\r\n\r\n").is_ok());
}

/// **ST-1024** — bare CR/LF trong header/status/request và trailer chunked sai cú pháp bị từ chối.
#[test]
fn st1024_bare_crlf_va_trailer_sai_cu_phap() {
    use crate::doc_header_day_du;
    for bad in [
        b"HTTP/1.1 200 OK\r\nX-A: 1\nY: 2\r\n".as_slice(),
        b"HTTP/1.1 200 OK\r\nX-A: 1\rY: 2\r\n",
        b"HTTP/1.1 200 OK\nX-A: 1".as_slice(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nX: a\rb\r\n",
    ] {
        assert!(doc_header_day_du(bad).is_err(), "phải Err: {bad:?}");
    }
    let e = crate::server::doc_dau(b"GET / HTTP/1.1\r\nHost: a\nX: b\r\n").unwrap_err();
    assert_eq!(e.0, 400);
    let e = crate::server::doc_dau(b"GET / HTTP/1.1\nHost: a\r\n").unwrap_err();
    assert_eq!(e.0, 400);
    let e = crate::server::doc_dau(b"GET / HTTP/1.1\r\nHost: a\rX: b\r\n").unwrap_err();
    assert_eq!(e.0, 400);

    for bad in [
        b"0\r\n X: 1\r\n\r\n".as_slice(),
        b"0\r\nX A: 1\r\n\r\n",
        b"0\r\n: 1\r\n\r\n",
        b"0\r\nX: 1\r\nSaiKhongColon\r\n\r\n",
        b"0\r\nX : 1\r\n\r\n",
    ] {
        assert!(
            crate::header::ghep_chunked(bad).is_err(),
            "client trailer hỏng: {bad:?}"
        );
        let mut d = crate::server::DocChunked::moi();
        let e = d.doc(bad).unwrap_err();
        assert_eq!(e.0, 400, "server trailer hỏng phải 400: {bad:?}");
    }
    // Trailer hợp lệ vẫn qua cả hai.
    assert!(crate::header::ghep_chunked(b"0\r\nX-A: 1\r\n\r\n").is_ok());
    let mut d = crate::server::DocChunked::moi();
    assert!(d.doc(b"0\r\nX-A: 1\r\n\r\n").is_ok());
}

/// **ST-1025** — CE trên h2 so không phân biệt hoa/thường và chuẩn hoá lowercase.
#[test]
fn st1025_ce_h2_khong_phan_biet_hoa_thuong() {
    let hs = vec![
        ("Content-Encoding".to_string(), "GZIP".to_string()),
        ("content-encoding".to_string(), "gzip".to_string()),
    ];
    assert_eq!(
        crate::request::header_gia_tri_ce(&hs).unwrap().as_deref(),
        Some("gzip")
    );
    let khac = vec![
        ("content-encoding".to_string(), "gzip".to_string()),
        ("content-encoding".to_string(), "identity".to_string()),
    ];
    assert!(crate::request::header_gia_tri_ce(&khac).is_err());
}

/// **ST-1029** — chunk-size không nhận dấu `+`, vẫn nhận phần mở rộng sau `;`.
#[test]
fn st1029_chunk_size_khong_nhan_dau_cong() {
    use crate::header::ghep_chunked;
    assert!(ghep_chunked(b"+3\r\nabc\r\n0\r\n\r\n").is_err());
    assert!(ghep_chunked(b" 3 ;ext=1\r\nabc\r\n0\r\n\r\n").is_ok());
    assert!(ghep_chunked(b"0x3\r\nabc\r\n0\r\n\r\n").is_err());
}

/// **ST-1164** — client response parser từ chối CTL trong giá trị header, giữ HTAB.
#[test]
fn st1164_client_tu_choi_ctl_trong_header() {
    use crate::doc_header_day_du;
    assert!(doc_header_day_du(b"HTTP/1.1 200 OK\r\nX-A: a\x01b\r\n").is_err());
    assert!(doc_header_day_du(b"HTTP/1.1 200 OK\r\nX-A: a\x7fb\r\n").is_err());
    assert!(doc_header_day_du(b"HTTP/1.1 200 OK\r\nX-A: a\x0bb\r\n").is_err());
    assert!(doc_header_day_du(b"HTTP/1.1 200 OK\r\nX-A: a\tb\r\n").is_ok());
}
