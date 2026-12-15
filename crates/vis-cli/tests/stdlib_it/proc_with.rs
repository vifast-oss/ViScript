// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 143 (VD-541)** — parity interp ≡ VM cho `proc.run_with` (cwd + env).

use std::path::PathBuf;
use std::process::Command;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-proc-with");
    // Dấu hiệu nằm trong cwd: tiến trình con đọc **đường dẫn tương đối** — chỉ đúng nếu
    // `run_with` thật sự đặt `current_dir` (không so chuỗi đường dẫn, tránh khác biệt Windows).
    std::fs::write(d.0.join("dau_hieu.txt"), "nhan-cwd").expect("ghi dấu hiệu");
    let noi: PathBuf = d.0.join("noi.vis");
    std::fs::write(
        &noi,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
use std/fs

fn main():
    let e = env.get_or("VIS_143", "?")
    match fs.read("dau_hieu.txt"):
        Ok(s): print("{e}|{s}")
        Err(x): print("err")
"#,
    )
    .expect("ghi tệp trong");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let noi = esc(noi.to_str().expect("đường dẫn UTF-8"));
    let cwd = esc(d.0.to_str().expect("đường dẫn UTF-8"));
    let p: PathBuf = d.0.join("proc_with.vis");
    std::fs::write(
        &p,
        format!(
            r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc
use std/str

fn main():
    match proc.run_with("{vis}", ["run", "--no-cache", "--no-strict-caps", "{noi}"], "", "{cwd}", {{"VIS_143": "abc"}}):
        Ok(m):
            print(m["code"])
            print(str.contains(m["stdout"], "abc|nhan-cwd"))
        Err(e): print("err")
    match proc.run_with("{vis}", ["--version"], "", "", {{}}):
        Ok(m): print(m["ok"])
        Err(e): print("err2")
"#
        ),
    )
    .expect("ghi tệp ngoài");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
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
fn proc_run_with_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "0\ntrue\ntrue\n", "stdout không khớp");
}
