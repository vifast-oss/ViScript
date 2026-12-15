// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-397a/b/d** (Sóng 86-87, Track v1.2) — HTTP gzip + async keep-alive (test thật, 0 python3).

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn chay_vis_stdin(src: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["run", "--no-strict-caps", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn vis");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    child.wait_with_output().expect("wait")
}

#[cfg(any(unix, windows))]
fn server_gzip(body: &str) -> String {
    let gz = vis_http::nen_gzip(body.as_bytes());
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                gz.len()
            );
            let _ = s.write_all(resp.as_bytes());
            let _ = s.write_all(&gz);
        }
    });
    addr
}

#[test]
#[cfg(any(unix, windows))]
fn http_gzip_sync_va_async_giai_nen_dung() {
    let addr = server_gzip("hello gzip");
    let url = format!("http://{}/", addr);
    let src = format!(
        "use std/http\n\nfn main():\n    match http.get(\"{}\"): \n        Ok(s): print(s)\n        Err(e): print(\"ERR {{e}}\")\n",
        url
    );
    let o = chay_vis_stdin(&src);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "sync stderr: {stderr}");
    assert_eq!(stdout, "hello gzip\n", "sync stdout: {stdout}");

    let addr2 = server_gzip("hello gzip");
    let url2 = format!("http://{}/", addr2);
    let src2 = format!(
        "use std/http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    print(await spawn lay(\"{}\"))\n",
        url2
    );
    let o2 = chay_vis_stdin(&src2);
    let stdout2 = String::from_utf8_lossy(&o2.stdout);
    let stderr2 = String::from_utf8_lossy(&o2.stderr);
    assert_eq!(o2.status.code().unwrap_or(-1), 0, "async stderr: {stderr2}");
    assert_eq!(stdout2, "hello gzip\n", "async stdout: {stdout2}");
}

#[test]
#[cfg(any(unix, windows))]
fn http_gzip_zip_bomb_tra_err_sach() {
    let raw_size = 8 * 1024 * 1024 + 64 * 1024;
    let gz = vis_http::nen_gzip(&vec![0u8; raw_size]);
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                gz.len()
            );
            let _ = s.write_all(resp.as_bytes());
            let _ = s.write_all(&gz);
        }
    });
    let url = format!("http://{}/", addr);
    let src = format!(
        "use std/http\n\nfn main():\n    match http.get(\"{}\"): \n        Ok(s): print(\"OK\")\n        Err(e): print(\"ERR {{e}}\")\n",
        url
    );
    let o = chay_vis_stdin(&src);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert!(stdout.contains("ERR"), "stdout: {stdout}, stderr: {stderr}");
    assert!(
        stdout.contains("vượt giới hạn") || stderr.contains("vượt giới hạn"),
        "stdout: {stdout}, stderr: {stderr}"
    );
}

#[test]
#[cfg(any(unix, windows))]
fn http_khong_nen_giu_nguyen_hanh_vi() {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ =
                s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        }
    });
    let url = format!("http://{}/", addr);
    let src = format!(
        "use std/http\n\nfn main():\n    match http.get(\"{}\"): \n        Ok(s): print(s)\n        Err(e): print(\"ERR {{e}}\")\n",
        url
    );
    let o = chay_vis_stdin(&src);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert_eq!(stdout, "ok\n", "stdout: {stdout}");
}

#[test]
#[cfg(any(unix, windows))]
fn async_http1_keep_alive_tai_su_dung_ket_noi() {
    let count = Arc::new(AtomicUsize::new(0));
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    let count2 = count.clone();
    thread::spawn(move || {
        for i in 0..2 {
            let (mut s, _) = match l.accept() {
                Ok(x) => x,
                Err(_) => break,
            };
            let n = count2.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let r = s.read(&mut buf).unwrap_or(0);
            if n == 1 {
                let _ = s.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nr1",
                );
                if r > 0 {
                    // read second request on same socket
                    let mut buf2 = [0u8; 4096];
                    let r2 = s.read(&mut buf2).unwrap_or(0);
                    if r2 > 0 {
                        let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nr2");
                        // keep socket open briefly to avoid early reset
                        let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
                        let mut drain = [0u8; 64];
                        let _ = s.read(&mut drain);
                    }
                }
            } else {
                // second TCP connection => keep-alive failed
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\nsecond-conn");
            }
            if i == 1 {
                break;
            }
        }
    });
    let url = format!("http://{}/", addr);
    let src = format!(
        "use std/http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    let a = await spawn lay(\"{}\")\n    let b = await spawn lay(\"{}\")\n    print(a)\n    print(b)\n",
        url, url
    );
    let o = chay_vis_stdin(&src);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert_eq!(stdout, "r1\nr2\n", "stdout: {stdout}, stderr: {stderr}");
    assert_eq!(
        count.load(Ordering::SeqCst),
        1,
        "accept_count phải là 1, stdout: {stdout}"
    );
}

#[test]
#[cfg(any(unix, windows))]
fn async_http1_connection_close_mo_ket_noi_moi() {
    let count = Arc::new(AtomicUsize::new(0));
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    let count2 = count.clone();
    thread::spawn(move || {
        for _ in 0..2 {
            let (mut s, _) = match l.accept() {
                Ok(x) => x,
                Err(_) => break,
            };
            let n = count2.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let body = if n == 1 { "c1" } else { "c2" };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
                body
            );
            let _ = s.write_all(resp.as_bytes());
        }
    });
    let url = format!("http://{}/", addr);
    let src = format!(
        "use std/http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    let a = await spawn lay(\"{}\")\n    let b = await spawn lay(\"{}\")\n    print(a)\n    print(b)\n",
        url, url
    );
    let o = chay_vis_stdin(&src);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert_eq!(stdout, "c1\nc2\n", "stdout: {stdout}, stderr: {stderr}");
    assert_eq!(count.load(Ordering::SeqCst), 2, "accept_count phải là 2");
}

#[test]
#[cfg(any(unix, windows))]
fn async_http1_stale_idle_tu_thu_lai_mot_lan() {
    let count = Arc::new(AtomicUsize::new(0));
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    let count2 = count.clone();
    thread::spawn(move || {
        for _ in 0..2 {
            let (mut s, _) = match l.accept() {
                Ok(x) => x,
                Err(_) => break,
            };
            let n = count2.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let body = if n == 1 { "s1" } else { "s2" };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\n{}",
                body
            );
            let _ = s.write_all(resp.as_bytes());
            if n == 1 {
                let _ = s.shutdown(Shutdown::Both);
            } else {
                let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
                let mut drain = [0u8; 64];
                let _ = s.read(&mut drain);
            }
        }
    });
    let url = format!("http://{}/", addr);
    let src = format!(
        "use std/http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    let a = await spawn lay(\"{}\")\n    let b = await spawn lay(\"{}\")\n    print(a)\n    print(b)\n",
        url, url
    );
    let o = chay_vis_stdin(&src);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert_eq!(stdout, "s1\ns2\n", "stdout: {stdout}, stderr: {stderr}");
    assert_eq!(count.load(Ordering::SeqCst), 2, "accept_count phải là 2");
}

#[test]
#[cfg(any(unix, windows))]
fn async_http1_head_keep_alive_tai_su_dung_ket_noi() {
    let count = Arc::new(AtomicUsize::new(0));
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    let count2 = count.clone();
    thread::spawn(move || {
        for _ in 0..2 {
            let (mut s, _) = match l.accept() {
                Ok(x) => x,
                Err(_) => break,
            };
            let n = count2.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            if n == 1 {
                let _ = s.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: keep-alive\r\n\r\n",
                );
                let mut buf2 = [0u8; 4096];
                let r2 = s.read(&mut buf2).unwrap_or(0);
                if r2 > 0 {
                    let _ = s.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: keep-alive\r\n\r\n",
                    );
                }
                let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
                let mut drain = [0u8; 64];
                let _ = s.read(&mut drain);
            } else {
                let _ = s.write_all(
                    b"HTTP/1.1 500 ERR\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            }
        }
    });
    let url = format!("http://{}/", addr);
    let src = format!(
        "use std/http\n\nasync fn lay(url: str) -> int:\n    match http.head(url):\n        Ok(m): m[\"status\"]\n        Err(e): -1\n\nfn main():\n    let a = await spawn lay(\"{}\")\n    let b = await spawn lay(\"{}\")\n    print(a)\n    print(b)\n",
        url, url
    );
    let o = chay_vis_stdin(&src);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert_eq!(stdout, "200\n200\n", "stdout: {stdout}, stderr: {stderr}");
    assert_eq!(count.load(Ordering::SeqCst), 1, "accept_count phải là 1");
}

/// **ST-601 (VD-668)** — `http.get_json`: composition trên `http.get`, chạy **sync + async**
/// và **interp + VM**. Server loopback trả JSON hợp lệ.
#[cfg(any(unix, windows))]
fn server_json(body: &'static str, so_lan: usize) -> String {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        for _ in 0..so_lan {
            if let Ok((mut s, _)) = l.accept() {
                let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.write_all(resp.as_bytes());
            }
        }
    });
    addr
}

fn chay_vis_stdin_vm(src: &str, vm: bool) -> std::process::Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-strict-caps", "--stdin"]);
    if vm {
        c.args(["--no-cache"]);
    } else {
        c.arg("--interp");
    }
    let mut child = c
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn vis");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    child.wait_with_output().expect("wait")
}

#[test]
#[cfg(any(unix, windows))]
fn http_get_json_sync_va_async_hai_engine() {
    let body = r#"{"a":{"b":[1,2,3]},"ok":true}"#;
    for vm in [false, true] {
        // Sync: interp + VM.
        let addr = server_json(body, 1);
        let src = format!(
            "use std/http\nuse std/json\n\nfn main():\n    match http.get_json(\"http://{addr}/\"):\n        Ok(v):\n            match json.get_path_int(v, \"a.b.1\"):\n                Some(n): print(\"b1={{n}}\")\n                None: print(\"b1=?\")\n            match json.get_path_bool(v, \"ok\"):\n                Some(b): print(\"ok={{b}}\")\n                None: print(\"ok=?\")\n        Err(e): print(\"loi: \" + e.message)\n"
        );
        let o = chay_vis_stdin_vm(&src, vm);
        let stdout = String::from_utf8_lossy(&o.stdout);
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert_eq!(
            o.status.code().unwrap_or(-1),
            0,
            "sync vm={vm} stderr: {stderr}"
        );
        assert_eq!(stdout, "b1=2\nok=true\n", "sync vm={vm} stdout: {stdout}");

        // Async: `await spawn` (frame/reactor) cũng trả `Result[Json, Error]`.
        let addr2 = server_json(body, 1);
        let src2 = format!(
            "use std/http\nuse std/json\n\nasync fn lay(url: str) -> str:\n    match http.get_json(url):\n        Ok(v):\n            match json.get_path_int(v, \"a.b.2\"):\n                Some(n): \"b2=\" + str(n)\n                None: \"b2=?\"\n        Err(e): \"loi: \" + e.message\n\nfn main():\n    print(await spawn lay(\"http://{addr2}/\"))\n"
        );
        let o2 = chay_vis_stdin_vm(&src2, vm);
        let stdout2 = String::from_utf8_lossy(&o2.stdout);
        let stderr2 = String::from_utf8_lossy(&o2.stderr);
        assert_eq!(
            o2.status.code().unwrap_or(-1),
            0,
            "async vm={vm} stderr: {stderr2}"
        );
        assert_eq!(stdout2, "b2=3\n", "async vm={vm} stdout: {stdout2}");
    }
}

#[test]
#[cfg(any(unix, windows))]
fn http_get_json_loi_json_va_http_la_err_du_lieu() {
    let addr = server_json("not json", 2);
    let src = format!(
        "use std/http\n\nfn main():\n    match http.get_json(\"http://{addr}/\"):\n        Ok(_): print(\"KHONG-DUOC\")\n        Err(e): print(\"json-err: \" + str(e.message.len() > 0))\n"
    );
    for vm in [false, true] {
        let o = chay_vis_stdin_vm(&src, vm);
        let stdout = String::from_utf8_lossy(&o.stdout);
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code().unwrap_or(-1), 0, "vm={vm} stderr: {stderr}");
        assert_eq!(stdout, "json-err: true\n", "vm={vm} stdout: {stdout}");
    }
    // Cổng đóng ⇒ lỗi HTTP là `Err` dữ liệu, không trap.
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let dia_chi = l.local_addr().unwrap().to_string();
    drop(l);
    let src2 = format!(
        "use std/http\n\nfn main():\n    match http.get_json(\"http://{dia_chi}/\"):\n        Ok(_): print(\"KHONG-DUOC\")\n        Err(e): print(\"http-err: \" + str(e.message.len() > 0))\n"
    );
    for vm in [false, true] {
        let o = chay_vis_stdin_vm(&src2, vm);
        let stdout = String::from_utf8_lossy(&o.stdout);
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code().unwrap_or(-1), 0, "vm={vm} stderr: {stderr}");
        assert_eq!(stdout, "http-err: true\n", "vm={vm} stdout: {stdout}");
    }
}

/// **ST-608 (VD-675)** — `http.get_json_timeout`: valid JSON sync+async, và timeout 80 ms
/// trên server ngủ 300 ms phải là `Err` dữ liệu (không treo) trên cả interp lẫn VM.
#[cfg(any(unix, windows))]
fn server_json_ngu(body: &'static str, so_lan: usize, ngu_ms: u64) -> String {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        for _ in 0..so_lan {
            if let Ok((mut s, _)) = l.accept() {
                let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                thread::sleep(Duration::from_millis(ngu_ms));
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.write_all(resp.as_bytes());
            }
        }
    });
    addr
}

#[test]
#[cfg(any(unix, windows))]
fn http_get_json_timeout_sync_va_async() {
    let body = r#"{"a":{"b":[1,2,3]}}"#;
    for vm in [false, true] {
        let addr = server_json_ngu(body, 1, 0);
        let src = format!(
            "use std/http\nuse std/json\n\nfn main():\n    match http.get_json_timeout(\"http://{addr}/\", 2000):\n        Ok(v):\n            match json.get_path_int(v, \"a.b.1\"):\n                Some(n): print(\"b1={{n}}\")\n                None: print(\"b1=?\")\n        Err(e): print(\"loi: \" + e.message)\n"
        );
        let o = chay_vis_stdin_vm(&src, vm);
        let stdout = String::from_utf8_lossy(&o.stdout);
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert_eq!(
            o.status.code().unwrap_or(-1),
            0,
            "sync vm={vm} stderr: {stderr}"
        );
        assert_eq!(stdout, "b1=2\n", "sync vm={vm} stdout: {stdout}");

        let addr2 = server_json_ngu(body, 1, 0);
        let src2 = format!(
            "use std/http\nuse std/json\n\nasync fn lay(url: str) -> str:\n    match http.get_json_timeout(url, 2000):\n        Ok(v):\n            match json.get_path_int(v, \"a.b.2\"):\n                Some(n): \"b2=\" + str(n)\n                None: \"b2=?\"\n        Err(e): \"loi: \" + e.message\n\nfn main():\n    print(await spawn lay(\"http://{addr2}/\"))\n"
        );
        let o2 = chay_vis_stdin_vm(&src2, vm);
        let stdout2 = String::from_utf8_lossy(&o2.stdout);
        let stderr2 = String::from_utf8_lossy(&o2.stderr);
        assert_eq!(
            o2.status.code().unwrap_or(-1),
            0,
            "async vm={vm} stderr: {stderr2}"
        );
        assert_eq!(stdout2, "b2=3\n", "async vm={vm} stdout: {stdout2}");

        // Timeout 80 ms, server ngủ 300 ms ⇒ Err (không panic, không treo).
        let addr3 = server_json_ngu(body, 1, 300);
        let src3 = format!(
            "use std/http\n\nfn main():\n    match http.get_json_timeout(\"http://{addr3}/\", 80):\n        Ok(_): print(\"KHONG-DUOC\")\n        Err(e): print(\"timeout-err: \" + str(e.message.contains(\"thời gian\")))\n"
        );
        let o3 = chay_vis_stdin_vm(&src3, vm);
        let stdout3 = String::from_utf8_lossy(&o3.stdout);
        let stderr3 = String::from_utf8_lossy(&o3.stderr);
        assert_eq!(
            o3.status.code().unwrap_or(-1),
            0,
            "timeout vm={vm} stderr: {stderr3}"
        );
        assert_eq!(
            stdout3, "timeout-err: true\n",
            "timeout vm={vm} stdout: {stdout3}"
        );

        let addr4 = server_json_ngu(body, 1, 300);
        let src4 = format!(
            "use std/http\n\nasync fn lay(url: str) -> str:\n    match http.get_json_timeout(url, 80):\n        Ok(_): \"KHONG-DUOC\"\n        Err(e): \"timeout-err: \" + str(e.message.contains(\"thời gian\"))\n\nfn main():\n    print(await spawn lay(\"http://{addr4}/\"))\n"
        );
        let o4 = chay_vis_stdin_vm(&src4, vm);
        let stdout4 = String::from_utf8_lossy(&o4.stdout);
        let stderr4 = String::from_utf8_lossy(&o4.stderr);
        assert_eq!(
            o4.status.code().unwrap_or(-1),
            0,
            "async timeout vm={vm} stderr: {stderr4}"
        );
        assert_eq!(
            stdout4, "timeout-err: true\n",
            "async timeout vm={vm} stdout: {stdout4}"
        );
    }
}
