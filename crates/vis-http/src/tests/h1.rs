// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — test HTTP client nhóm `h1` tách cơ cấu từ `tests.rs`.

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
