// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 139 (VD-537)** — parity interp ≡ VM cho `regex.captures`/`captures_all`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-regex-captures");
    let p: PathBuf = d.0.join("regex_captures.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/regex

fn main():
    match regex.captures(r"(\w+)-(\d+)", "abc-12 xyz-34"):
        Ok(xs):
            print(len(xs))
            match xs[1]:
                Some(s): print(s)
                None: print("none")
        Err(e): print("err")
    match regex.captures(r"(a)?b", "b"):
        Ok(xs):
            match xs[1]:
                Some(s): print("bad")
                None: print("none")
        Err(e): print("err")
    match regex.captures("z+", "abc"):
        Ok(xs): print(len(xs))
        Err(e): print("err")
    match regex.captures_all(r"(\w+)-(\d+)", "abc-12 xyz-34"):
        Ok(ms):
            print(len(ms))
            match ms[1][1]:
                Some(s): print(s)
                None: print("none")
        Err(e): print("err")
    match regex.captures("(", "x"):
        Ok(xs): print("bad")
        Err(e): print("bad pattern")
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
fn regex_captures_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "3\nabc\nnone\n0\n2\nxyz\nbad pattern\n",
        "stdout không khớp"
    );
}
