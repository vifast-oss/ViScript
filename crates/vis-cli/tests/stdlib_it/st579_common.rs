// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-579 (VD-651)** — `json.get_path_str/int/bool/float` + `str.parse_float_or`:
//! parity interp ≡ VM, thiếu khoá/sai kiểu/giá trị non-finite.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st579-{tag}-{}-{n}", std::process::id()));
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
fn json_get_path_typed_parity() {
    let src = r#"use std.json

fn main():
    let j = match json.decode("\{\"server\":\{\"port\":9090,\"ratio\":2.5,\"name\":\"api\",\"same\":7,\"tls\":\{\"enabled\":true\}\},\"arr\":[10,20]\}"):
        Ok(v): v
        Err(e): panic(e.message)
    print(json.get_path_str(j, "server.name"))
    print(json.get_path_str(j, "server.missing"))
    print(json.get_path_str(j, "server.port"))
    print(json.get_path_int(j, "server.port"))
    print(json.get_path_int(j, "server.ratio"))
    print(json.get_path_int(j, "arr.0"))
    print(json.get_path_float(j, "server.same"))
    print(json.get_path_float(j, "server.ratio"))
    print(json.get_path_bool(j, "server.tls.enabled"))
    print(json.get_path_bool(j, "server.name"))
    print(json.get_path_str(j, ""))
"#;
    let a = chay("typed", src, false);
    let b = chay("typed", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "Some(api)\nNone\nNone\nSome(9090)\nNone\nSome(10)\nSome(7)\nSome(2.5)\nSome(true)\nNone\nNone\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn parse_float_or_parity() {
    let src = r#"use std.str

fn main():
    print(str.parse_float_or("3.14", 0.0))
    print(str.parse_float_or("42", 0.0))
    print(str.parse_float_or("1e3", 0.0))
    print(str.parse_float_or("inf", 9.5))
    print(str.parse_float_or("nan", 9.5))
    print(str.parse_float_or("x", 9.5))
    print(str.parse_float_or("", -1.5))
"#;
    let a = chay("float", src, false);
    let b = chay("float", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1, "3.14\n42\n1000\n9.5\n9.5\n9.5\n-1.5\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
