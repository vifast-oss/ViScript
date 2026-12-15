// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-611 (VD-678)** — `derives Json`: khoá `Obj` phải là `Value::Str` trần như `json.decode`
//! (trước đây bọc `Json.Str` khiến `json.encode` in `"Str(port)"`, `get_path`/`set_path` không thấy).
//! Record/enum (unit + payload) + `map[str, V]` round-trip; parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st611-{tag}-{}-{n}", std::process::id()));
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

fn parity(tag: &str, src: &str, want: &str) {
    let a = chay(tag, src, false);
    let b = chay(tag, src, true);
    assert_eq!(a.0, 0, "[{tag}] interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "[{tag}] vm stderr: {}", b.2);
    assert_eq!(a.1, want, "[{tag}] stdout: {:?}", a.1);
    assert_eq!(a.1, b.1, "[{tag}] interp ≢ vm");
}

#[test]
fn derive_json_record_khoa_chuan() {
    let src = r#"use std/json

type CauHinh derives Json:
    port: int
    host: str

fn main():
    let c = CauHinh(port: 8080, host: "127.0.0.1")
    let j = c.to_json()
    match json.encode(j):
        Ok(s): print(s)
        Err(e): print(e.message)
    match json.get_path_int(j, "port"):
        Some(n): print("port={n}")
        None: print("port=?")
    match json.set_path(j, "port", Json.Num(1)):
        Ok(v):
            match json.encode(v):
                Ok(s): print(s)
                Err(e): print(e.message)
        Err(e): print(e.message)
    match CauHinh.from_json(j):
        Ok(v): print("{v.host}:{v.port}")
        Err(e): print("from loi: " + e.message)
"#;
    parity(
        "record",
        src,
        "{\"port\":8080,\"host\":\"127.0.0.1\"}\nport=8080\n{\"port\":1,\"host\":\"127.0.0.1\"}\n127.0.0.1:8080\n",
    );
}

#[test]
fn derive_json_enum_va_map() {
    let src = r#"use std/json

enum Lenh derives Json:
    Dung
    Di(so: int)

type CoMap derives Json:
    m: map[str, int]

fn main():
    let a: Lenh = Lenh.Dung
    let b: Lenh = Lenh.Di(3)
    match json.encode(a.to_json()):
        Ok(s): print(s)
        Err(e): print(e.message)
    match json.encode(b.to_json()):
        Ok(s): print(s)
        Err(e): print(e.message)
    match Lenh.from_json(b.to_json()):
        Ok(v):
            match v:
                Lenh.Di(n): print("di={n}")
                Lenh.Dung: print("dung")
        Err(e): print(e.message)
    let c = CoMap(m: {"a": 1, "b": 2})
    match json.encode(c.to_json()):
        Ok(s): print(s)
        Err(e): print(e.message)
    match CoMap.from_json(c.to_json()):
        Ok(x): print("map a={x.m["a"]}")
        Err(e): print(e.message)
"#;
    parity(
        "enum-map",
        src,
        "\"Dung\"\n{\"Di\":3}\ndi=3\n{\"m\":{\"a\":1,\"b\":2}}\nmap a=1\n",
    );
}
