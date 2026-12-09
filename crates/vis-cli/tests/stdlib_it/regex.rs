// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 124 (VD-521)** — parity interp ≡ VM cho `std.regex` (regex-lite, thuần Rust).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn chay(engine: &str) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-regex-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("regex.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std.regex

fn main():
    print(regex.is_valid("\\d+"))
    print(regex.is_valid("("))
    match regex.find("\\d+", "a12b345"):
        Ok(v): print(v)
        Err(e): print("err")
    match regex.find_all("[a-z]+", "ab 12 cd"):
        Ok(xs): print(xs)
        Err(e): print("err")
    match regex.replace_first("\\s+", "a  b\tc", "-"):
        Ok(s): print(s)
        Err(e): print("err")
    match regex.replace_all("\\s+", "a  b\tc", "-"):
        Ok(s): print(s)
        Err(e): print("err")
    match regex.split("[,;]", "a,b;c"):
        Ok(xs): print(xs)
        Err(e): print("err")
"#,
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg(engine)
        .arg(&p)
        .output()
        .expect("chạy vis");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn regex_bay_ham_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    let dong: Vec<&str> = i.1.lines().collect();
    assert_eq!(
        dong,
        [
            "true",
            "false",
            "Some(12)",
            "[ab, cd]",
            "a-b\tc",
            "a-b-c",
            "[a, b, c]"
        ],
        "stdout:\n{}",
        i.1
    );
}
