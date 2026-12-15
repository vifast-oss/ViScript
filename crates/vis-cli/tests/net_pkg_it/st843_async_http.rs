// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-843 (ADR-021/VD-875)** — E2E HTTP async trên frame thật:
//! (1) đủ 7 method (`get_resp`/`request`/`post`/`post_json`/`put`/`patch`/`delete`) parity
//! interp ≡ VM; (2) timer hợp tác: `await_timeout` hết hạn khi task còn `sleep`, `cancel`
//! trong lúc sleep không treo/không chờ hết 3 s.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-st843-{tag}-{}", std::process::id()));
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
        // **ST-1000** — nhánh interp chạy thật interpreter (`--interp`).
        c.arg("--interp");
    }
    let o = c.arg(p).output().expect("chạy `vis run`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Server loopback: nhận `n` kết nối, đọc hết request (header + body), trả `200 OK` + `ok`.
fn server(n: usize) -> (String, Arc<Mutex<Vec<u8>>>) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = l.local_addr().expect("local_addr").to_string();
    let log = Arc::new(Mutex::new(Vec::new()));
    let log2 = Arc::clone(&log);
    std::thread::spawn(move || {
        for _ in 0..n {
            let Ok((mut s, _)) = l.accept() else { break };
            let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
            let mut req = Vec::new();
            let mut buf = [0u8; 4096];
            while req.len() < 65_536 && !req.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut buf) {
                    Ok(0) => break,
                    Ok(k) => req.extend_from_slice(&buf[..k]),
                    Err(_) => break,
                }
            }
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
                    Ok(k) => req.extend_from_slice(&buf[..k]),
                    Err(_) => break,
                }
            }
            log2.lock().expect("log").extend_from_slice(&req);
            let _ = s.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\nok",
            );
            let _ = s.shutdown(Shutdown::Both);
        }
    });
    (addr, log)
}

/// **ST-843 §1** — đủ 7 method trên đường frame (có `async fn` ép frame driver), parity byte.
#[test]
fn bay_method_async_parity_hai_engine() {
    let d = tam("methods");
    let (addr, log) = server(14);
    let src = format!(
        r#"use std/http

async fn moc() -> int:
    1

fn main():
    print(await moc())
    match http.get_resp("http://{addr}/g"):
        Ok(r):
            print(r["status"])
            print(r["body"])
        Err(e): print(e)
    match http.request("POST", "http://{addr}/r", "abc", {{"x-a": "1"}}):
        Ok(r):
            print(r["status"])
            print(r["body"])
        Err(e): print(e)
    match http.post("http://{addr}/p", "abc"):
        Ok(r): print(r["status"])
        Err(e): print(e)
    match http.post_json("http://{addr}/j", "a1"):
        Ok(r): print(r["status"])
        Err(e): print(e)
    match http.put("http://{addr}/u", "a"):
        Ok(r): print(r["status"])
        Err(e): print(e)
    match http.patch("http://{addr}/q", "b"):
        Ok(r): print(r["status"])
        Err(e): print(e)
    match http.delete("http://{addr}/d"):
        Ok(r): print(r["status"])
        Err(e): print(e)
"#
    );
    let p = ghi(&d, "bay-method", &src);
    let a = chay(&p, false);
    let b = chay(&p, true);
    assert_eq!(a, b, "interp ≠ VM\n  interp: {a:?}\n  vm: {b:?}");
    assert_eq!(a.0, 0, "stderr: {}", a.2);
    assert_eq!(
        a.1, "1\n200\nok\n200\nok\n200\n200\n200\n200\n200\n",
        "stdout: {:?}",
        a.1
    );
    let raw = String::from_utf8_lossy(&log.lock().expect("log")).to_string();
    for (method, path) in [
        ("GET /g ", "/g"),
        ("POST /r ", "/r"),
        ("POST /p ", "/p"),
        ("POST /j ", "/j"),
        ("PUT /u ", "/u"),
        ("PATCH /q ", "/q"),
        ("DELETE /d ", "/d"),
    ] {
        assert!(raw.contains(method), "thiếu {path} trong log: {raw:?}");
    }
    assert!(
        raw.contains("Content-Length: 3\r\n") && raw.contains("\r\n\r\nabc"),
        "thân request POST phải lên dây: {raw:?}"
    );
}

/// **ST-843 §2** — timer hợp tác: task `sleep(3000)` bị `await_timeout(20)` trả `None` rồi
/// `cancel`; tổng thời gian ≪ 3 s (không block luồng, không chờ hết sleep).
#[test]
fn timer_await_timeout_va_cancel_giua_sleep() {
    let d = tam("timer");
    let src = r#"use std/time

async fn cham() -> int:
    time.sleep_ms(3000)
    2

async fn nhanh() -> int:
    1

fn main():
    let c = cham()
    let n = nhanh()
    print(await n)
    let t = nhanh()
    print(t.await_timeout(200))
    print(c.await_timeout(20))
    print(c.cancel())
    print(c.cancel())
"#;
    let p = ghi(&d, "timer", src);
    for vm in [false, true] {
        let t0 = Instant::now();
        let (code, out, err) = chay(&p, vm);
        let dt = t0.elapsed();
        assert_eq!(code, 0, "vm={vm} stderr: {err}");
        assert_eq!(out, "1\nSome(1)\nNone\ntrue\nfalse\n", "vm={vm}");
        assert!(
            dt < Duration::from_millis(1_500),
            "vm={vm}: mất {dt:?} — sleep 3 s không được chặn/cancel phải dừng timer"
        );
    }
}

/// **ST-953 (H4)** — client async coi 304 là không-thân (không treo chờ CL, không lỗi redirect).
#[test]
fn st953_h4_async_304_khong_than() {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = l.local_addr().expect("local_addr").to_string();
    std::thread::spawn(move || {
        for _ in 0..2 {
            if let Ok((mut s, _)) = l.accept() {
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let _ = s.write_all(
                    b"HTTP/1.1 304 Not Modified\r\nContent-Length: 4\r\nConnection: close\r\n\r\n",
                );
                let _ = s.shutdown(Shutdown::Both);
            }
        }
    });
    let d = tam("h4-304");
    let src = format!(
        r#"use std/http
fn main():
    match http.get_resp("http://{addr}/x"):
        Ok(r):
            print(r["status"])
            print(r["body"])
        Err(e): print("ERR:" + str(e))
"#
    );
    let p = ghi(&d, "h4-304", &src);
    for vm in [false, true] {
        let (code, out, err) = chay(&p, vm);
        assert_eq!(code, 0, "vm={vm} stderr: {err}");
        assert_eq!(out, "304\n\n", "vm={vm}: out={out:?} err={err}");
    }
}

/// **ST-984** — client async coi 204 là không-thân, không treo chờ CL.
#[test]
fn st984_h4_async_204_khong_than() {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = l.local_addr().expect("local_addr").to_string();
    std::thread::spawn(move || {
        for _ in 0..2 {
            if let Ok((mut s, _)) = l.accept() {
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let _ = s.write_all(
                    b"HTTP/1.1 204 No Content\r\nContent-Length: 7\r\nConnection: close\r\n\r\n",
                );
                let _ = s.shutdown(Shutdown::Both);
            }
        }
    });
    let d = tam("h4-204");
    let src = format!(
        r#"use std/http
fn main():
    match http.get_resp("http://{addr}/a"):
        Ok(r):
            print(r["status"])
            print(r["body"])
        Err(e): print("ERR:" + str(e))
"#
    );
    let p = ghi(&d, "h4-204", &src);
    for vm in [false, true] {
        let (code, out, err) = chay(&p, vm);
        assert_eq!(code, 0, "vm={vm} stderr: {err}");
        assert_eq!(out, "204\n\n", "vm={vm}: out={out:?} err={err}");
    }
}

/// **ST-998** — E2E async: server gửi `103 Early Hints` thành packet riêng rồi `200 OK`;
/// `http.get` và `http.get_resp` phải bỏ qua đáp tạm và trả thân đáp cuối trên cả hai engine.
#[test]
fn st998_async_1xx_tam_tren_socket_that() {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = l.local_addr().expect("local_addr").to_string();
    std::thread::spawn(move || {
        for _ in 0..4 {
            let Ok((mut s, _)) = l.accept() else { break };
            let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
            let mut buf = [0u8; 4096];
            let mut req = Vec::new();
            while req.len() < 65_536 && !req.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut buf) {
                    Ok(0) => break,
                    Ok(k) => req.extend_from_slice(&buf[..k]),
                    Err(_) => break,
                }
            }
            let _ = s.write_all(b"HTTP/1.1 103 Early Hints\r\nLink: </x>; rel=preload\r\n\r\n");
            let _ = s.flush();
            std::thread::sleep(Duration::from_millis(10));
            let _ =
                s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
            let _ = s.shutdown(Shutdown::Both);
        }
    });
    let d = tam("st998-1xx");
    let src = format!(
        r#"use std/http
async fn moc() -> int:
    1

fn main():
    print(await moc())
    match http.get("http://{addr}/a"):
        Ok(b): print(b)
        Err(e): print("ERR:" + str(e))
    match http.get_resp("http://{addr}/b"):
        Ok(r):
            print(r["status"])
            print(r["body"])
        Err(e): print("ERR:" + str(e))
"#
    );
    let p = ghi(&d, "st998-1xx", &src);
    for vm in [false, true] {
        let (code, out, err) = chay(&p, vm);
        assert_eq!(code, 0, "vm={vm} stderr: {err}");
        assert_eq!(out, "1\nok\n200\nok\n", "vm={vm}: out={out:?} err={err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
