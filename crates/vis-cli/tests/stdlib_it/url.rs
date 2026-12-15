// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 122 (VD-519)** — parity interp ≡ VM cho `std.url` (thuần Rust, không host).

use std::path::PathBuf;
use std::process::Command;
fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-url");
    let p: PathBuf = d.0.join("url.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/url

fn main():
    print(url.encode("a b/中?"))
    match url.decode("a%20b%2F%E4%B8%AD"):
        Ok(s): print(s)
        Err(e): print("decode err")
    match url.decode("%zz"):
        Ok(s): print("bad")
        Err(e): print("decode err")
    print(url.build_query(url.parse_query("b=x+y&a=1&a=2&flag")))
    print(url.build_query({"b": "x y", "a": "1", "flag": ""}))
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
fn url_bon_ham_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "a%20b%2F%E4%B8%AD%3F\na b/中\ndecode err\na=2&b=x%20y&flag=\na=1&b=x%20y&flag=\n",
        "stdout không khớp"
    );
}
