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
