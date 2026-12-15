// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-597 (VD-664)** — `json.set_path` dot-path: thay/tạo lồng, append mảng, đặt `Null`,
//! lỗi dữ liệu (vượt mảng/đi qua scalar) là `Err`; parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st597-{tag}-{}-{n}", std::process::id()));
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
    if !vm {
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
fn set_path_parity() {
    let src = r#"use std/json

fn enc(j: Json) -> str:
    match json.encode(j):
        Ok(s): s
        Err(e): "enc loi: " + e.message

fn main():
    let v = match json.decode(r"""{"a":{"b":1},"arr":[1]}"""):
        Ok(j): j
        Err(e): panic(e.message)
    let x = match json.decode("\"x\""):
        Ok(j): j
        Err(e): panic(e.message)
    let null = match json.decode("null"):
        Ok(j): j
        Err(e): panic(e.message)
    match json.set_path(v, "a.b", x):
        Ok(j): print(enc(j))
        Err(e): print("loi: " + e.message)
    match json.set_path(v, "b.c", x):
        Ok(j): print(enc(j))
        Err(e): print("loi: " + e.message)
    match json.set_path(v, "arr.0", x):
        Ok(j): print(enc(j))
        Err(e): print("loi: " + e.message)
    match json.set_path(v, "a2", null):
        Ok(j): print(enc(j))
        Err(e): print("loi: " + e.message)
    match json.set_path(v, "", x):
        Ok(j): print(enc(j))
        Err(e): print("loi: " + e.message)
    match json.set_path(v, "arr.1", x):
        Ok(j): print("KHONG-DUOC")
        Err(e): print("vuot: " + str(e.message.len() > 0))
    match json.set_path(v, "arr.3", x):
        Ok(j): print("KHONG-DUOC")
        Err(e): print("vuot2: " + str(e.message.len() > 0))
    match json.set_path(v, "a.b.c", x):
        Ok(j): print("KHONG-DUOC")
        Err(e): print("scalar: " + str(e.message.len() > 0))
"#;
    let a = chay("parity", src, false);
    let b = chay("parity", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "{\"a\":{\"b\":\"x\"},\"arr\":[1]}\n\
         {\"a\":{\"b\":1},\"arr\":[1],\"b\":{\"c\":\"x\"}}\n\
         {\"a\":{\"b\":1},\"arr\":[\"x\"]}\n\
         {\"a\":{\"b\":1},\"arr\":[1],\"a2\":null}\n\
         \"x\"\n\
         vuot: true\n\
         vuot2: true\n\
         scalar: true\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
