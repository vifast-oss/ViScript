// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1452 (0.16-2/VD-1045)** — E2E `http.get_bytes`/`http.get_bytes_timeout`: giữ nguyên byte
//! nhị phân (không lossy UTF-8), 2xx ⇒ `Ok(bytes)`, non-2xx ⇒ `Err(Error)` `kind=network`;
//! parity interp ≡ VM; frame async trả `Err` rõ (không block scheduler).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-http-bytes-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi chương trình");
    p
}

fn chay(p: &Path, vm: bool, strict: bool) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache");
    if strict {
        c.arg("--strict-caps");
    } else {
        c.arg("--no-strict-caps");
    }
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(p).output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Server HTTP/1.1 nhỏ trên loopback: `/bin` trả 8 byte nhị phân (có 0x00/0xff không UTF-8),
/// `/missing` trả 404; phục vụ tới khi `stop`.
fn server_bin(stop: Arc<AtomicBool>) -> (String, std::thread::JoinHandle<()>) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    l.set_nonblocking(true).expect("nonblocking");
    let h = std::thread::spawn(move || {
        let body: &[u8] = &[0, 1, 2, 0xff, 0xfe, 0x7f, 0x80, 10];
        while !stop.load(Ordering::Relaxed) {
            match l.accept() {
                Ok((mut s, _)) => {
                    // **ST-1478**: trên Windows, socket nhận từ listener non-blocking có thể
                    // thừa hưởng non-blocking; ép blocking trước khi đọc/ghi để `read` không
                    // trả WouldBlock sớm (server đóng mà chưa gửi đáp ⇒ async client RST 10053).
                    let _ = s.set_nonblocking(false);
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 512];
                    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        match s.read(&mut tmp) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                    }
                    let req = String::from_utf8_lossy(&buf);
                    let path = req
                        .lines()
                        .next()
                        .and_then(|l| l.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let resp: Vec<u8> = if path == "/bin" {
                        let mut v = Vec::new();
                        v.extend_from_slice(
                            b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: 8\r\nConnection: close\r\n\r\n",
                        );
                        v.extend_from_slice(body);
                        v
                    } else if path == "/redir" {
                        b"HTTP/1.1 302 Found\r\nLocation: /bin\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
                    } else if path == "/loop" {
                        b"HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
                    } else if path == "/gzip" {
                        // gzip tất định (mtime=0) của đúng 8 byte nhị phân `/bin`.
                        let gz: [u8; 28] = [
                            31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 99, 96, 100, 250, 255, 175, 190,
                            129, 11, 0, 246, 141, 187, 166, 8, 0, 0, 0,
                        ];
                        let mut v = Vec::new();
                        v.extend_from_slice(
                            b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Encoding: gzip\r\nContent-Length: 28\r\nConnection: close\r\n\r\n",
                        );
                        v.extend_from_slice(&gz);
                        v
                    } else {
                        let b = b"not found";
                        let mut v = Vec::new();
                        v.extend_from_slice(
                            format!(
                                "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                b.len()
                            )
                            .as_bytes(),
                        );
                        v.extend_from_slice(b);
                        v
                    };
                    let _ = s.write_all(&resp);
                    let _ = s.flush();
                    // **ST-1477**: KHÔNG `shutdown(Write)` và không drop sớm — client đọc theo
                    // `Content-Length` rồi tự đóng; server chờ tới khi client đóng (tối đa 5 s)
                    // mới drop. Trên Windows, half-close/close sớm dễ phát RST 10053 cho async
                    // client đang đọc (đã gặp ở final5/final6 dù chờ 200 ms/5 s).
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut rac = [0u8; 64];
                    loop {
                        match s.read(&mut rac) {
                            Ok(0) | Err(_) => break,
                            Ok(_) => {}
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    (addr, h)
}

#[test]
fn st1452_http_get_bytes_nhi_phan_va_loi_parity() {
    let stop = Arc::new(AtomicBool::new(false));
    let (addr, h) = server_bin(Arc::clone(&stop));
    let d = tam("bin");
    let src = format!(
        r#"use std/http
use std/bytes

fn main():
    match http.get_bytes("http://{addr}/bin"):
        Ok(b): print("ok " + str(bytes.len(b)) + " " + bytes.hex(b))
        Err(e): print("err1 " + e.message)
    match http.get_bytes_timeout("http://{addr}/bin", 2000):
        Ok(b): print("ok2 " + bytes.hex(bytes.slice(b, 2, 5)))
        Err(e): print("err2 " + e.message)
    match http.get_bytes("http://{addr}/missing"):
        Ok(_): print("BAD")
        Err(e): print("err3 " + e.kind + ":" + e.code + " " + e.message)
"#
    );
    let p = ghi(&d, "bin", &src);
    let a = chay(&p, false, false);
    let b = chay(&p, true, false);
    stop.store(true, Ordering::Relaxed);
    let _ = h.join();
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, b.1, "parity interp ≡ VM");
    let lines: Vec<&str> = a.1.lines().collect();
    assert_eq!(lines[0], "ok 8 000102fffe7f800a");
    assert_eq!(lines[1], "ok2 02fffe");
    assert!(
        lines[2].starts_with("err3 network:http.get_bytes "),
        "{}",
        lines[2]
    );
    assert!(lines[2].contains("HTTP 404"), "{}", lines[2]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1452_http_get_bytes_frame_async_ok_loi_va_cap_fail_closed() {
    let stop = Arc::new(AtomicBool::new(false));
    let (addr, h) = server_bin(Arc::clone(&stop));
    let d = tam("async");
    let src = format!(
        r#"use std/http
use std/bytes

async fn lay() -> str:
    var out = ""
    match http.get_bytes_timeout("http://{addr}/bin", 2000):
        Ok(b): out = out + "ok:" + bytes.hex(b)
        Err(e): out = out + "err1:" + e.message
    match http.get_bytes("http://{addr}/missing"):
        Ok(_): out = out + "|BAD"
        Err(e): out = out + "|err:" + e.kind + ":" + e.code + ":" + e.message
    out

fn main():
    print(await spawn lay())
"#
    );
    let p = ghi(&d, "async", &src);
    let a = chay(&p, false, false);
    let b = chay(&p, true, false);
    stop.store(true, Ordering::Relaxed);
    let _ = h.join();
    assert_eq!(a.0, 0, "stderr: {}", a.2);
    assert_eq!(b.0, 0, "stderr: {}", b.2);
    assert_eq!(a.1, b.1, "parity async");
    assert_eq!(
        a.1.trim(),
        "ok:000102fffe7f800a|err:network:http.get_bytes:HTTP 404"
    );
    // strict-caps: thiếu cap[Net] phải trap VS0604 (exit 101) ngay trong frame async.
    let cap_script = ghi(
        &d,
        "async-cap",
        r#"use std/http

async fn lay() -> str:
    match http.get_bytes_timeout("http://127.0.0.1:1/", 50):
        Ok(_): "BAD"
        Err(e): e.kind + ":" + e.code

fn main():
    print(await spawn lay())
"#,
    );
    let c = chay(&cap_script, false, true);
    let d2 = chay(&cap_script, true, true);
    assert_eq!(c.0, 101, "async task lỗi VS0604 ⇒ exit 101: {:?}", c);
    assert_eq!(d2.0, 101, "async task lỗi VS0604 ⇒ exit 101: {:?}", d2);
    assert!(c.2.contains("VS0604"), "{}", c.2);
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1456 (tiếp `ST-1452`/`VD-1045`)** — khoá hành vi theo redirect (tương đối, tối đa 5 lần ⇒
/// vượt trần là `Err`), giải nén gzip và **cùng thông điệp lỗi** giữa đồng bộ với frame async
/// (cả interp lẫn VM).
#[test]
fn st1456_http_get_bytes_redirect_gzip_loop_va_thong_diep_dong_bo_async() {
    let stop = Arc::new(AtomicBool::new(false));
    let (addr, h) = server_bin(Arc::clone(&stop));
    let d = tam("redir-gzip");
    let vo = format!(
        r#"    var out = ""
    match http.get_bytes("http://{addr}/redir"):
        Ok(b): out = out + "redir:" + bytes.hex(b)
        Err(e): out = out + "redir-err:" + e.kind + ":" + e.code + ":" + e.message
    match http.get_bytes_timeout("http://{addr}/gzip", 2000):
        Ok(b): out = out + "|gzip:" + bytes.hex(b)
        Err(e): out = out + "|gzip-err:" + e.kind + ":" + e.code + ":" + e.message
    match http.get_bytes("http://{addr}/loop"):
        Ok(_): out = out + "|loop:BAD"
        Err(e): out = out + "|loop:" + e.kind + ":" + e.code + ":" + e.message
    match http.get_bytes_timeout("http://{addr}/missing", 2000):
        Ok(_): out = out + "|missing:BAD"
        Err(e): out = out + "|missing:" + e.kind + ":" + e.code + ":" + e.message
"#
    );
    let dong_bo = format!(
        "use std/http
use std/bytes
fn main():
{vo}    print(out)
"
    );
    let bat_dong_bo = format!(
        "use std/http
use std/bytes
async fn lay() -> str:
{vo}    out
fn main():
    print(await spawn lay())
"
    );
    let p1 = ghi(&d, "dong-bo", &dong_bo);
    let p2 = ghi(&d, "bat-dong-bo", &bat_dong_bo);
    let a1 = chay(&p1, false, false);
    let b1 = chay(&p1, true, false);
    let a2 = chay(&p2, false, false);
    let b2 = chay(&p2, true, false);
    stop.store(true, Ordering::Relaxed);
    let _ = h.join();
    for (nhan, kq) in [
        ("sync-interp", &a1),
        ("sync-vm", &b1),
        ("async-interp", &a2),
        ("async-vm", &b2),
    ] {
        assert_eq!(kq.0, 0, "{nhan} stderr: {}", kq.2);
    }
    let mong = "redir:000102fffe7f800a|gzip:000102fffe7f800a|loop:network:http.get_bytes:quá 5 lần chuyển hướng HTTP (tối đa 5)|missing:network:http.get_bytes_timeout:HTTP 404";
    assert_eq!(a1.1.trim(), mong, "sync interp");
    assert_eq!(b1.1.trim(), mong, "sync vm");
    assert_eq!(a2.1.trim(), mong, "async interp");
    assert_eq!(b2.1.trim(), mong, "async vm");
    assert_eq!(a1.1, a2.1, "sync ≡ async (interp)");
    assert_eq!(b1.1, b2.1, "sync ≡ async (vm)");
    let _ = std::fs::remove_dir_all(&d);
}

/// Server HTTP/1.1 loopback cho `http.request_bytes*`: đọc đủ thân theo `Content-Length`,
/// phản hồi theo đường dẫn (echo thân nhị phân + 201, 302 có body, gzip, 404, HEAD không thân),
/// ghi lại `(dòng request, thân đã nhận)` từng kết nối.
type NhatReq = Vec<(String, Vec<u8>)>;

fn server_req_bytes(
    stop: Arc<AtomicBool>,
    _tag: &str,
) -> (String, std::thread::JoinHandle<NhatReq>) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    l.set_nonblocking(true).expect("nonblocking");
    let h = std::thread::spawn(move || {
        let mut nhat = Vec::new();
        while !stop.load(Ordering::Relaxed) {
            match l.accept() {
                Ok((mut s, _)) => {
                    let _ = s.set_nonblocking(false);
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 4096];
                    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        match s.read(&mut tmp) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                    }
                    let Some(head_end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
                        continue;
                    };
                    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
                    let dong = head.lines().next().unwrap_or("").to_string();
                    let method = dong.split_whitespace().next().unwrap_or("").to_string();
                    let path = dong.split_whitespace().nth(1).unwrap_or("/").to_string();
                    let cl: usize = head
                        .lines()
                        .find_map(|l| {
                            let (k, v) = l.split_once(':')?;
                            if k.eq_ignore_ascii_case("content-length") {
                                v.trim().parse().ok()
                            } else {
                                None
                            }
                        })
                        .unwrap_or(0);
                    let mut body = buf[head_end + 4..].to_vec();
                    while body.len() < cl {
                        match s.read(&mut tmp) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => body.extend_from_slice(&tmp[..n]),
                        }
                    }
                    body.truncate(cl);
                    nhat.push((dong, body.clone()));
                    let mut resp: Vec<u8> = Vec::new();
                    if path == "/echo" {
                        resp.extend_from_slice(
                            format!(
                                "HTTP/1.1 201 Created\r\nContent-Type: application/octet-stream\r\nX-Test: yes\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                body.len()
                            )
                            .as_bytes(),
                        );
                        resp.extend_from_slice(&body);
                    } else if path == "/bin" {
                        resp.extend_from_slice(
                            b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: 8\r\nConnection: close\r\n\r\n",
                        );
                        resp.extend_from_slice(&[0, 1, 2, 0xff, 0xfe, 0x7f, 0x80, 10]);
                    } else if path == "/redir" {
                        resp.extend_from_slice(
                            b"HTTP/1.1 302 Found\r\nLocation: /bin\r\nContent-Length: 3\r\nConnection: close\r\n\r\n",
                        );
                        resp.extend_from_slice(&[9, 8, 7]);
                    } else if path == "/gzip" {
                        let gz: [u8; 28] = [
                            31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 99, 96, 100, 250, 255, 175, 190,
                            129, 11, 0, 246, 141, 187, 166, 8, 0, 0, 0,
                        ];
                        resp.extend_from_slice(
                            b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Encoding: gzip\r\nContent-Length: 28\r\nConnection: close\r\n\r\n",
                        );
                        resp.extend_from_slice(&gz);
                    } else if path == "/missing" {
                        resp.extend_from_slice(
                            b"HTTP/1.1 404 Not Found\r\nContent-Type: application/octet-stream\r\nContent-Length: 3\r\nConnection: close\r\n\r\n",
                        );
                        resp.extend_from_slice(&[255, 0, 1]);
                    } else if path == "/head" || method == "HEAD" {
                        resp.extend_from_slice(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 999999\r\nX-Test: head\r\nConnection: close\r\n\r\n",
                        );
                    } else {
                        resp.extend_from_slice(
                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        );
                    }
                    let _ = s.write_all(&resp);
                    let _ = s.flush();
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut rac = [0u8; 64];
                    loop {
                        match s.read(&mut rac) {
                            Ok(0) | Err(_) => break,
                            Ok(_) => {}
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
        nhat
    });
    (addr, h)
}

/// **ST-1482 (0.17-1/VD-1058)** — E2E `http.request_bytes`/`http.request_bytes_timeout` đồng bộ:
/// thân request nhị phân đi nguyên byte, trả `Ok` map `{status, headers, body: bytes}` cho mọi mã
/// (201 echo, 302 không theo redirect, gzip 2xx, 404 body bytes), `HEAD` không thân, lỗi method/
/// header/thiếu mạng là `Err(Error)` `kind=network`/`code=<tên hàm>`; parity interp ≡ VM.
#[test]
fn st1482_http_request_bytes_nhi_phan_moi_ma_va_parity() {
    let stop = Arc::new(AtomicBool::new(false));
    let (addr, h) = server_req_bytes(Arc::clone(&stop), "sync");
    let d = tam("req-sync");
    let src = format!(
        r#"use std/http
use std/bytes

fn main():
    match bytes.from_list([0, 1, 2, 255, 254, 0, 128, 127]):
        Ok(p):
            match http.request_bytes("POST", "http://{addr}/echo", p, {{"X-Test": "1", "X-Other": "b"}}):
                Ok(r): print("echo " + str(r["status"]) + " " + r["headers"]["x-test"] + " " + bytes.hex(r["body"]))
                Err(e): print("echo-err " + e.kind + ":" + e.code + " " + e.message)
            match http.request_bytes_timeout("PUT", "http://{addr}/echo", p, {{"X-Test": "2"}}, 2000):
                Ok(r): print("put " + str(r["status"]) + " " + bytes.hex(r["body"]))
                Err(e): print("put-err " + e.kind + ":" + e.code + " " + e.message)
            match bytes.from_list([]):
                Ok(empty):
                    match http.request_bytes("GET", "http://{addr}/redir", empty, {{}}):
                        Ok(r): print("redir " + str(r["status"]) + " " + r["headers"]["location"] + " " + bytes.hex(r["body"]))
                        Err(e): print("redir-err " + e.message)
                    match http.request_bytes("GET", "http://{addr}/gzip", empty, {{}}):
                        Ok(r): print("gzip " + bytes.hex(r["body"]))
                        Err(e): print("gzip-err " + e.message)
                    match http.request_bytes("GET", "http://{addr}/missing", empty, {{}}):
                        Ok(r): print("missing " + str(r["status"]) + " " + bytes.hex(r["body"]))
                        Err(e): print("missing-err " + e.message)
                    match http.request_bytes("HEAD", "http://{addr}/head", empty, {{}}):
                        Ok(r): print("head " + str(r["status"]) + " " + str(bytes.len(r["body"])))
                        Err(e): print("head-err " + e.message)
                    match http.request_bytes("bad method", "http://{addr}/echo", empty, {{}}):
                        Ok(_): print("bad:KHONG-DUOC-PHEP")
                        Err(e): print("bad " + e.kind + ":" + e.code + " " + e.message)
                    match http.request_bytes("POST", "http://{addr}/echo", empty, {{"X-Bad": "a\r\nB: c"}}):
                        Ok(_): print("hdr:KHONG-DUOC-PHEP")
                        Err(e): print("hdr " + e.kind + ":" + e.code + " " + e.message)
                    match http.request_bytes_timeout("GET", "http://127.0.0.1:1/", empty, {{}}, 50):
                        Ok(_): print("closed:KHONG-DUOC-PHEP")
                        Err(e): print("closed " + e.kind + ":" + e.code)
                Err(e): print("empty-err " + e.message)
        Err(e): print("payload-err " + e.message)
"#
    );
    let p = ghi(&d, "sync", &src);
    let a = chay(&p, false, false);
    let b = chay(&p, true, false);
    stop.store(true, Ordering::Relaxed);
    let nhat = h.join().expect("join server req sync");
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, b.1, "parity interp ≡ VM");
    let mong = "echo 201 yes 000102fffe00807f\n\
put 201 000102fffe00807f\n\
redir 302 /bin 090807\n\
gzip 000102fffe7f800a\n\
missing 404 ff0001\n\
head 200 0\n\
bad network:http.request_bytes HTTP method không hợp lệ: `BAD METHOD`\n\
hdr network:http.request_bytes header `X-Bad` chứa CR/LF (bị từ chối)\n\
closed network:http.request_bytes_timeout\n";
    assert_eq!(a.1, mong, "stdout sync request_bytes");
    // Server thấy đúng 6 request/engine; thân POST/PUT khớp byte nhị phân, GET rỗng.
    let dong: Vec<&str> = nhat.iter().map(|(l, _)| l.as_str()).collect();
    let mot = [
        "POST /echo HTTP/1.1",
        "PUT /echo HTTP/1.1",
        "GET /redir HTTP/1.1",
        "GET /gzip HTTP/1.1",
        "GET /missing HTTP/1.1",
        "HEAD /head HTTP/1.1",
    ];
    let mong_dong: Vec<&str> = mot.iter().chain(mot.iter()).copied().collect();
    assert_eq!(dong, mong_dong, "server request lines");
    let bin: Vec<u8> = vec![0, 1, 2, 255, 254, 0, 128, 127];
    for i in 0..2 {
        assert_eq!(nhat[i * 6].1, bin, "body POST echo #{i}");
        assert_eq!(nhat[i * 6 + 1].1, bin, "body PUT echo #{i}");
        for j in 2..6 {
            assert!(nhat[i * 6 + j].1.is_empty(), "body rỗng #{j}");
        }
    }
}

/// **ST-1482** — E2E frame async: `http.request_bytes*` chạy hợp tác trên reactor, trả map
/// `{status, headers, body: bytes}` (echo 201, 302 không redirect, 404 vẫn `Ok`), lỗi validate
/// là `Err` `network:code`, thiếu `cap[Net]` trap `VS0604` (exit 101); parity interp ≡ VM.
#[test]
fn st1482_http_request_bytes_frame_async_va_cap_fail_closed() {
    let stop = Arc::new(AtomicBool::new(false));
    let (addr, h) = server_req_bytes(Arc::clone(&stop), "async");
    let d = tam("req-async");
    let src = format!(
        r#"use std/http
use std/bytes

async fn lay() -> str:
    var out = ""
    match bytes.from_list([0, 255, 1, 128, 127]):
        Ok(p):
            match http.request_bytes_timeout("POST", "http://{addr}/echo", p, {{"X-A": "1"}}, 2000):
                Ok(r): out = out + "echo:" + str(r["status"]) + ":" + r["headers"]["x-test"] + ":" + bytes.hex(r["body"])
                Err(e): out = out + "echo-err:" + e.kind + ":" + e.code + ":" + e.message
            match http.request_bytes("GET", "http://{addr}/redir", p, {{}}):
                Ok(r): out = out + "|redir:" + str(r["status"]) + ":" + r["headers"]["location"] + ":" + bytes.hex(r["body"])
                Err(e): out = out + "|redir-err:" + e.message
            match http.request_bytes_timeout("POST", "http://{addr}/missing", p, {{}}, 2000):
                Ok(r): out = out + "|miss:" + str(r["status"]) + ":" + bytes.hex(r["body"])
                Err(e): out = out + "|miss-err:" + e.message
            match http.request_bytes("bad method", "http://{addr}/echo", p, {{}}):
                Ok(_): out = out + "|bad:BAD"
                Err(e): out = out + "|bad:" + e.kind + ":" + e.code
        Err(e): out = "payload-err:" + e.message
    out

fn main():
    print(await spawn lay())
"#
    );
    let p = ghi(&d, "async", &src);
    let a = chay(&p, false, false);
    let b = chay(&p, true, false);
    stop.store(true, Ordering::Relaxed);
    let nhat = h.join().expect("join server req async");
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, b.1, "parity async");
    assert_eq!(
        a.1.trim(),
        "echo:201:yes:00ff01807f|redir:302:/bin:090807|miss:404:ff0001|bad:network:http.request_bytes"
    );
    let dong: Vec<&str> = nhat.iter().map(|(l, _)| l.as_str()).collect();
    let mot = [
        "POST /echo HTTP/1.1",
        "GET /redir HTTP/1.1",
        "POST /missing HTTP/1.1",
    ];
    let mong_dong: Vec<&str> = mot.iter().chain(mot.iter()).copied().collect();
    assert_eq!(dong, mong_dong, "async request lines");
    let bin: Vec<u8> = vec![0, 255, 1, 128, 127];
    for i in 0..2 {
        assert_eq!(nhat[i * 3].1, bin, "async body echo #{i}");
        assert_eq!(nhat[i * 3 + 1].1, bin, "async body redir #{i}");
        assert_eq!(nhat[i * 3 + 2].1, bin, "async body missing #{i}");
    }
    // strict-caps: thiếu cap[Net] phải trap VS0604 (exit 101) ngay trong frame async.
    let cap_script = ghi(
        &d,
        "async-cap",
        r#"use std/http
use std/bytes

async fn lay() -> str:
    match bytes.from_list([1]):
        Ok(p):
            match http.request_bytes_timeout("POST", "http://127.0.0.1:1/", p, {}, 50):
                Ok(_): "BAD"
                Err(e): e.kind + ":" + e.code
        Err(_): "bytes-err"

fn main():
    print(await spawn lay())
"#,
    );
    let c = chay(&cap_script, false, true);
    let d2 = chay(&cap_script, true, true);
    assert_eq!(c.0, 101, "async task lỗi VS0604 ⇒ exit 101: {:?}", c);
    assert_eq!(d2.0, 101, "async task lỗi VS0604 ⇒ exit 101: {:?}", d2);
    assert!(c.2.contains("VS0604"), "{}", c.2);
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1485 (0.18-1/VD-1060/ADR-049)** — E2E `http.get_resp_bytes`/`http.get_resp_bytes_timeout`
/// đồng bộ: GET nhị phân trả `Ok(map {status, headers, body: bytes})` cho mọi mã HTTP, không tự
/// theo redirect (302 `Ok`), gzip 2xx, cookie jar, lỗi mạng `Err(Error)` `kind=network`/
/// `code=<tên hàm>`; parity interp ≡ VM.
#[test]
fn st1485_http_get_resp_bytes_nhi_phan_moi_ma_va_parity() {
    let stop = Arc::new(AtomicBool::new(false));
    let (addr, h) = server_req_bytes(Arc::clone(&stop), "gr-sync");
    let d = tam("gr-sync");
    let src = format!(
        r#"use std/http
use std/bytes

fn main():
    match http.get_resp_bytes("http://{addr}/bin"):
        Ok(r): print("bin " + str(r["status"]) + " " + r["headers"]["content-type"] + " " + bytes.hex(r["body"]))
        Err(e): print("bin-err " + e.kind + ":" + e.code + " " + e.message)
    match http.get_resp_bytes_timeout("http://{addr}/redir", 2000):
        Ok(r): print("redir " + str(r["status"]) + " " + r["headers"]["location"] + " " + bytes.hex(r["body"]))
        Err(e): print("redir-err " + e.message)
    match http.get_resp_bytes("http://{addr}/gzip"):
        Ok(r): print("gzip " + bytes.hex(r["body"]))
        Err(e): print("gzip-err " + e.message)
    match http.get_resp_bytes("http://{addr}/missing"):
        Ok(r): print("missing " + str(r["status"]) + " " + bytes.hex(r["body"]))
        Err(e): print("missing-err " + e.message)
    match http.get_resp_bytes_timeout("http://127.0.0.1:1/", 50):
        Ok(_): print("closed:KHONG-DUOC-PHEP")
        Err(e): print("closed " + e.kind + ":" + e.code)
"#
    );
    let p = ghi(&d, "gr-sync", &src);
    let a = chay(&p, false, false);
    let b = chay(&p, true, false);
    stop.store(true, Ordering::Relaxed);
    let nhat = h.join().expect("join server gr sync");
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, b.1, "parity interp ≡ VM");
    let mong = "bin 200 application/octet-stream 000102fffe7f800a\n\
redir 302 /bin 090807\n\
gzip 000102fffe7f800a\n\
missing 404 ff0001\n\
closed network:http.get_resp_bytes_timeout\n";
    assert_eq!(a.1, mong, "stdout sync get_resp_bytes");
    let mot = [
        "GET /bin HTTP/1.1",
        "GET /redir HTTP/1.1",
        "GET /gzip HTTP/1.1",
        "GET /missing HTTP/1.1",
    ];
    let mong_dong: Vec<&str> = mot.iter().chain(mot.iter()).copied().collect();
    let dong: Vec<&str> = nhat.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(dong, mong_dong, "server request lines");
    for (_, body) in &nhat {
        assert!(body.is_empty(), "GET không gửi thân: {body:?}");
    }
}

/// **ST-1485 (0.18-1/VD-1060/ADR-049)** — E2E frame async `http.get_resp_bytes*` trên reactor
/// (`DayDuBytes`, H1/H2, không fallback blocking): kết quả sync ≡ async, lỗi `network:code`,
/// thiếu `cap[Net]` ⇒ trap `VS0604` (exit 101) cả interp lẫn VM.
#[test]
fn st1485_http_get_resp_bytes_frame_async_va_cap_fail_closed() {
    let stop = Arc::new(AtomicBool::new(false));
    let (addr, h) = server_req_bytes(Arc::clone(&stop), "gr-async");
    let d = tam("gr-async");
    let src = format!(
        r#"use std/http
use std/bytes

async fn lay() -> str:
    var out = ""
    match http.get_resp_bytes_timeout("http://{addr}/bin", 2000):
        Ok(r): out = out + str(r["status"]) + ":" + bytes.hex(r["body"])
        Err(e): out = out + "err:" + e.kind + ":" + e.code
    match http.get_resp_bytes_timeout("http://{addr}/redir", 2000):
        Ok(r): out = out + "|" + str(r["status"]) + ":" + r["headers"]["location"] + ":" + bytes.hex(r["body"])
        Err(e): out = out + "|err:" + e.message
    match http.get_resp_bytes_timeout("http://{addr}/missing", 2000):
        Ok(r): out = out + "|" + str(r["status"]) + ":" + bytes.hex(r["body"])
        Err(e): out = out + "|err:" + e.message
    match http.get_resp_bytes_timeout("http://127.0.0.1:1/", 50):
        Ok(_): out = out + "|closed:BAD"
        Err(e): out = out + "|closed:" + e.kind + ":" + e.code
    out

fn main():
    print(await spawn lay())
"#
    );
    let p = ghi(&d, "gr-async", &src);
    let a = chay(&p, false, false);
    let b = chay(&p, true, false);
    stop.store(true, Ordering::Relaxed);
    let nhat = h.join().expect("join server gr async");
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, b.1, "parity async");
    assert_eq!(
        a.1.trim(),
        "200:000102fffe7f800a|302:/bin:090807|404:ff0001|closed:network:http.get_resp_bytes_timeout"
    );
    let mot = [
        "GET /bin HTTP/1.1",
        "GET /redir HTTP/1.1",
        "GET /missing HTTP/1.1",
    ];
    let mong_dong: Vec<&str> = mot.iter().chain(mot.iter()).copied().collect();
    let dong: Vec<&str> = nhat.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(dong, mong_dong, "async request lines");
    let cap_script = ghi(
        &d,
        "gr-async-cap",
        r#"use std/http
async fn lay() -> str:
    match http.get_resp_bytes_timeout("http://127.0.0.1:1/", 50):
        Ok(_): "BAD"
        Err(e): e.kind + ":" + e.code
fn main():
    print(await spawn lay())
"#,
    );
    for vm in [false, true] {
        let c = chay(&cap_script, vm, true);
        assert_eq!(
            c.0, 101,
            "async get_resp_bytes thiếu cap[Net] ⇒ exit 101: {c:?}"
        );
        assert!(c.2.contains("VS0604"), "thiếu VS0604: {}", c.2);
    }
    let _ = std::fs::remove_dir_all(&d);
}
