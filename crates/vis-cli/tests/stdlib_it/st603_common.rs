// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-603 (VD-671)** — `json.set_pointer`/`json.remove_pointer`: khoá chứa `.`/`/`/`~`,
//! strict như `set/remove_path`, `-` không append; parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st603-{tag}-{}-{n}", std::process::id()));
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
fn set_remove_pointer_parity() {
    let src = r#"use std/json

fn enc(j: Json) -> str:
    match json.encode(j):
        Ok(s): s
        Err(e): "enc loi: " + e.message

fn num(n: int) -> Json:
    match json.decode(str(n)):
        Ok(v): v
        Err(e): panic(e.message)

fn main():
    let v = match json.decode(r"""{"a.b":1,"x/y":2,"t~u":3,"arr":[10,20],"trong":{"k":4}}"""):
        Ok(j): j
        Err(e): panic(e.message)
    match json.set_pointer(v, "/a.b", num(9)):
        Ok(j): print(enc(j))
        Err(e): print("loi1: " + e.message)
    match json.set_pointer(v, "/x~1y", num(8)):
        Ok(j): print(enc(j))
        Err(e): print("loi2: " + e.message)
    match json.set_pointer(v, "/t~0u", num(7)):
        Ok(j): print(enc(j))
        Err(e): print("loi3: " + e.message)
    match json.set_pointer(v, "/trong/them", num(5)):
        Ok(j): print(enc(j))
        Err(e): print("loi4: " + e.message)
    match json.set_pointer(v, "/arr/-", num(1)):
        Ok(_): print("KHONG-DUOC")
        Err(e): print("append-err: " + str(e.message.len() > 0))
    match json.set_pointer(v, "", num(0)):
        Ok(j): print(enc(j))
        Err(e): print("loi5: " + e.message)
    match json.remove_pointer(v, "/a.b"):
        Ok(j): print(enc(j))
        Err(e): print("loi6: " + e.message)
    match json.remove_pointer(v, "/arr/0"):
        Ok(j): print(enc(j))
        Err(e): print("loi7: " + e.message)
    match json.remove_pointer(v, "/khong"):
        Ok(_): print("KHONG-DUOC")
        Err(e): print("thieu-err: " + str(e.message.len() > 0))
    match json.remove_pointer(v, ""):
        Ok(_): print("KHONG-DUOC")
        Err(e): print("root-err: " + str(e.message.len() > 0))
    match json.set_pointer(v, "a.b", num(1)):
        Ok(_): print("KHONG-DUOC")
        Err(e): print("ptr-err: " + str(e.message.len() > 0))
    match json.set_pointer(v, "/~2", num(1)):
        Ok(_): print("KHONG-DUOC")
        Err(e): print("esc-err: " + str(e.message.len() > 0))
    match json.remove_pointer(v, "/arr/9"):
        Ok(_): print("KHONG-DUOC")
        Err(e): print("oob-err: " + str(e.message.len() > 0))
    print(enc(v))
"#;
    let a = chay("p", src, false);
    let b = chay("p", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "{\"a.b\":9,\"x/y\":2,\"t~u\":3,\"arr\":[10,20],\"trong\":{\"k\":4}}\n\
         {\"a.b\":1,\"x/y\":8,\"t~u\":3,\"arr\":[10,20],\"trong\":{\"k\":4}}\n\
         {\"a.b\":1,\"x/y\":2,\"t~u\":7,\"arr\":[10,20],\"trong\":{\"k\":4}}\n\
         {\"a.b\":1,\"x/y\":2,\"t~u\":3,\"arr\":[10,20],\"trong\":{\"k\":4,\"them\":5}}\n\
         append-err: true\n\
         0\n\
         {\"x/y\":2,\"t~u\":3,\"arr\":[10,20],\"trong\":{\"k\":4}}\n\
         {\"a.b\":1,\"x/y\":2,\"t~u\":3,\"arr\":[20],\"trong\":{\"k\":4}}\n\
         thieu-err: true\n\
         root-err: true\n\
         ptr-err: true\n\
         esc-err: true\n\
         oob-err: true\n\
         {\"a.b\":1,\"x/y\":2,\"t~u\":3,\"arr\":[10,20],\"trong\":{\"k\":4}}\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
