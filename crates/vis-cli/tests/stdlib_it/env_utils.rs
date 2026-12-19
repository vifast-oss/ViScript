// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 140 (VD-538)** — parity interp ≡ VM cho `env.get_or`/`require`/`parse`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-env-utils");
    let p: PathBuf = d.0.join("env_utils.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
use std/map

fn main(e: cap[Env] @ "*"):
    print(env.get_or("VIS_KHONG_TON_TAI_XYZ", "mặc định"))
    let src = "A=1\nexport B='x y'\nA=2\n#c\nC=\"a\\nb\"\n"
    match env.parse(src):
        Ok(m):
            print(map.get_or(m, "A", "?"))
            print(map.get_or(m, "B", "?"))
            print(len(map.get_or(m, "C", "")))
        Err(e): print("err")
    match env.parse("bad"):
        Ok(m): print("bad")
        Err(e): print("bad line")
    match env.require("VIS_KHONG_TON_TAI_XYZ"):
        Ok(s): print("bad")
        Err(e): print("missing")
    match env.require("PATH"):
        Ok(s): print(len(s) > 0)
        Err(e): print("bad path")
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
fn env_utils_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "mặc định\n2\nx y\n3\nbad line\nmissing\ntrue\n",
        "stdout không khớp"
    );
}
