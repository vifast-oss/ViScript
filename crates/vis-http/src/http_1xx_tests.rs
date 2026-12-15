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
