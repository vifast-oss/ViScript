// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-600 (VD-667)** — `json.remove_path`: xoá Obj/Arr, strict lỗi, không sửa đầu vào;
//! parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st600-{tag}-{}-{n}", std::process::id()));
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
fn remove_path_parity() {
    let src = r#"use std/json

fn enc(j: Json) -> str:
    match json.encode(j):
        Ok(s): s
        Err(e): "enc loi: " + e.message

fn main():
    let v = match json.decode(r"""{"a":{"b":1,"c":2},"arr":[10,20,30]}"""):
        Ok(j): j
        Err(e): panic(e.message)
    match json.remove_path(v, "a.b"):
        Ok(j): print(enc(j))
        Err(e): print("loi: " + e.message)
    match json.remove_path(v, "arr.1"):
        Ok(j): print(enc(j))
        Err(e): print("loi: " + e.message)
    match json.remove_path(v, "a.khong_co"):
        Ok(j): print("KHONG-DUOC")
        Err(e): print("thieu: " + str(e.message.len() > 0))
    match json.remove_path(v, ""):
        Ok(j): print("KHONG-DUOC")
        Err(e): print("root: " + str(e.message.len() > 0))
    match json.remove_path(v, "arr.9"):
        Ok(j): print("KHONG-DUOC")
        Err(e): print("oob: " + str(e.message.len() > 0))
    match json.remove_path(v, "a.b.c"):
        Ok(j): print("KHONG-DUOC")
        Err(e): print("scalar: " + str(e.message.len() > 0))
    print(enc(v))
"#;
    let a = chay("parity", src, false);
    let b = chay("parity", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "{\"a\":{\"c\":2},\"arr\":[10,20,30]}\n\
         {\"a\":{\"b\":1,\"c\":2},\"arr\":[10,30]}\n\
         thieu: true\n\
         root: true\n\
         oob: true\n\
         scalar: true\n\
         {\"a\":{\"b\":1,\"c\":2},\"arr\":[10,20,30]}\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
