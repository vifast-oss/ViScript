// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-843** — unit test HTTP async (tách khỏi `async_http.rs` để giữ R1-mềm ≤ 1.000 dòng).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;

/// **ST-843** — env giả: connect/write thành công tức thời, đọc một response canned.
struct EnvGia {
    req: Vec<u8>,
    resp: Option<Vec<u8>>,
}

impl AsyncHttpEnv for EnvGia {
    fn frame_current(&self) -> u32 {
        1
    }
    fn frame_backend(&self) -> Option<Rc<RefCell<dyn FrameReactorBackend>>> {
        None
    }
    fn note_handle(&mut self, _handle: &str) {}
    fn cancel_handle(&mut self, _handle: &str) {}
    fn poll_io(
        &mut self,
        _op: ReactorOp,
        handle: &str,
        max: usize,
        _timeout_ms: i64,
        _span: Span,
    ) -> R<Value> {
        if handle.starts_with(FRAME_NET_CONNECT) || handle.starts_with(FRAME_TLS_CONNECT) {
            return Ok(Value::ok(Value::Str("C1".to_string())));
        }
        if let Some(bytes) = frame_net_take_write(handle) {
            self.req = bytes;
        }
        let _ = max;
        Ok(Value::ok(Value::Str("ok".to_string())))
    }
    fn poll_bytes(
        &mut self,
        _handle: &str,
        _max: usize,
        _timeout_ms: i64,
        _span: Span,
    ) -> R<Result<Vec<u8>, String>> {
        Ok(Ok(self.resp.take().unwrap_or_default()))
    }
    fn h2_send(
        &mut self,
        _handle: &str,
        _method: &str,
        _target: &str,
        _headers: &[(String, String)],
        _body: &[u8],
    ) -> Result<u64, String> {
        unreachable!("test chỉ dùng HTTP/1.1")
    }
    fn h2_poll(
        &mut self,
        _handle: &str,
        _id: u64,
        _timeout_ms: i64,
        _span: Span,
    ) -> R<Result<ReactorH2Response, String>> {
        unreachable!("test chỉ dùng HTTP/1.1")
    }
    fn h2_cancel(&mut self, _handle: &str, _id: u64) {}
    fn net(&mut self) -> Option<&mut dyn NetHost> {
        None
    }
}

#[test]
fn request_async_gui_than_header_va_tra_map() {
    let resp = b"HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_request_async(
        &mut env,
        "post",
        "http://127.0.0.1:1/x?y=1",
        &[("X-A".to_string(), "1".to_string())],
        "abc",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!((e.enum_name.as_str(), e.variant.as_str()), ("Result", "Ok"));
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let lay = |k: &str| {
        m.iter()
            .find(|(kk, _)| matches!(kk, Value::Str(s) if s == k))
            .map(|(_, v)| v.clone())
    };
    assert!(matches!(lay("status"), Some(Value::Int(201))));
    assert!(matches!(lay("body"), Some(Value::Str(s)) if s == "hello"));
    let req = String::from_utf8_lossy(&env.req);
    assert!(req.starts_with("POST /x?y=1 HTTP/1.1\r\n"), "{req}");
    assert!(req.contains("X-A: 1\r\n"), "{req}");
    assert!(req.contains("Content-Length: 3\r\n"), "{req}");
    assert!(req.ends_with("\r\n\r\nabc"), "{req}");
}

/// **ST-843b (ADR-021)** — h2 async nhận thân request: `h2_send` có body + header
/// người dùng/`content-length`, trả map `DayDu`.
struct EnvH2 {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    status: u16,
    loc: Option<String>,
}

impl AsyncHttpEnv for EnvH2 {
    fn frame_current(&self) -> u32 {
        2
    }
    fn frame_backend(&self) -> Option<Rc<RefCell<dyn FrameReactorBackend>>> {
        None
    }
    fn note_handle(&mut self, _handle: &str) {}
    fn cancel_handle(&mut self, _handle: &str) {}
    fn poll_io(
        &mut self,
        _op: ReactorOp,
        handle: &str,
        _max: usize,
        _timeout_ms: i64,
        _span: Span,
    ) -> R<Value> {
        if handle.starts_with(FRAME_TLS_CONNECT) || handle.starts_with(FRAME_NET_CONNECT) {
            return Ok(Value::ok(Value::Str("H1#2".to_string())));
        }
        Ok(Value::ok(Value::Str("ok".to_string())))
    }
    fn poll_bytes(
        &mut self,
        _handle: &str,
        _max: usize,
        _timeout_ms: i64,
        _span: Span,
    ) -> R<Result<Vec<u8>, String>> {
        Ok(Ok(Vec::new()))
    }
    fn h2_send(
        &mut self,
        _handle: &str,
        method: &str,
        target: &str,
        headers: &[(String, String)],
        body: &[u8],
    ) -> Result<u64, String> {
        self.method = method.to_string();
        self.target = target.to_string();
        self.headers = headers.to_vec();
        self.body = body.to_vec();
        Ok(7)
    }
    fn h2_poll(
        &mut self,
        _handle: &str,
        _id: u64,
        _timeout_ms: i64,
        _span: Span,
    ) -> R<Result<ReactorH2Response, String>> {
        Ok(Ok(ReactorH2Response {
            status: self.status,
            headers: {
                let mut hs = vec![("content-type".to_string(), "text/plain".to_string())];
                if let Some(l) = &self.loc {
                    hs.push(("location".to_string(), l.clone()));
                }
                hs
            },
            body: b"ok".to_vec(),
        }))
    }
    fn h2_cancel(&mut self, _handle: &str, _id: u64) {}
    fn net(&mut self) -> Option<&mut dyn NetHost> {
        None
    }
}

#[test]
fn request_async_h2_gui_than_va_content_length() {
    let mut env = EnvH2 {
        method: String::new(),
        target: String::new(),
        headers: Vec::new(),
        body: Vec::new(),
        status: 200,
        loc: None,
    };
    let v = http_request_async(
        &mut env,
        "POST",
        "https://h/x",
        &[("X-A".to_string(), "1".to_string())],
        "abc",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!((e.enum_name.as_str(), e.variant.as_str()), ("Result", "Ok"));
    assert_eq!(env.method, "POST");
    assert_eq!(env.target, "/x");
    assert_eq!(env.body, b"abc");
    assert!(
        env.headers
            .iter()
            .any(|(k, v)| k == "content-length" && v == "3"),
        "{:?}",
        env.headers
    );
    assert!(
        env.headers.iter().any(|(k, v)| k == "x-a" && v == "1"),
        "{:?}",
        env.headers
    );
}

/// **ST-997** — async `http.get` gặp 304 kèm `Location` ⇒ `Err("HTTP 304")`
/// (không theo redirect), khớp sync `http.get` và VD-920.
#[test]
fn async_get_304_co_location_khong_theo() {
    let resp = b"HTTP/1.1 304 Not Modified\r\nLocation: /dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_get_async(&mut env, "http://127.0.0.1:1/a", 1000, Span::default())
        .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result: {v:?}")
    };
    assert_eq!(
        (e.enum_name.as_str(), e.variant.as_str()),
        ("Result", "Err")
    );
    let Value::Record(r) = &e.args[0] else {
        panic!("phải Error record: {:?}", e.args[0])
    };
    let msg = r
        .fields
        .iter()
        .find(|(k, _)| k == "message")
        .map(|(_, v)| v)
        .expect("Error.message");
    assert!(matches!(msg, Value::Str(s) if s == "HTTP 304"), "{msg:?}");
}

/// **ST-997** — async h2 `http.get` gặp 304 kèm `Location` ⇒ `Err("HTTP 304")`,
/// không gửi request thứ hai tới `/dich`.
#[test]
fn async_h2_get_304_co_location_khong_theo() {
    let mut env = EnvH2 {
        method: String::new(),
        target: String::new(),
        headers: Vec::new(),
        body: Vec::new(),
        status: 304,
        loc: Some("/dich".to_string()),
    };
    let v = http_get_async(&mut env, "https://h/a", 1000, Span::default()).expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result: {v:?}")
    };
    assert_eq!(
        (e.enum_name.as_str(), e.variant.as_str()),
        ("Result", "Err")
    );
    let Value::Record(r) = &e.args[0] else {
        panic!("phải Error record: {:?}", e.args[0])
    };
    let msg = r
        .fields
        .iter()
        .find(|(k, _)| k == "message")
        .map(|(_, v)| v)
        .expect("Error.message");
    assert!(matches!(msg, Value::Str(s) if s == "HTTP 304"), "{msg:?}");
    assert_eq!(env.method, "GET");
    assert_eq!(env.target, "/a", "không được theo redirect 304");
}

/// **ST-998** — async bỏ đáp tạm 1xx, trả đáp cuối cho GET/POST/HEAD; header/cookie tạm
/// không lọt ra kết quả.
#[test]
fn st998_async_1xx_bo_qua_doc_dap_cuoi() {
    let resp = b"HTTP/1.1 103 Early Hints\r\nX-Tam: 1\r\n\r\nHTTP/1.1 200 OK\r\nX-Cuoi: 2\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_get_async(&mut env, "http://127.0.0.1:1/x", 1000, Span::default())
        .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result: {v:?}")
    };
    assert_eq!((e.enum_name.as_str(), e.variant.as_str()), ("Result", "Ok"));
    assert!(matches!(&e.args[0], Value::Str(s) if s == "ok"));

    // POST 100 Continue + 201 Created.
    let resp = b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 201 Created\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_request_async(
        &mut env,
        "post",
        "http://127.0.0.1:1/x",
        &[],
        "abc",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let lay = |k: &str| {
        m.iter()
            .find(|(kk, _)| matches!(kk, Value::Str(s) if s == k))
            .map(|(_, v)| v.clone())
    };
    assert!(matches!(lay("status"), Some(Value::Int(201))));
    assert!(matches!(lay("body"), Some(Value::Str(s)) if s == "hello"));

    // HEAD async: chỉ header đáp cuối.
    let resp = b"HTTP/1.1 103 Early Hints\r\nX-Tam: 1\r\n\r\nHTTP/1.1 200 OK\r\nX-Cuoi: 2\r\nContent-Length: 9\r\nConnection: close\r\n\r\n".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_head_async(&mut env, "http://127.0.0.1:1/x", 1000, Span::default())
        .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let status = m.iter().find_map(|(k, v)| match (k, v) {
        (Value::Str(s), Value::Int(n)) if s == "status" => Some(*n),
        _ => None,
    });
    assert_eq!(status, Some(200));
    let hs = m.iter().find_map(|(k, v)| match (k, v) {
        (Value::Str(s), Value::Map(hs)) if s == "headers" => Some(hs),
        _ => None,
    });
    assert!(hs.is_some_and(|hs| hs
        .iter()
        .any(|(_, v)| matches!(v, Value::Str(s) if s == "2"))));
    assert!(hs.is_some_and(|hs| !hs
        .iter()
        .any(|(_, v)| matches!(v, Value::Str(s) if s == "1"))));
}

/// **ST-998** — async: trần 8 đáp tạm, 103 + 304 vẫn là Err HTTP 304, 101 là đáp cuối.
#[test]
fn st998_async_1xx_bien_va_304() {
    let nhieu = "HTTP/1.1 103 Early Hints\r\n\r\n".repeat(9);
    let resp =
        format!("{nhieu}HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
            .into_bytes();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_get_async(&mut env, "http://127.0.0.1:1/x", 2000, Span::default())
        .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!(e.variant.as_str(), "Err");
    let Value::Record(r) = &e.args[0] else {
        panic!("phải Error")
    };
    let msg = r
        .fields
        .iter()
        .find(|(k, _)| k == "message")
        .map(|(_, v)| v)
        .expect("Error.message");
    assert!(
        matches!(msg, Value::Str(s) if s.contains("đáp tạm")),
        "{msg:?}"
    );

    let resp = b"HTTP/1.1 103 Early Hints\r\n\r\nHTTP/1.1 304 Not Modified\r\nLocation: /dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_get_async(&mut env, "http://127.0.0.1:1/a", 1000, Span::default())
        .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!(e.variant.as_str(), "Err");
    let Value::Record(r) = &e.args[0] else {
        panic!("phải Error")
    };
    let msg = r
        .fields
        .iter()
        .find(|(k, _)| k == "message")
        .map(|(_, v)| v)
        .expect("Error.message");
    assert!(matches!(msg, Value::Str(s) if s == "HTTP 304"), "{msg:?}");

    // 101 là đáp cuối, không bị bỏ qua để đọc 200 phía sau; http.get (ThanStr) ⇒ Err HTTP 101.
    let resp = b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp.clone()),
    };
    let v = http_get_async(&mut env, "http://127.0.0.1:1/x", 1000, Span::default())
        .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!(e.variant.as_str(), "Err");
    let Value::Record(r) = &e.args[0] else {
        panic!("phải Error")
    };
    let msg = r
        .fields
        .iter()
        .find(|(k, _)| k == "message")
        .map(|(_, v)| v)
        .expect("Error.message");
    assert!(matches!(msg, Value::Str(s) if s == "HTTP 101"), "{msg:?}");
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_request_async(
        &mut env,
        "GET",
        "http://127.0.0.1:1/x",
        &[],
        "",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!(e.variant.as_str(), "Ok");
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let status = m.iter().find_map(|(k, v)| match (k, v) {
        (Value::Str(s), Value::Int(n)) if s == "status" => Some(*n),
        _ => None,
    });
    assert_eq!(status, Some(101));
}

/// **ST-999** — async dùng chung parser nên cũng nhận thân chunked khi TE trùng dòng.
#[test]
fn st999_async_te_trung_dong_dau_chunked() {
    let resp = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTransfer-Encoding: identity\r\nConnection: close\r\n\r\n2\r\nok\r\n0\r\n\r\n".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_request_async(
        &mut env,
        "GET",
        "http://127.0.0.1:1/x",
        &[],
        "",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!(e.variant.as_str(), "Ok");
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let body = m.iter().find_map(|(k, v)| match (k, v) {
        (Value::Str(s), Value::Str(b)) if s == "body" => Some(b.clone()),
        _ => None,
    });
    assert_eq!(body.as_deref(), Some("ok"));
}

/// **ST-1021** — async cũng từ chối Location lặp khác giá trị và giải CE danh sách.
#[test]
fn st1021_async_location_lap_va_ce_danh_sach() {
    let resp = b"HTTP/1.1 302 Found\r\nLocation: /a\r\nLocation: /b\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let v = http_request_async(
        &mut env,
        "GET",
        "http://127.0.0.1:1/x",
        &[],
        "",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!(e.variant.as_str(), "Err");

    let gz = crate::header::nen_gzip(b"async ok");
    let mut raw =
        b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip, identity\r\nContent-Length: ".to_vec();
    raw.extend_from_slice(gz.len().to_string().as_bytes());
    raw.extend_from_slice(b"\r\nConnection: close\r\n\r\n");
    raw.extend_from_slice(&gz);
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(raw),
    };
    let v = http_request_async(
        &mut env,
        "GET",
        "http://127.0.0.1:1/x",
        &[],
        "",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result")
    };
    assert_eq!(e.variant.as_str(), "Ok");
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let body = m.iter().find_map(|(k, v)| match (k, v) {
        (Value::Str(s), Value::Str(b)) if s == "body" => Some(b.clone()),
        _ => None,
    });
    assert_eq!(body.as_deref(), Some("async ok"));
}

/// **ST-1482 (0.17-1/VD-1058)** — `http.request_bytes*` H1 async: thân nhị phân đi nguyên byte,
/// map trả `{status, headers, body: bytes}` kể cả non-2xx, không tự theo redirect.
#[test]
fn request_bytes_async_h1_map_bytes_va_than_nhi_phan() {
    let resp = b"HTTP/1.1 404 Not Found\r\nContent-Type: application/octet-stream\r\nContent-Length: 4\r\nLocation: /khac\r\nConnection: close\r\n\r\n\x00\xff\x01\x02".to_vec();
    let mut env = EnvGia {
        req: Vec::new(),
        resp: Some(resp),
    };
    let than = [0u8, 255, 1, 2];
    let v = http_request_bytes_async(
        &mut env,
        "post",
        "http://127.0.0.1:1/echo",
        &[("X-A".to_string(), "1".to_string())],
        &than,
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result: {v:?}")
    };
    assert_eq!((e.enum_name.as_str(), e.variant.as_str()), ("Result", "Ok"));
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map: {:?}", e.args[0])
    };
    let lay = |k: &str| {
        m.iter()
            .find(|(kk, _)| matches!(kk, Value::Str(s) if s == k))
            .map(|(_, v)| v.clone())
    };
    assert!(matches!(lay("status"), Some(Value::Int(404))));
    assert!(matches!(lay("body"), Some(Value::Bytes(b)) if b == vec![0, 255, 1, 2]));
    assert!(
        env.req.windows(4).any(|w| w == b"\r\n\r\n"),
        "request phải có kết thúc header"
    );
    let vi_tri = env
        .req
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("header end");
    assert_eq!(&env.req[vi_tri + 4..], &than, "thân request nhị phân");
    let header = String::from_utf8_lossy(&env.req[..vi_tri]);
    assert!(header.starts_with("POST /echo HTTP/1.1\r\n"), "{header}");
    assert!(header.contains("Content-Length: 4"), "{header}");
    assert!(header.contains("X-A: 1\r\n"), "{header}");
}

/// **ST-1482** — H2 async nhận thân `bytes` (`h2_send`), trả map `{status, headers, body: bytes}`;
/// 302 không theo redirect (trả nguyên status 302).
#[test]
fn request_bytes_async_h2_than_va_khong_redirect() {
    let mut env = EnvH2 {
        method: String::new(),
        target: String::new(),
        headers: Vec::new(),
        body: Vec::new(),
        status: 302,
        loc: Some("/dich".to_string()),
    };
    let than = [0u8, 255, 7];
    let v = http_request_bytes_async(
        &mut env,
        "PUT",
        "https://h/nguon",
        &[("X-A".to_string(), "1".to_string())],
        &than,
        1000,
        Span::default(),
    )
    .expect("không trap");
    assert_eq!(env.method, "PUT");
    assert_eq!(env.target, "/nguon");
    assert_eq!(env.body, than);
    assert!(
        env.headers
            .iter()
            .any(|(k, v)| k == "content-length" && v == "3"),
        "{:?}",
        env.headers
    );
    let Value::Enum(e) = &v else {
        panic!("phải Result: {v:?}")
    };
    assert_eq!((e.enum_name.as_str(), e.variant.as_str()), ("Result", "Ok"));
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let lay = |k: &str| {
        m.iter()
            .find(|(kk, _)| matches!(kk, Value::Str(s) if s == k))
            .map(|(_, v)| v.clone())
    };
    assert!(matches!(lay("status"), Some(Value::Int(302))));
    assert!(matches!(lay("body"), Some(Value::Bytes(b)) if b == b"ok"));
    assert!(matches!(lay("headers"), Some(Value::Map(_))));
}

/// **ST-1708 (v0.91.0, VD-1208)** — `http.get_resp_bytes_redirect*` trên frame async:
/// theo redirect 302 (đổi target), trả map `{status, headers, body: bytes}` mã cuối, byte nguyên.
#[test]
fn get_resp_bytes_redirect_async_theo_huong_va_tra_byte() {
    use std::collections::VecDeque;
    struct EnvNhieu {
        reads: VecDeque<Vec<u8>>,
        reqs: Vec<Vec<u8>>,
    }
    impl AsyncHttpEnv for EnvNhieu {
        fn frame_current(&self) -> u32 {
            9
        }
        fn frame_backend(&self) -> Option<Rc<RefCell<dyn FrameReactorBackend>>> {
            None
        }
        fn note_handle(&mut self, _: &str) {}
        fn cancel_handle(&mut self, _: &str) {}
        fn poll_io(&mut self, _: ReactorOp, handle: &str, _: usize, _: i64, _: Span) -> R<Value> {
            if handle.starts_with(FRAME_NET_CONNECT) || handle.starts_with(FRAME_TLS_CONNECT) {
                return Ok(Value::ok(Value::Str("C1".to_string())));
            }
            if let Some(bytes) = frame_net_take_write(handle) {
                self.reqs.push(bytes);
            }
            Ok(Value::ok(Value::Str("ok".to_string())))
        }
        fn poll_bytes(&mut self, _: &str, _: usize, _: i64, _: Span) -> R<Result<Vec<u8>, String>> {
            Ok(Ok(self.reads.pop_front().unwrap_or_default()))
        }
        fn h2_send(
            &mut self,
            _: &str,
            _: &str,
            _: &str,
            _: &[(String, String)],
            _: &[u8],
        ) -> Result<u64, String> {
            unreachable!()
        }
        fn h2_poll(
            &mut self,
            _: &str,
            _: u64,
            _: i64,
            _: Span,
        ) -> R<Result<ReactorH2Response, String>> {
            unreachable!()
        }
        fn h2_cancel(&mut self, _: &str, _: u64) {}
        fn net(&mut self) -> Option<&mut dyn NetHost> {
            None
        }
    }
    let mut env = EnvNhieu {
        reads: VecDeque::from([
            b"HTTP/1.1 302 Found\r\nLocation: /dich\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\n\x00\xffok".to_vec(),
        ]),
        reqs: Vec::new(),
    };
    let v = http_get_resp_bytes_redirect_async(
        &mut env,
        "http://127.0.0.1:1/nguon",
        1000,
        Span::default(),
    )
    .expect("không trap");
    let Value::Enum(e) = &v else {
        panic!("phải Result: {v:?}")
    };
    assert_eq!((e.enum_name.as_str(), e.variant.as_str()), ("Result", "Ok"));
    let Value::Map(m) = &e.args[0] else {
        panic!("phải map")
    };
    let lay = |k: &str| {
        m.iter()
            .find(|(kk, _)| matches!(kk, Value::Str(s) if s == k))
            .map(|(_, v)| v.clone())
    };
    assert!(matches!(lay("status"), Some(Value::Int(200))));
    assert!(matches!(lay("body"), Some(Value::Bytes(b)) if b == b"\x00\xffok"));
    assert_eq!(env.reqs.len(), 2, "phải gửi 2 request: nguồn + đích");
    assert!(String::from_utf8_lossy(&env.reqs[1]).starts_with("GET /dich HTTP/1.1\r\n"));
}

/// **ST-1482** — validate trước mọi I/O: method sai, header CR/LF, thân > 8 MiB đều là `Err(Error)`
/// (không trap, không gọi `poll_io`/mạng).
#[test]
fn request_bytes_async_validate_method_header_than_tran() {
    let mut env = EnvGia {
        req: Vec::new(),
        resp: None,
    };
    let lay_loi = |v: &Value| -> String {
        let Value::Enum(e) = v else {
            panic!("phải Result: {v:?}")
        };
        assert_eq!(
            (e.enum_name.as_str(), e.variant.as_str()),
            ("Result", "Err")
        );
        let Value::Record(r) = &e.args[0] else {
            panic!("phải Error")
        };
        r.fields
            .iter()
            .find(|(k, _)| k == "message")
            .and_then(|(_, v)| match v {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .expect("message")
    };
    let v = http_request_bytes_async(
        &mut env,
        "bad method",
        "http://127.0.0.1:1/x",
        &[],
        &[],
        1000,
        Span::default(),
    )
    .unwrap();
    assert!(lay_loi(&v).contains("HTTP method không hợp lệ"));
    let v = http_request_bytes_async(
        &mut env,
        "POST",
        "http://127.0.0.1:1/x",
        &[("X-Bad".to_string(), "a\r\nB: c".to_string())],
        &[],
        1000,
        Span::default(),
    )
    .unwrap();
    assert!(lay_loi(&v).contains("CR/LF"));
    let to = vec![0u8; MAX_HTTP + 1];
    let v = http_request_bytes_async(
        &mut env,
        "POST",
        "http://127.0.0.1:1/x",
        &[],
        &to,
        1000,
        Span::default(),
    )
    .unwrap();
    assert!(lay_loi(&v).contains("8 MiB"));
    assert!(
        env.req.is_empty(),
        "không được gửi byte nào khi validate lỗi"
    );
}
