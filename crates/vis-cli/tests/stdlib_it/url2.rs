// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 125 (VD-522)** — parity interp ≡ VM cho `url.parse` + `url.join` (RFC 3986).

use std::path::PathBuf;
use std::process::Command;
fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-url2");
    let p: PathBuf = d.0.join("url2.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/url

fn main():
    match url.parse("https://user:pass@example.com:8080/p/a?q=1#f"):
        Ok(m):
            print(m["scheme"])
            print(m["userinfo"])
            print(m["host"])
            print(m["port"])
            print(m["path"])
            print(m["query"])
            print(m["fragment"])
        Err(e): print("err")
    match url.join("http://a/b/c/d;p?q", "../g"):
        Ok(s): print(s)
        Err(e): print("err")
    match url.join("http://a/b/c/d;p?q", "//g/x"):
        Ok(s): print(s)
        Err(e): print("err")
    match url.join("/rel", "x"):
        Ok(s): print("bad")
        Err(e): print("base err")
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
fn url_parse_join_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "https\nuser:pass\nexample.com\n8080\n/p/a\nq=1\nf\nhttp://a/b/g\nhttp://g/x\nbase err\n",
        "stdout không khớp"
    );
}
