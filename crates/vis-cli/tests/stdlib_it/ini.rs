// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 141 (VD-539)** — parity interp ≡ VM cho `ini.parse`/`ini.encode`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-ini");
    let p: PathBuf = d.0.join("ini.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/ini
use std/map

fn main():
    let src = "; c\nroot=1\n[srv]\nhost=127.0.0.1\nport=8080\n[a.b]\nx='giữ ; #'\n"
    match ini.parse(src):
        Ok(m):
            print(map.get_or(m, "root", "?"))
            print(map.get_or(m, "srv.host", "?"))
            print(map.get_or(m, "srv.port", "?"))
            print(map.get_or(m, "a.b.x", "?"))
        Err(e): print("err")
    let m2 = {"z": "1", "a.k": "có ; trong giá trị", "a.n": "dòng\nmới"}
    match ini.encode(m2):
        Ok(s):
            print(s.contains("[a]"))
            print(s.contains("k=\"có ; trong giá trị\""))
            match ini.parse(s):
                Ok(m): print(map.get_or(m, "a.n", "?"))
                Err(e): print("err2")
        Err(e): print("err")
    match ini.parse("[a\nx=1"):
        Ok(m): print("bad")
        Err(e): print("bad ini")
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
fn ini_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "1\n127.0.0.1\n8080\ngiữ ; #\ntrue\ntrue\ndòng\nmới\nbad ini\n",
        "stdout không khớp"
    );
}
