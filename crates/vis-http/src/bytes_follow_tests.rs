// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1708 (v0.91.0, VD-1208)** — test `http.get_resp_bytes_redirect*` (sync mock NetHost).

use std::collections::VecDeque;

struct Mock {
    reads: VecDeque<Vec<u8>>,
    connects: Vec<String>,
    writes: Vec<String>,
}

impl Mock {
    fn moi(reads: Vec<Vec<u8>>) -> Self {
        Self {
            reads: VecDeque::from(reads),
            connects: Vec::new(),
            writes: Vec::new(),
        }
    }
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

#[test]
fn follow_redirect_tra_map_cuoi_ke_ca_byte_nhi_phan() {
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 302 Found\r\nLocation: /dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\n\x00\xffok".to_vec(),
    ]);
    let r = crate::http_get_resp_bytes_follow(&mut m, "http://127.0.0.1:1/a", 2000).unwrap();
    assert_eq!(r.status, 200);
    assert_eq!(r.body, b"\x00\xffok");
    assert_eq!(
        m.connects,
        vec!["127.0.0.1:1".to_string(), "127.0.0.1:1".to_string()]
    );
    assert!(m.writes[1].contains("GET /dich HTTP/1.1"), "{:?}", m.writes);
}

#[test]
fn follow_tra_404_va_304_khong_theo_va_tra_ma_goc() {
    let mut m = Mock::moi(vec![
        b"HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nConnection: close\r\n\r\nnope".to_vec(),
    ]);
    let r = crate::http_get_resp_bytes_follow(&mut m, "http://127.0.0.1:1/mat", 2000).unwrap();
    assert_eq!(r.status, 404);
    assert_eq!(r.body, b"nope");
    assert_eq!(m.connects.len(), 1);

    let mut m = Mock::moi(vec![
        b"HTTP/1.1 304 Not Modified\r\nLocation: /khac\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
    ]);
    let r = crate::http_get_resp_bytes_follow(&mut m, "http://127.0.0.1:1/a", 2000).unwrap();
    assert_eq!(r.status, 304);
    assert_eq!(m.connects.len(), 1, "304 không theo redirect");

    let mut m = Mock::moi(vec![
        b"HTTP/1.1 302 Found\r\nContent-Length: 3\r\nConnection: close\r\n\r\nxxx".to_vec(),
    ]);
    let r = crate::http_get_resp_bytes_follow(&mut m, "http://127.0.0.1:1/a", 2000).unwrap();
    assert_eq!(r.status, 302, "thiếu Location ⇒ trả mã gốc");
    assert_eq!(r.body, b"xxx");
}

#[test]
fn follow_qua_5_lan_bi_chan() {
    let mut reads = Vec::new();
    for i in 0..6 {
        reads.push(
            format!(
                "HTTP/1.1 302 Found\r\nLocation: /r{i}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .into_bytes(),
        );
    }
    let mut m = Mock::moi(reads);
    let e = crate::http_get_resp_bytes_follow(&mut m, "http://127.0.0.1:1/a", 2000).unwrap_err();
    assert!(e.contains("quá 5 lần chuyển hướng"), "{e}");
}
