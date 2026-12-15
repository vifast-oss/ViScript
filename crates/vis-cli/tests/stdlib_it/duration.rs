// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 127 (VD-524)** — parity interp ≡ VM cho `time.parse_duration`/`format_duration`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-duration");
    let p: PathBuf = d.0.join("duration.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/time

fn main():
    match time.parse_duration("1h30m"):
        Ok(ms): print(ms)
        Err(e): print("err")
    match time.format_duration(3661001):
        Ok(s): print(s)
        Err(e): print("err")
    match time.parse_duration("1.5s"):
        Ok(ms): print("bad")
        Err(e): print("err")
    match time.parse_duration("1 h 30 m"):
        Ok(ms): print(ms)
        Err(e): print("err")
"#,
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn duration_hai_ham_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "5400000\n1h1m1s1ms\nerr\n5400000\n",
        "stdout không khớp"
    );
}
