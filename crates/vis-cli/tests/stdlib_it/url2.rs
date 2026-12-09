// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 125 (VD-522)** — parity interp ≡ VM cho `url.parse` + `url.join` (RFC 3986).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn chay(engine: &str) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-url2-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("url2.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std.url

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
