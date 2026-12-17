// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-303 (VD-283)** — CLI dev: `vis new`, `vis doc`, `vis repl` trên Linux.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st303-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(d: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(d)
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn kiem_du_an(p: &Path) -> (i32, String, String) {
    let (c, o, e) = chay(p, &["check"]);
    assert_eq!(c, 0, "check stderr: {e}");
    assert!(o.contains("ok 1 -"), "{o}");
    let (c, o, e) = chay(p, &["test"]);
    assert_eq!(c, 0, "test stderr: {e}");
    assert!(o.contains("ok 1"), "{o}");
    let (c, o, e) = chay(p, &["run", "--no-strict-caps"]);
    assert_eq!(c, 0, "run stderr: {e}");
    assert_eq!(o, "hello from ViScript\n");
    (c, o, e)
}

#[test]
fn new_bin_du_an_chay_check_test_run() {
    let d = tam("new-bin");
    let (c, _o, e) = chay(&d, &["new", "proj", "--template", "bin"]);
    assert_eq!(c, 0, "new stderr: {e}");
    let p = d.join("proj");
    assert!(p.join("vis.toml").is_file());
    assert!(p.join("src/main.vis").is_file());
    assert!(p.join("tests/smoke.vis").is_file());
    assert!(p.join(".gitignore").is_file());
    kiem_du_an(&p);
    let (c, _o, e) = chay(&p, &["fmt", "--check"]);
    assert_eq!(c, 0, "fmt --check: {e}");
    // **ST-1263**: `vis test --lang en` không được coi `en` là đường dẫn làm mất default path.
    let (c, o, e) = chay(&p, &["test", "--no-strict-caps", "--lang", "en"]);
    assert_eq!(c, 0, "test --lang en không path: {o}{e}");
    assert!(o.contains("ok 1 - chao"), "default test path: {o}{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn new_lib_du_an_chay_check_test_run() {
    let d = tam("new-lib");
    let (c, _o, e) = chay(&d, &["new", "proj", "--template", "lib"]);
    assert_eq!(c, 0, "new stderr: {e}");
    let p = d.join("proj");
    assert!(p.join("vis.toml").is_file());
    assert!(p.join("src/lib.vis").is_file());
    assert!(p.join("src/greet.vis").is_file());
    let (c, o, e) = chay(&p, &["check"]);
    assert_eq!(c, 0, "check: {o}{e}");
    let (c, o, e) = chay(&p, &["test"]);
    assert_eq!(c, 0, "test: {o}{e}");
    assert!(o.contains("ok 1"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn new_tu_choi_thu_muc_ton_tai() {
    let d = tam("new-existing");
    std::fs::create_dir(d.join("co")).unwrap();
    let (c, _o, e) = chay(&d, &["new", "co"]);
    assert_eq!(c, 2);
    assert!(e.contains("đã tồn tại"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn new_tu_choi_template_la() {
    let d = tam("new-template");
    let (c, _o, e) = chay(&d, &["new", "proj", "--template", "la"]);
    assert_eq!(c, 2);
    assert!(e.contains("--template"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn doc_md_va_json_bang_cst() {
    let d = tam("doc");
    let src = "## Tài liệu hàm\n## Dòng hai\nfn cong(a: int, b: int) -> int:\n    a + b\n\n## Kiểu điểm\ntype Point:\n    x: int\n";
    std::fs::write(d.join("a.vis"), src).unwrap();
    let (c, o, e) = chay(&d, &["doc", "a.vis"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("Tài liệu hàm") && o.contains("Dòng hai"), "{o}");
    assert!(o.contains("fn cong") && o.contains("Kiểu điểm"), "{o}");
    let (c, o, e) = chay(&d, &["doc", "a.vis", "--format", "json"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.starts_with('{'), "{o}");
    assert!(o.contains(r#""items""#), "{o}");
    assert!(o.contains(r#""doc":["Tài liệu hàm","Dòng hai"]"#), "{o}");
    let (c, _o, e) = chay(&d, &["doc", "a.vis", "--format", "xml"]);
    assert_eq!(c, 2);
    assert!(e.contains("--format"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn doc_tu_choi_file_khong_ton_tai() {
    let d = tam("doc-missing");
    let (c, _o, e) = chay(&d, &["doc", "khong-co.vis"]);
    assert_eq!(c, 2);
    assert!(e.contains("không đọc được"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn repl_giu_trang_thai_va_rollback() {
    let d = tam("repl");
    let mut con = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&d)
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn repl");
    con.stdin
        .take()
        .unwrap()
        .write_all(
            b"let x = 1\nprint(x)\nlet y: int = \"s\"\nprint(x + 1)\n:type x\n:reset\nprint(2)\n:quit\n",
        )
        .unwrap();
    let o = con.wait_with_output().expect("repl");
    assert_eq!(o.status.code(), Some(0));
    let out = String::from_utf8_lossy(&o.stdout);
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(out.contains("1\n2\nint\n"), "stdout: {out}");
    assert!(out.trim_end().ends_with('2'), "stdout: {out}");
    assert!(err.contains("VS0412"), "stderr: {err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn repl_help_va_quit() {
    let d = tam("repl-help");
    let mut con = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&d)
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn repl");
    con.stdin
        .take()
        .unwrap()
        .write_all(b":help\n:quit\n")
        .unwrap();
    let o = con.wait_with_output().expect("repl");
    assert_eq!(o.status.code(), Some(0));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains(":type") && out.contains(":reset") && out.contains(":quit"));
    let _ = std::fs::remove_dir_all(&d);
}

fn chay_stdin(d: &Path, args: &[&str], input: &[u8]) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(d)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn vis");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input)
        .expect("bơm stdin");
    let o = child.wait_with_output().expect("chờ vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn cong_tu_do() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind :0");
    l.local_addr().expect("local_addr").port()
}

/// **ST-733a (VD-767)** — template `cli`: check/test + chạy thật với tham số.
#[test]
fn new_cli_template_chay_duoc() {
    let d = tam("new-cli");
    let (c, _o, e) = chay(&d, &["new", "proj", "--template", "cli"]);
    assert_eq!(c, 0, "{e}");
    let p = d.join("proj");
    let (c, o, e) = chay(&p, &["check"]);
    assert_eq!(c, 0, "check: {o}{e}");
    let (c, _o, e) = chay(&p, &["test"]);
    assert_eq!(c, 0, "test: {e}");
    let (c, o, e) = chay(
        &p,
        &[
            "run",
            "--no-strict-caps",
            "--",
            "--ten",
            "Minh",
            "--lan",
            "2",
        ],
    );
    assert_eq!(c, 0, "run: {e}");
    assert_eq!(o, "Chào Minh!\nChào Minh!\n");
    // **ST-742a (VD-776)**: lỗi tham số phải thoát **2** thật (template dùng `proc.exit`);
    // `return 2` của `main` không phải mã thoát.
    let (c, _o, e) = chay(&p, &["run", "--no-strict-caps", "--", "--lan", "abc"]);
    assert_eq!(c, 2, "tham số sai phải exit 2: {e}");
    assert!(e.contains("tham số"), "stderr phải có thông điệp: {e}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-733a (VD-767)** — template `etl`: đọc stdin, tổng/trung bình.
#[test]
fn new_etl_template_doc_stdin() {
    let d = tam("new-etl");
    let (c, _o, e) = chay(&d, &["new", "proj", "--template", "etl"]);
    assert_eq!(c, 0, "{e}");
    let p = d.join("proj");
    let (c, o, e) = chay(&p, &["check"]);
    assert_eq!(c, 0, "check: {o}{e}");
    let (c, _o, e) = chay(&p, &["test"]);
    assert_eq!(c, 0, "test: {e}");
    let (c, o, e) = chay_stdin(&p, &["run", "--no-strict-caps"], b"1\n2\n3\n");
    assert_eq!(c, 0, "run: {e}");
    assert!(o.contains("dòng: 3"), "{o}");
    assert!(o.contains("tổng: 6"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-733a (VD-767)** — template `http`: `serve_once` phục vụ `/health` rồi thoát 0.
#[test]
fn new_http_template_phuc_vu_health() {
    let d = tam("new-http");
    let (c, _o, e) = chay(&d, &["new", "proj", "--template", "http"]);
    assert_eq!(c, 0, "{e}");
    let p = d.join("proj");
    let (c, o, e) = chay(&p, &["check"]);
    assert_eq!(c, 0, "check: {o}{e}");
    let (c, _o, e) = chay(&p, &["test"]);
    assert_eq!(c, 0, "test: {e}");
    let port = cong_tu_do();
    let child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&p)
        .args([
            "run",
            "--no-cache",
            "--no-strict-caps",
            "--",
            &port.to_string(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn server");
    // **ST-740a**: không dò cổng bằng một kết nối riêng — `serve_once` chỉ phục vụ **một**
    // kết nối, nên kết nối dò có thể bị nhận (request rỗng) và server thoát trước request thật
    // (flake `ConnectionReset`). Gộp dò + request: nối, ghi, đọc trong cùng một lần thử.
    let han = Instant::now() + Duration::from_secs(5);
    let out = loop {
        let thu = (|| -> std::io::Result<String> {
            let mut s = TcpStream::connect(("127.0.0.1", port))?;
            s.write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")?;
            let mut out = String::new();
            s.read_to_string(&mut out)?;
            Ok(out)
        })();
        match thu {
            Ok(o) if o.starts_with("HTTP/1.1 ") => break o,
            Ok(_) => {}
            Err(_) => {}
        }
        assert!(
            Instant::now() < han,
            "không nhận được đáp HTTP trên cổng {port} trong 5 s"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(out.starts_with("HTTP/1.1 200 OK"), "{out}");
    assert!(out.contains("Content-Type: application/json"), "{out}");
    assert!(out.ends_with(r#"{"ok":true}"#), "{out}");
    let o = child.wait_with_output().expect("chờ server");
    assert_eq!(
        o.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(String::from_utf8_lossy(&o.stdout).contains("đã phục vụ 1 yêu cầu"));
    // **ST-742a (VD-776)**: cổng sai ⇒ `serve_once` Err ⇒ `proc.exit(2)` (không phải `return 2`).
    let (c, _o, e) = chay(&p, &["run", "--no-strict-caps", "--", "99999"]);
    assert_eq!(c, 2, "cổng sai phải exit 2: {e}");
    assert!(e.contains("lỗi"), "stderr phải có thông điệp: {e}");
    let _ = std::fs::remove_dir_all(&d);
}
