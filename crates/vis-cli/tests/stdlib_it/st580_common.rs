// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-580 (VD-652)** — `json.pointer_str/int/bool/float` + `str.parse_bool_or`:
//! parity interp ≡ VM, pointer hỏng/thiếu, sai kiểu.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st580-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache"]);
    if vm {
        c.arg("--vm");
    } else {
        c.arg("--interp");
    }
    let o = c.arg(&f).output().expect("chạy vis run");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

#[test]
fn json_pointer_typed_parity() {
    let src = r#"use std.json

fn main():
    let j = match json.decode("\{\"a\":\{\"b\":[10,\{\"ok\":true\}],\"s\":\"x\",\"f\":2.5\},\"n\":7\}"):
        Ok(v): v
        Err(e): panic(e.message)
    print(json.pointer_str(j, "/a/s"))
    print(json.pointer_str(j, "/a/f"))
    print(json.pointer_str(j, "/missing"))
    print(json.pointer_int(j, "/n"))
    print(json.pointer_int(j, "/a/f"))
    print(json.pointer_bool(j, "/a/b/1/ok"))
    print(json.pointer_bool(j, "/n"))
    print(json.pointer_float(j, "/n"))
    print(json.pointer_float(j, "/a/f"))
    print(json.pointer_float(j, "/a/s"))
    print(json.pointer_int(j, "/a/b/0"))
"#;
    let a = chay("pointer", src, false);
    let b = chay("pointer", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "Some(x)\nNone\nNone\nSome(7)\nNone\nSome(true)\nNone\nSome(7)\nSome(2.5)\nNone\nSome(10)\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn parse_bool_or_parity() {
    let src = r#"use std.str

fn main():
    print(str.parse_bool_or("true", false))
    print(str.parse_bool_or("false", true))
    print(str.parse_bool_or("yes", true))
    print(str.parse_bool_or("", false))
    print(str.parse_bool_or("TRUE", false))
"#;
    let a = chay("bool", src, false);
    let b = chay("bool", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1, "true\nfalse\ntrue\nfalse\nfalse\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
