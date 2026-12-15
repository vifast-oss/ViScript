// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 119 (VD-516)** — `std.http` v2: request có thân/header, response đầy đủ, method
//! PUT/PATCH/DELETE, và chặn header injection. Server loopback thật; mỗi ca chạy **cả**
//! interp và `--vm --no-cache`, so từng byte.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-httpv2-{tag}-{}", std::process::id()));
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

fn chay(p: &Path, vm: bool) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps");
    if vm {
        c.arg("--no-cache");
    } else {
        // **ST-1000** — nhánh "interp" phải thực sự chạy interpreter (`--interp`),
        // trước đây cả hai nhánh đều chạy VM nên parity interp ≡ VM không được kiểm.
        c.arg("--interp");
    }
    let o = c.arg(p).output().expect("chạy `vis run`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn ca(d: &Path, ten: &str, src: &str) -> (i32, String, String) {
    let p = ghi(d, ten, src);
    let a = chay(&p, false);
    let b = chay(&p, true);
    assert_eq!(a, b, "interp ≠ VM\n  interp: {a:?}\n  vm: {b:?}");
    a
}

/// Server loopback: mỗi kết nối đọc tới `\r\n\r\n` + body theo `Content-Length`, ghi `phan_hoi`,
/// đóng; log lại toàn bộ byte request.
fn server(phan_hoi: Vec<u8>, so_ket_noi: usize) -> (String, Arc<Mutex<Vec<u8>>>) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = l.local_addr().expect("local_addr").to_string();
    let log = Arc::new(Mutex::new(Vec::new()));
    let log2 = Arc::clone(&log);
    std::thread::spawn(move || {
        for _ in 0..so_ket_noi {
            let Ok((mut s, _)) = l.accept() else { break };
            let _ = s.set_read_timeout(Some(Duration::from_millis(2_000)));
            let mut req = Vec::new();
            let mut buf = [0u8; 4096];
            while req.len() < 65_536 && !req.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => req.extend_from_slice(&buf[..n]),
                    Err(_) => break,
                }
            }
            // Đọc thêm thân theo Content-Length (nếu có) để log phản ánh đủ.
            let cl = String::from_utf8_lossy(&req)
                .lines()
                .find_map(|l| {
                    l.strip_prefix("content-length: ")
                        .or_else(|| l.strip_prefix("Content-Length: "))
                })
                .and_then(|s| s.trim().parse::<usize>().ok())
                .unwrap_or(0);
            let dau = req
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .map(|i| i + 4)
                .unwrap_or(req.len());
            while req.len() < dau + cl {
                match s.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => req.extend_from_slice(&buf[..n]),
                    Err(_) => break,
                }
            }
            log2.lock().expect("log").extend_from_slice(&req);
            let _ = s.write_all(&phan_hoi);
            let _ = s.shutdown(Shutdown::Both);
        }
    });
    (addr, log)
}

fn dap_ung(status: &str, body: &[u8]) -> Vec<u8> {
    let mut r = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    r.extend_from_slice(body);
    r
}

#[test]
fn request_post_body_header_va_response() {
    let d = tam("post");
    let (addr, log) = server(dap_ung("200 OK", "nhận".as_bytes()), 2);
    let src = format!(
        "use std/http\nfn main():\n    match http.request(\"POST\", \"http://{addr}/p\", \"chào 😀\", {{\"x-test\": \"1\"}}):\n        Ok(r):\n            print(r[\"status\"])\n            print(r[\"body\"])\n        Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "post", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "200\nnhận\n");
    let raw = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
    assert!(raw.starts_with("POST /p HTTP/1.1\r\n"), "log: {raw:?}");
    assert!(raw.contains("Content-Length: 10\r\n"), "log: {raw:?}");
    assert!(raw.contains("x-test: 1\r\n"), "log: {raw:?}");
}

#[test]
fn post_json_dat_content_type() {
    let d = tam("json");
    let (addr, log) = server(dap_ung("201 Created", b"{\"ok\":true}"), 2);
    let src = format!(
        "use std/http\nfn main():\n    match http.post_json(\"http://{addr}/j\", \"a1\"):\n        Ok(r): print(r[\"body\"])\n        Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "json", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "{\"ok\":true}\n");
    let raw = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
    assert!(raw.contains("POST /j HTTP/1.1\r\n"), "log: {raw:?}");
    assert!(
        raw.to_ascii_lowercase()
            .contains("content-type: application/json\r\n"),
        "log: {raw:?}"
    );
    assert!(raw.contains("Content-Length: 2\r\n"), "log: {raw:?}");
}

#[test]
fn get_resp_tra_ca_404() {
    let d = tam("404");
    let (addr, _log) = server(dap_ung("404 Not Found", b"khong"), 2);
    let src = format!(
        "use std/http\nfn main():\n    match http.get_resp(\"http://{addr}/x\"):\n        Ok(r):\n            print(r[\"status\"])\n            print(r[\"body\"])\n        Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "resp404", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "404\nkhong\n");
}

#[test]
fn put_patch_delete_dung_method() {
    let d = tam("methods");
    let (addr, log) = server(dap_ung("200 OK", b"ok"), 6);
    let src = format!(
        "use std/http\nfn main():\n    match http.put(\"http://{addr}/u\", \"a\"):\n        Ok(r): print(r[\"status\"])\n        Err(e): print(e)\n    match http.patch(\"http://{addr}/p\", \"b\"):\n        Ok(r): print(r[\"status\"])\n        Err(e): print(e)\n    match http.delete(\"http://{addr}/d\"):\n        Ok(r): print(r[\"status\"])\n        Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "methods", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "200\n200\n200\n");
    let raw = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
    assert!(raw.contains("PUT /u HTTP/1.1\r\n"), "log: {raw:?}");
    assert!(raw.contains("PATCH /p HTTP/1.1\r\n"), "log: {raw:?}");
    assert!(raw.contains("DELETE /d HTTP/1.1\r\n"), "log: {raw:?}");
}

#[test]
fn header_injection_bi_tu_choi_truoc_khi_noi() {
    let d = tam("inject");
    let src = "use std/http\nfn main():\n    match http.request(\"GET\", \"http://127.0.0.1:1/x\", \"\", {\"x-a\": \"1\\r\\nX-B: 2\"}):\n        Ok(r): print(r[\"status\"])\n        Err(e): print(e)\n";
    let (code, out, err) = ca(&d, "inject", src);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("CR/LF"), "stdout: {out:?}");
}

/// **Sóng 119 (VD-516)** — response chunked đi qua `get_resp` (đường `doc_http_mot` chung).
#[test]
fn get_resp_chunked() {
    let d = tam("chunked");
    let resp = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n".to_vec();
    let (addr, _log) = server(resp, 2);
    let src = format!(
        "use std/http\nfn main():\n    match http.get_resp(\"http://{addr}/c\"):\n        Ok(r): print(r[\"body\"])\n        Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "chunked", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "hello world\n");
}

/// **Sóng 119 (VD-516)** — `http.request` **không** tự theo redirect: 302 trả nguyên status +
/// `Location` cho người gọi quyết định (an toàn cho method có thân).
#[test]
fn request_khong_tu_theo_redirect() {
    let d = tam("redirect");
    let resp =
        b"HTTP/1.1 302 Found\r\nLocation: /khac\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .to_vec();
    let (addr, log) = server(resp, 2);
    let src = format!(
        "use std/http\nfn main():\n    match http.request(\"POST\", \"http://{addr}/r\", \"x\", {{}}):\n        Ok(r): print(r[\"status\"])\n        Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "redirect", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "302\n");
    let raw = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
    assert_eq!(raw.matches("POST /r HTTP/1.1").count(), 2, "log: {raw:?}");
}

/// **ST-993** — sync `http.request("HEAD", ...)` nhận đáp `Content-Length` của GET nhưng
/// không có thân: trả `Ok` thân rỗng thay vì báo thiếu byte/treo (parity interp ≡ VM).
#[test]
fn st993_request_head_sync_khong_doi_than() {
    let d = tam("head-sync");
    let phan_hoi = b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\n".to_vec();
    let (addr, log) = server(phan_hoi, 2);
    let src = format!(
        "use std/http\nfn main():\n    match http.request(\"HEAD\", \"http://{addr}/h\", \"\", {{}}):\n        Ok(r):\n            print(r[\"status\"])\n            print(r[\"body\"].len())\n        Err(e): print(\"loi:\" + e.message)\n"
    );
    let (code, out, err) = ca(&d, "head-sync", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "200\n0\n");
    let raw = String::from_utf8_lossy(&log.lock().unwrap()).to_string();
    assert!(raw.starts_with("HEAD /h HTTP/1.1\r\n"), "log: {raw:?}");
}
