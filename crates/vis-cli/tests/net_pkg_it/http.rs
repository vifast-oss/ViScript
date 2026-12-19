// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-64 (VD-100/VD-105)** — `std/http.get`/`get_timeout`: **giao thức HTTP nằm trong
//! `vis-interp`** (⇒ interp ↔ VM **cùng byte**, codegen không sửa), socket thô qua `NetHost`.
//!
//! 6 ca e2e + 1 ca đường mặc định, server **loopback thật** trong test Rust; mỗi ca chạy **cả hai
//! đường** (`run` và `run --vm --no-cache`) và so **từng byte**. Ca 1 thêm **cache hit** của `--vm`.
//! Sem **không** đổi (VD-105 (7): ca net/http nằm ở Rust).

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// **Chống flake**: ca timeout đo thời gian nên các ca trong binary này chạy **tuần tự** (chỉ giảm
/// nhiễu tài nguyên; **không** nới ngưỡng nào).
fn kho() -> std::sync::MutexGuard<'static, ()> {
    static KHO: Mutex<()> = Mutex::new(());
    KHO.lock().unwrap_or_else(|e| e.into_inner())
}

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-http-{tag}-{}", std::process::id()));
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

fn chay(p: &Path, vm: bool, no_cache: bool, explain: bool) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    } else if no_cache {
        c.arg("--no-cache");
    }
    if explain {
        c.arg("--explain-perms");
    }
    let o = c.arg(p).output().expect("chạy `vis run`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chạy **hai đường** + so byte (stdout/stderr/exit); trả kết quả interp.
fn ca(d: &Path, ten: &str, src: &str) -> (i32, String, String) {
    let p = ghi(d, ten, src);
    let a = chay(&p, false, false, false);
    let b = chay(&p, true, true, false);
    assert_eq!(
        a, b,
        "interp ≠ `--vm --no-cache`\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

/// Server loopback: mỗi kết nối đọc request tới `\r\n\r\n`, (tuỳ) ngủ `ngu_ms`, ghi `phan_hoi`,
/// đóng; ghi lại **mọi byte request** vào log chung. Trả `(127.0.0.1:<cổng>, log)`.
fn server(phan_hoi: Vec<u8>, so_ket_noi: usize, ngu_ms: u64) -> (String, Arc<Mutex<Vec<u8>>>) {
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
            log2.lock().expect("log").extend_from_slice(&req);
            if ngu_ms > 0 {
                std::thread::sleep(Duration::from_millis(ngu_ms));
            }
            let _ = s.write_all(&phan_hoi);
            let _ = s.shutdown(Shutdown::Both);
        }
    });
    (addr, log)
}

/// Dựng phản hồi HTTP/1.1 với `Content-Length` **tường minh**.
fn dap_ung(status: &str, body: &[u8], cl: usize) -> Vec<u8> {
    let mut r = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {cl}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n"
    )
    .into_bytes();
    r.extend_from_slice(body);
    r
}

/// Chương trình in **body** (Ok) hoặc **thông điệp lỗi** (Err) — không nối chuỗi.
fn chuong_trinh(url: &str) -> String {
    format!(
        "use std/http\n\
         match http.get(\"{url}\"):\n\
         \x20   Ok(s): print(s)\n\
         \x20   Err(e): print(e)\n"
    )
}

/// Ca 1 — HTTP 200: body UTF-8 **đúng từng byte**; thêm nhánh `--vm` **cache hit**.
#[test]
fn http_200_byte() {
    let _k = kho();
    let d = tam("200");
    let body = "chào 😀".as_bytes().to_vec();
    let cl = body.len();
    // 4 lần chạy: interp, vm --no-cache, vm (cache lần 1), vm (cache hit).
    let (addr, _log) = server(dap_ung("200 OK", &body, cl), 4, 0);
    let (code, out, err) = ca(&d, "ok", &chuong_trinh(&format!("http://{addr}/chao")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "chào 😀\n", "body phải đúng từng byte: {out:?}");
    let p = d.join("ok.vis");
    for i in 0..2 {
        let hit = chay(&p, true, false, false);
        assert_eq!(hit.0, 0, "cache lần {i}: exit {}", hit.0);
        assert_eq!(hit.1, "chào 😀\n", "cache lần {i}: stdout {:?}", hit.1);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 2 — HTTP 404 ⇒ `Err` chứa `404`, **exit 0** (lỗi HTTP là dữ liệu `Err`).
#[test]
fn http_404() {
    let _k = kho();
    let d = tam("404");
    let (addr, _log) = server(dap_ung("404 Not Found", b"", 0), 2, 0);
    let (code, out, err) = ca(&d, "nf", &chuong_trinh(&format!("http://{addr}/khong")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out.trim_end(), "HTTP 404", "stdout: {out:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 3 — `get_timeout(url, 80)` với server ngủ 300 ms ⇒ `Err` "quá thời gian", **≤ 400 ms**/đường.
#[test]
fn http_het_gio() {
    let _k = kho();
    let d = tam("timeout");
    let (addr, _log) = server(dap_ung("200 OK", b"muon", 4), 2, 300);
    let src = format!(
        "use std/http\n\
         match http.get_timeout(\"http://{addr}/\", 80):\n\
         \x20   Ok(s): print(s)\n\
         \x20   Err(e): print(e)\n"
    );
    let p = ghi(&d, "timeout", &src);
    for vm in [false, true] {
        let t0 = Instant::now();
        let (code, out, err) = chay(&p, vm, true, false);
        let dt = t0.elapsed();
        assert_eq!(code, 0, "vm={vm}: stderr: {err}");
        assert!(
            out.contains("quá thời gian"),
            "vm={vm}: phải báo quá thời gian, stdout: {out:?}"
        );
        assert!(
            dt.as_millis() <= 400,
            "vm={vm}: **treo** {dt:?} — phải ≤ 400 ms"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 4 — cổng đóng ⇒ `Err` "bị từ chối", exit 0.
#[test]
fn http_tu_choi() {
    let _k = kho();
    let d = tam("refused");
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().expect("addr").to_string();
    drop(l);
    let (code, out, err) = ca(&d, "refused", &chuong_trinh(&format!("http://{addr}/")));
    assert_eq!(code, 0, "exit phải 0; stderr: {err}");
    assert!(out.contains("bị từ chối"), "stdout: {out:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 5 — giới hạn: phản hồi 8 MiB + 1 ⇒ `Err` cap (không OOM); `Content-Length` lớn hơn body thật
/// ⇒ `Err` (không treo).
#[test]
fn http_gioi_han() {
    let _k = kho();
    let d = tam("cap");
    // 5a: `Content-Length` 8 MiB + 1 ⇒ server **không cần** gửi hết body; client phải từ chối sớm.
    let cl = 8 * 1024 * 1024 + 1;
    let (addr, _log) = server(dap_ung("200 OK", b"", cl), 2, 0);
    let (code, out, err) = ca(&d, "cap", &chuong_trinh(&format!("http://{addr}/to")));
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains("8 MiB") || out.contains("giới hạn"),
        "phải báo vượt giới hạn: {out:?}"
    );
    // 5b: `Content-Length: 1000` nhưng chỉ gửi 3 byte rồi đóng ⇒ `Err`, **không treo**.
    let (addr2, _log2) = server(dap_ung("200 OK", b"abc", 1000), 2, 0);
    let t0 = Instant::now();
    let (code2, out2, err2) = ca(&d, "cut", &chuong_trinh(&format!("http://{addr2}/cut")));
    let dt = t0.elapsed();
    assert_eq!(code2, 0, "stderr: {err2}");
    assert!(
        out2.contains("Content-Length") || out2.contains("đóng"),
        "phải báo thiếu body: {out2:?}"
    );
    assert!(dt.as_millis() <= 2_000, "cut: **treo** {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

// ===== ST-345a (VD-351, #25): cap header 64 KiB — dấu kết có thể nằm sau 64 KiB =====

/// Dựng phản hồi có **khối header đúng `tong` byte** (không gồm `\r\n\r\n`), body `hi`.
/// `tong` là vị trí `tim_header` trả về ⇒ test sát biên `MAX_HEADER` không phụ thuộc độ dài chuỗi.
/// HTTP/2 đã chặn đúng ở `h2_core.rs:105` (test `h2_header_sat_cap_va_vuot`); ở đây khoá parity
/// interp ≡ VM cho HTTP/1.1.
fn dap_ung_header_co_dung(tong: usize) -> Vec<u8> {
    let base = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nX-Big: ";
    let pad = tong.checked_sub(base.len()).expect("header quá ngắn");
    let mut r = Vec::with_capacity(tong + 6);
    r.extend_from_slice(base);
    r.extend(std::iter::repeat_n(b'a', pad));
    r.extend_from_slice(b"\r\n\r\nhi");
    debug_assert_eq!(r.windows(4).position(|w| w == b"\r\n\r\n"), Some(tong));
    r
}

/// **ST-345a**: header 65 537 / 70 000 byte phải bị chặn dù dấu `\r\n\r\n` nằm ở lần đọc thứ 5
/// (read 16 KiB ⇒ sau 4 lần `du.len()` đúng 65 536, nhánh `> MAX_HEADER` cũ không chạm).
/// Header đúng 64 KiB và 60 000 byte vẫn trả body `hi`. `ca()` so interp ≡ VM byte-bằng.
#[test]
fn http_header_cap_64kib() {
    let _k = kho();
    let d = tam("header-cap");
    for (tag, tong, vuot) in [
        ("duoi", 60_000, false),
        ("sat", 64 * 1024, false),
        ("vuot-1", 64 * 1024 + 1, true),
        ("vuot-70000", 70_000, true),
    ] {
        let (addr, _log) = server(dap_ung_header_co_dung(tong), 2, 0);
        let (code, out, err) = ca(&d, tag, &chuong_trinh(&format!("http://{addr}/x")));
        assert_eq!(code, 0, "{tag}: stderr: {err}");
        if vuot {
            assert!(
                out.contains("header quá lớn") && out.contains("65536"),
                "{tag}: phải báo cap header 64 KiB, stdout: {out:?}"
            );
        } else {
            assert_eq!(out, "hi\n", "{tag}: header hợp lệ vẫn trả body: {out:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-345a**: đường `HEAD` (sync `head_mot`) cùng cap — header vượt 64 KiB phải `Err`, header
/// đúng cap vẫn trả `200`; không đọc thân giả. `ca()` so interp ≡ VM byte-bằng.
#[test]
fn http_head_header_cap_64kib() {
    let _k = kho();
    let d = tam("head-header-cap");
    for (tag, tong, vuot) in [("sat", 64 * 1024, false), ("vuot-1", 64 * 1024 + 1, true)] {
        let (addr, _log) = server(dap_ung_header_co_dung(tong), 2, 0);
        let src = format!(
            "use std/http\n\
             match http.head(\"http://{addr}/x\"):\n\
             \x20   Ok(m): print(m[\"status\"])\n\
             \x20   Err(e): print(e)\n"
        );
        let (code, out, err) = ca(&d, &format!("head-{tag}"), &src);
        assert_eq!(code, 0, "{tag}: stderr: {err}");
        if vuot {
            assert!(
                out.contains("header quá lớn") && out.contains("65536"),
                "{tag}: HEAD phải báo cap header 64 KiB, stdout: {out:?}"
            );
        } else {
            assert_eq!(
                out, "200\n",
                "{tag}: HEAD header hợp lệ vẫn trả 200: {out:?}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 6 — sai kiểu `http.get(42)` ⇒ **`VS0412` tĩnh**; thiếu `use std/http` ⇒ **`VS0301` tĩnh**
/// (**ST-327d/#24**): `vis check` TAP + exit 1, `vis run` (cả `--vm --no-cache`) exit 2, cùng mã.
/// Trước ST-327d: `check` exit 0 (permissive), `run` trap `VS0501` exit 101.
#[test]
fn http_sai_kieu() {
    let _k = kho();
    let d = tam("type");
    let p = ghi(&d, "sai-kieu", "use std/http\nprint(http.get(42))\n");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("vis check");
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code(), Some(1), "stdout: {out}");
    assert!(
        out.contains("VS0412") && out.contains("cần `str`"),
        "phải là lỗi **kiểu** VS0412: {out}"
    );
    // **ST-327d/#24**: thiếu `use std/http` ⇒ `VS0301` tĩnh, `check`/`run` cùng chẩn đoán.
    let p2 = ghi(&d, "thieu-use", "print(http.get(\"http://127.0.0.1:1\"))\n");
    let o2 = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p2)
        .output()
        .expect("vis check");
    let out2 = String::from_utf8_lossy(&o2.stdout).to_string();
    assert_eq!(o2.status.code(), Some(1), "stdout: {out2}");
    assert!(
        out2.contains("VS0301") && out2.contains("std/http"),
        "check phải báo module `std/http` chưa được `use`: {out2}"
    );
    for flags in [&["--interp"][..], &[][..], &["--no-cache"][..]] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
        cmd.arg("run").arg("--no-strict-caps").args(flags);
        let o3 = cmd.arg(&p2).output().expect("vis run");
        let err3 = String::from_utf8_lossy(&o3.stderr).to_string();
        // Lỗi tĩnh (có mã VS0301) ⇒ **exit 2** (VD-216), không còn trap VS0501/exit 101.
        assert_eq!(o3.status.code(), Some(2), "stderr: {err3}");
        assert!(
            err3.contains("VS0301") && err3.contains("std/http"),
            "run phải cùng chẩn đoán `check` (VS0301): {err3}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 7 — đường mặc định `/`, request đúng dạng + `Host` + `Connection: keep-alive`; `--explain-perms`
/// in `NET http GET 127.0.0.1:…`.
#[test]
fn http_duong_mac_dinh() {
    let _k = kho();
    let d = tam("path");
    let (addr, log) = server(dap_ung("200 OK", b"ok", 2), 2, 0);
    let src = format!(
        "use std/http\n\
         match http.get(\"http://{addr}\"):\n\
         \x20   Ok(s): print(s)\n\
         \x20   Err(e): print(e)\n"
    );
    let p = ghi(&d, "mac-dinh", &src);
    let a = chay(&p, false, false, true);
    let b = chay(&p, true, true, true);
    assert_eq!(a.0, 0, "interp: {:?}", a.2);
    assert_eq!(a.1, "ok\n");
    assert_eq!(a, b, "hai đường phải cùng byte (cả stderr)");
    assert!(
        a.2.contains("NET http GET 127.0.0.1"),
        "stderr phải có `NET http GET 127.0.0.1`: {:?}",
        a.2
    );
    let req = String::from_utf8_lossy(&log.lock().expect("log")).to_string();
    assert!(
        req.starts_with("GET / HTTP/1.1\r\n"),
        "dòng request đầu: {:?}",
        req.lines().next()
    );
    assert!(
        req.contains(&format!("Host: {addr}\r\n")),
        "thiếu Host: {req:?}"
    );
    assert!(
        req.contains("Connection: keep-alive\r\n"),
        "thiếu Connection: keep-alive: {req:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 8 — **path + query**: `http://host/a/b?x=1&y=2` ⇒ request line đúng
/// `GET /a/b?x=1&y=2 HTTP/1.1`; body server trả về nguyên vẹn.
#[test]
fn http_path_query() {
    let _k = kho();
    let d = tam("path-query");
    let (addr, log) = server(dap_ung("200 OK", b"ok", 2), 2, 0);
    let (code, out, err) = ca(
        &d,
        "path-query",
        &chuong_trinh(&format!("http://{addr}/a/b?x=1&y=2")),
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "ok\n", "stdout: {out:?}");
    let req = String::from_utf8_lossy(&log.lock().expect("log")).to_string();
    assert!(
        req.starts_with("GET /a/b?x=1&y=2 HTTP/1.1\r\n"),
        "request line: {:?}",
        req.lines().next()
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 9 — body **rỗng**: `204 No Content` + `Content-Length: 0` ⇒ `Ok("")`, không lỗi.
#[test]
fn http_body_rong() {
    let _k = kho();
    let d = tam("rong");
    let (addr, _log) = server(dap_ung("204 No Content", b"", 0), 2, 0);
    let src = format!(
        "use std/http\n\
         match http.get(\"http://{addr}/rong\"):\n\
         \x20   Ok(s): print(\"({{s}})\")\n\
         \x20   Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "rong", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "()\n", "body rỗng phải `Ok(\"\")`, stdout: {out:?}");
    let _ = std::fs::remove_dir_all(&d);
}

// ===== ST-104: chunked + redirect + Content-Length không đóng + timeout đọc =====

/// Server loopback trả lời **theo request path** (f nhận `(request, addr)`); mỗi kết nối đọc header
/// rồi ghi phản hồi; đóng sau khi ghi. Đủ `so` kết nối.
fn server_theo_duong(so: usize, f: impl Fn(&str, &str) -> Vec<u8> + Send + 'static) -> String {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().expect("addr").to_string();
    let addr2 = addr.clone();
    std::thread::spawn(move || {
        for _ in 0..so {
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
            let r = f(&String::from_utf8_lossy(&req), &addr2);
            let _ = s.write_all(&r);
            let _ = s.shutdown(Shutdown::Both);
        }
    });
    addr
}

fn dap_chunked(chunks: &[(&str, &[u8])]) -> Vec<u8> {
    let mut r =
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_vec();
    for (ext, body) in chunks {
        r.extend_from_slice(format!("{:x}{ext}\r\n", body.len()).as_bytes());
        r.extend_from_slice(body);
        r.extend_from_slice(b"\r\n");
    }
    r.extend_from_slice(b"0\r\n\r\n");
    r
}

fn dap_302(loc: &str) -> Vec<u8> {
    format!("HTTP/1.1 302 Found\r\nLocation: {loc}\r\nContent-Length: 0\r\n\r\n").into_bytes()
}

/// (a) chunked 3 chunk `"a"`,`"bc"`,`"def"` ⇒ `abcdef`.
#[test]
fn http_chunked_ba_chunk() {
    let _k = kho();
    let d = tam("chunked");
    let addr = server_theo_duong(2, |_, _| {
        dap_chunked(&[("", b"a"), ("", b"bc"), ("", b"def")])
    });
    let (code, out, err) = ca(&d, "chunked", &chuong_trinh(&format!("http://{addr}/")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "abcdef\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (b) chunk mở rộng `<hex>;ext=1` ⇒ bỏ phần mở rộng, ghép đúng.
#[test]
fn http_chunked_co_mo_rong() {
    let _k = kho();
    let d = tam("chunk-ext");
    let addr = server_theo_duong(2, |_, _| dap_chunked(&[(";ext=1", b"aa"), (";x=y", b"bb")]));
    let (code, out, err) = ca(&d, "ext", &chuong_trinh(&format!("http://{addr}/")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "aabb\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (c) redirect **tuyệt đối** 1 lần `/a` → `http://addr/b` ⇒ body `abs`.
#[test]
fn http_redirect_tuyet_doi() {
    let _k = kho();
    let d = tam("redir-abs");
    let addr = server_theo_duong(4, |req, addr| {
        if req.starts_with("GET /a ") {
            dap_302(&format!("http://{addr}/b"))
        } else {
            dap_ung("200 OK", b"abs", 3)
        }
    });
    let (code, out, err) = ca(&d, "abs", &chuong_trinh(&format!("http://{addr}/a")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "abs\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (d) redirect **tương đối** 2 lần `/a` → `/b` → `/c` ⇒ `rel`.
#[test]
fn http_redirect_tuong_doi_hai_lan() {
    let _k = kho();
    let d = tam("redir-rel");
    let addr = server_theo_duong(6, |req, _| {
        if req.starts_with("GET /a ") {
            dap_302("/b")
        } else if req.starts_with("GET /b ") {
            dap_302("/c")
        } else {
            dap_ung("200 OK", b"rel", 3)
        }
    });
    let (code, out, err) = ca(&d, "rel", &chuong_trinh(&format!("http://{addr}/a")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "rel\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (e) redirect vòng lặp: theo tối đa 5, lần thứ 6 ⇒ lỗi “quá 5 lần chuyển hướng”.
#[test]
fn http_redirect_qua_5_loi() {
    let _k = kho();
    let d = tam("redir-loop");
    let addr = server_theo_duong(12, |_, _| dap_302("/loop"));
    let p = ghi(&d, "loop", &chuong_trinh(&format!("http://{addr}/loop")));
    let (code, out, err) = chay(&p, false, false, false);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("quá 5 lần chuyển hướng"), "stdout: {out:?}");
    let vm = chay(&p, true, true, false);
    assert_eq!((code, out, err), vm, "hai đường phải cùng byte");
    let _ = std::fs::remove_dir_all(&d);
}

/// (f) `Content-Length` nhưng server **không đóng** ⇒ đọc đúng N byte rồi trả (không treo).
#[test]
fn http_content_length_khong_dong_connection() {
    let _k = kho();
    let d = tam("cl-hold");
    // Server ghi 3 byte, giữ kết nối 1,5 s (không shutdown); client phải trả ngay sau 3 byte.
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().expect("addr").to_string();
    std::thread::spawn(move || {
        for _ in 0..2 {
            let Ok((mut s, _)) = l.accept() else { break };
            std::thread::spawn(move || {
                let _ = s.set_read_timeout(Some(Duration::from_millis(1_000)));
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let _ = s.write_all(&dap_ung("200 OK", b"abc", 3));
                std::thread::sleep(Duration::from_millis(1_500));
            });
        }
    });
    let p = ghi(&d, "cl", &chuong_trinh(&format!("http://{addr}/")));
    for vm in [false, true] {
        let t0 = Instant::now();
        let (code, out, err) = chay(&p, vm, true, false);
        let dt = t0.elapsed();
        assert_eq!(code, 0, "vm={vm}: stderr: {err}");
        assert_eq!(out, "abc\n", "vm={vm}: {out:?}");
        assert!(dt.as_millis() < 1_200, "vm={vm}: treo {dt:?} chờ đóng");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// (g) server nhận request nhưng **không trả lời** ⇒ lỗi rõ trong **< 3 s**, mỗi đường.
#[test]
fn http_server_im_lang_timeout_duoi_3s() {
    let _k = kho();
    let d = tam("silent");
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().expect("addr").to_string();
    std::thread::spawn(move || {
        for _ in 0..2 {
            let Ok((mut s, _)) = l.accept() else { break };
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            std::thread::sleep(Duration::from_millis(3_000));
        }
    });
    let p = ghi(&d, "silent", &chuong_trinh(&format!("http://{addr}/")));
    for vm in [false, true] {
        let t0 = Instant::now();
        let (code, out, _err) = chay(&p, vm, true, false);
        let dt = t0.elapsed();
        assert_eq!(code, 0, "vm={vm}");
        assert!(
            out.contains("quá thời gian"),
            "vm={vm}: phải báo timeout, stdout {out:?}"
        );
        assert!(dt.as_millis() < 3_000, "vm={vm}: treo {dt:?} (≥ 3 s)");
    }
    let _ = std::fs::remove_dir_all(&d);
}

// ===== ST-109: Location đầy đủ + HEAD =====

/// (a) `Location: /a/b/../c?x=1` ⇒ chuẩn hoá `/a/c?x=1` (bỏ `.`/`..`).
#[test]
fn http_location_chuan_hoa_dotdot() {
    let _k = kho();
    let d = tam("loc-dotdot");
    let addr = server_theo_duong(4, |req, _| {
        if req.starts_with("GET /start ") {
            dap_302("/a/b/../c?x=1")
        } else if req.starts_with("GET /a/c?x=1 ") {
            dap_ung("200 OK", b"dot", 3)
        } else {
            dap_ung("200 OK", b"sai", 3)
        }
    });
    let (code, out, err) = ca(&d, "dot", &chuong_trinh(&format!("http://{addr}/start")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "dot\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (b) `Location: ?y=2` ⇒ giữ path cũ + query mới.
#[test]
fn http_location_query_only() {
    let _k = kho();
    let d = tam("loc-query");
    let addr = server_theo_duong(4, |req, _| {
        if req.starts_with("GET /q?old=1 ") {
            dap_302("?y=2")
        } else if req.starts_with("GET /q?y=2 ") {
            dap_ung("200 OK", b"query", 5)
        } else {
            dap_ung("200 OK", b"sai", 3)
        }
    });
    let (code, out, err) = ca(
        &d,
        "query",
        &chuong_trinh(&format!("http://{addr}/q?old=1")),
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "query\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (c) `Location: #f` ⇒ bỏ fragment, cùng URL ⇒ **dừng**, trả mã gốc `302` (không vòng).
#[test]
fn http_location_fragment_dung() {
    let _k = kho();
    let d = tam("loc-frag");
    let addr = server_theo_duong(2, |_, _| dap_302("#f"));
    let (code, out, err) = ca(&d, "frag", &chuong_trinh(&format!("http://{addr}/a")));
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "HTTP 302\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// Server ghi header + thân giả rồi **giữ kết nối** (HEAD không được đọc thân).
fn server_thân_giả_giu(so: usize, resp: Vec<u8>, giu_ms: u64) -> String {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().expect("addr").to_string();
    std::thread::spawn(move || {
        for _ in 0..so {
            let Ok((mut s, _)) = l.accept() else { break };
            let r = resp.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let _ = s.write_all(&r);
                std::thread::sleep(Duration::from_millis(giu_ms));
            });
        }
    });
    addr
}

/// (d) `HEAD` với thân giả + `Content-Length` lớn ⇒ chỉ đọc header, 2 lần liên tiếp nhanh.
#[test]
fn http_head_khong_doc_than() {
    let _k = kho();
    let d = tam("head-body");
    let mut resp = b"HTTP/1.1 200 OK\r\nContent-Length: 999999\r\nX-Test: yes\r\n\r\n".to_vec();
    resp.extend_from_slice(&vec![b'X'; 1_000]);
    let addr = server_thân_giả_giu(4, resp, 1_500);
    let src = format!(
        "use std/http\n\
         match http.head(\"http://{addr}/x\"):\n\
         \x20   Ok(m):\n\
         \x20       print(m[\"status\"])\n\
         \x20       print(m[\"headers\"][\"x-test\"])\n\
         \x20   Err(e): print(e)\n\
         match http.head(\"http://{addr}/x\"):\n\
         \x20   Ok(m): print(m[\"status\"])\n\
         \x20   Err(e): print(e)\n"
    );
    let p = ghi(&d, "head", &src);
    for vm in [false, true] {
        let t0 = Instant::now();
        let (code, out, err) = chay(&p, vm, true, false);
        let dt = t0.elapsed();
        assert_eq!(code, 0, "vm={vm}: stderr {err}");
        assert_eq!(out, "200\nyes\n200\n", "vm={vm}: {out:?}");
        assert!(dt.as_millis() < 1_200, "vm={vm}: HEAD chờ thân {dt:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// (e) `HEAD` + 302 ⇒ **không** theo redirect (đúng tài liệu “redirect chỉ GET”), trả 302 + Location.
#[test]
fn http_head_khong_theo_redirect() {
    let _k = kho();
    let d = tam("head-redir");
    let addr = server_theo_duong(2, |_, _| dap_302("/b"));
    let src = format!(
        "use std/http\n\
         match http.head(\"http://{addr}/a\"):\n\
         \x20   Ok(m):\n\
         \x20       print(m[\"status\"])\n\
         \x20       print(m[\"headers\"][\"location\"])\n\
         \x20   Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "hredir", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "302\n/b\n");
    let _ = std::fs::remove_dir_all(&d);
}

// ===== VD-250 / ST-265 (#148): deadline DUY NHẤT cho toàn bộ http.get (connect + mọi hop + đọc) =====

/// **ST-265 (VD-250, OPTION A)**: `get_timeout` phải dùng **một** deadline monotonic cho toàn bộ
/// lời gọi — connect + **mọi** hop redirect + mọi lần đọc. Trước fix, `http_get` cấp cho mỗi hop
/// một deadline/connect **mới** (`net.rs:319,321`) nên chain 4 hop có thể tốn ~4× timeout.
///
/// Server ngủ **250 ms ở mỗi hop** (kể cả 3 hop redirect lẫn hop cuối), timeout 300 ms: mỗi hop
/// riêng lẻ vẫn kịp (250 < 300) nên code cũ trả `Ok("done")` sau ~1000 ms; code đúng phải cắt ở
/// ~1× timeout (300 ms) và báo "quá thời gian". Ngưỡng 700 ms **rất rộng** (chống flake) nhưng vẫn
/// thấp hơn 1000 ms ⇒ phân biệt được hai hành vi. Loopback + sleep cố định, không TLS/không HTTP2.
///
/// **ST-408a (VD-475)**: đo thời gian **bên trong** chương trình ViScript bằng `std/time.monotonic_ms()`
/// để loại bỏ nhiễu `CreateProcess`/spawn `vis.exe` trên Windows (350–900 ms). Trần ngoài process giữ
/// rất rộng (15_000 ms) chỉ để chống treo thật.
#[test]
fn http148_timeout_mot_deadline_qua_moi_hop_redirect() {
    let _k = kho();
    let d = tam("timeout-redir");
    let addr = server_theo_duong(8, |req, _| {
        std::thread::sleep(Duration::from_millis(250));
        if req.starts_with("GET /a ") {
            dap_302("/b")
        } else if req.starts_with("GET /b ") {
            dap_302("/c")
        } else if req.starts_with("GET /c ") {
            dap_302("/d")
        } else {
            dap_ung("200 OK", b"done", 4)
        }
    });
    let src = format!(
        "use std/http\n\
         use std/time\n\
         let t0 = time.monotonic_ms()\n\
         match http.get_timeout(\"http://{addr}/a\", 300):\n\
         \x20   Ok(s): print(s)\n\
         \x20   Err(e): print(e)\n\
         print(time.monotonic_ms() - t0)\n"
    );
    let p = ghi(&d, "timeout-redir", &src);
    for vm in [false, true] {
        let t0 = Instant::now();
        let (code, out, err) = chay(&p, vm, true, false);
        let wall = t0.elapsed();
        assert_eq!(code, 0, "vm={vm}: stderr: {err}");
        let mut dong = out.lines();
        let dong1 = dong.next().unwrap_or_default();
        let dong2 = dong.next().unwrap_or_default();
        let dt_ms: u128 = dong2
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("vm={vm}: dòng 2 phải là số ms đo nội bộ, stdout: {out:?}"));
        assert!(
            dong1.contains("quá thời gian"),
            "vm={vm}: chain redirect phải hết giờ trong ~1× timeout, stdout: {out:?}"
        );
        assert!(
            dt_ms < 700,
            "vm={vm}: **treo** {dt_ms} ms — deadline phải dùng chung cho mọi hop (≤ ~700 ms; code cũ ~1000 ms), stdout: {out:?}"
        );
        assert!(
            wall.as_millis() < 15_000,
            "vm={vm}: treo thật ngoài process {wall:?}, stdout: {out:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

// ===== VD-292 §2.1 (ST-316a): `res.headers` map last-wins + cookie jar đủ 2 `Set-Cookie` =====

/// Giá trị header đầu tiên của `ten` trong request thô (tên không phân biệt hoa thường).
fn header_cua<'a>(req: &'a str, ten: &str) -> Option<&'a str> {
    req.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.eq_ignore_ascii_case(ten) {
            Some(v.trim())
        } else {
            None
        }
    })
}

/// **ST-316a (VD-292 §2.1)** — server gửi **hai** header `Set-Cookie` (`a=1`, `b=2`):
/// - `res.headers` là `map[str, str]` (bất biến `VisMap`, `VD-242`) ⇒ khoá `set-cookie`
///   **last-wins**: giá trị phải là của header **thứ hai** (`b=2`), không phải `a=1`;
/// - cookie jar nội bộ đọc **toàn bộ** `Vec` `Set-Cookie` thô ⇒ request kế tiếp (`http.get`)
///   phải gửi lại **cả hai** cookie — đây là lý do hợp đồng last-wins không phá cookie.
#[test]
fn http_head_hai_set_cookie_map_last_wins_jar_du_hai() {
    let _k = kho();
    let d = tam("head-2-set-cookie");
    let thay = Arc::new(Mutex::new(Vec::<String>::new()));
    let thay2 = Arc::clone(&thay);
    // 4 kết nối: interp + `--vm --no-cache`, mỗi đường 2 request (HEAD rồi GET).
    let addr = server_theo_duong(4, move |req, _| {
        thay2.lock().expect("log").push(req.to_string());
        if req.starts_with("HEAD /mot ") {
            b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nSet-Cookie: a=1; Path=/\r\n\
              Set-Cookie: b=2; Path=/\r\nConnection: close\r\n\r\n"
                .to_vec()
        } else if req.starts_with("GET /hai ") {
            dap_ung("200 OK", b"hai", 3)
        } else {
            dap_ung("500 Internal Server Error", b"", 0)
        }
    });
    let src = format!(
        "use std/http\n\
         match http.head(\"http://{addr}/mot\"):\n\
         \x20   Ok(m):\n\
         \x20       print(m[\"status\"])\n\
         \x20       print(m[\"headers\"][\"set-cookie\"])\n\
         \x20   Err(e): print(e)\n\
         match http.get(\"http://{addr}/hai\"):\n\
         \x20   Ok(s): print(s)\n\
         \x20   Err(e): print(e)\n"
    );
    let (code, out, err) = ca(&d, "hai-set-cookie", &src);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(
        out, "200\nb=2; Path=/\nhai\n",
        "res.headers[set-cookie] phải last-wins (header thứ hai) và jar gửi lại đủ hai cookie: {out:?}"
    );
    let logs = thay.lock().expect("log");
    assert_eq!(
        logs.len(),
        4,
        "2 đường × 2 request, thực tế {}:",
        logs.len()
    );
    for (i, cap) in logs.chunks(2).enumerate() {
        assert!(cap[0].starts_with("HEAD /mot "), "lượt {i}: {:?}", cap[0]);
        assert_eq!(
            header_cua(&cap[0], "cookie"),
            None,
            "lượt {i}: request đầu chưa có cookie"
        );
        assert!(cap[1].starts_with("GET /hai "), "lượt {i}: {:?}", cap[1]);
        assert_eq!(
            header_cua(&cap[1], "cookie"),
            Some("a=1; b=2"),
            "lượt {i}: jar phải gửi đủ CẢ HAI cookie"
        );
    }
    drop(logs);
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1432 (VD-1028)** — `VIS_SSRF_GUARD=1` chặn kết nối nội bộ/loopback trước khi mở socket:
/// `http.get_timeout` http:// (qua `chi_loopback`) và https:// (qua TLS resolve/pinning) đều trả
/// `Err(Error)` kind `network`/`http.get_timeout` với thông điệp `SSRF guard`, parity interp≡VM.
#[test]
fn st1432_ssrf_guard_chan_loopback_http_va_https() {
    let _k = kho();
    let d = tam("ssrf-guard");
    let src = r#"use std/http
fn main():
    match http.get_timeout("http://127.0.0.1:1/", 100):
        Ok(_): print("ok-http")
        Err(e): print("http|" + e.kind + "|" + e.code + "|" + str(e.message.contains("SSRF guard")))
    match http.get_timeout("https://127.0.0.1:1/", 100):
        Ok(_): print("ok-https")
        Err(e): print("https|" + e.kind + "|" + e.code + "|" + str(e.message.contains("SSRF guard")))
"#;
    let p = ghi(&d, "ssrf", src);
    for vm in [false, true] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.arg("run")
            .arg("--no-strict-caps")
            .env("VIS_SSRF_GUARD", "1");
        if !vm {
            c.arg("--interp");
        }
        let o = c.arg(&p).output().expect("chạy vis");
        assert_eq!(
            o.status.code(),
            Some(0),
            "vm={vm}: stderr={}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "http|network|http.get_timeout|true\nhttps|network|http.get_timeout|true\n",
            "vm={vm}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
