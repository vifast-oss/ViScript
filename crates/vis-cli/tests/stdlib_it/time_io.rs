// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 121 (VD-518)** — parity interp ≡ VM cho `time.sleep_ms` + `io.read_stdin`.
//!
//! Cùng một stdin được bơm cho cả hai engine; sleep 20 ms chỉ kiểm biên lỏng `>= 15`,
//! không so thời gian tuyệt đối. `sleep 0` phải Ok ngay; âm/vượt trần phải Err dữ liệu.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn chay(engine: &str) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-time-io-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("time_io.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std.time
use std.io

fn main():
    match time.sleep_ms(0):
        Ok(_): print("sleep0 ok")
        Err(e): print("sleep0 err")
    let t = time.monotonic_ms()
    match time.sleep_ms(20):
        Ok(_): print("sleep20 ok")
        Err(e): print("sleep20 err")
    let d = time.monotonic_ms() - t
    print(d >= 15)
    match time.sleep_ms(-1):
        Ok(_): print("neg ok")
        Err(e): print("neg err")
    match time.sleep_ms(86400001):
        Ok(_): print("big ok")
        Err(e): print("big err")
    match io.read_stdin():
        Ok(s): print(s)
        Err(e): print("stdin err")
    match io.read_stdin():
        Ok(s): print(s == "")
        Err(e): print("stdin err2")
"#,
    )
    .expect("ghi tệp");
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg(engine)
        .arg(&p)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("chạy vis");
    child
        .stdin
        .as_mut()
        .expect("stdin pipe")
        .write_all("xin chào".as_bytes())
        .expect("bơm stdin");
    let o = child.wait_with_output().expect("chờ vis");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn sleep_va_read_stdin_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    let dong: Vec<&str> = i.1.lines().collect();
    assert_eq!(
        dong,
        [
            "sleep0 ok",
            "sleep20 ok",
            "true",
            "neg err",
            "big err",
            "xin chào",
            "true"
        ],
        "stdout:\n{}",
        i.1
    );
}
