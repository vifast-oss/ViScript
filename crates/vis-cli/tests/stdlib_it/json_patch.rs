// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 136 (VD-534)** — parity interp ≡ VM cho `json.pointer` + `json.merge_patch`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-json-patch");
    let p: PathBuf = d.0.join("json_patch.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/json

fn main():
    let j = match json.decode(r"""{"a":{"b":[10,20]},"a/b":3,"x":{"y":1},"k":null}"""):
        Ok(v): v
        Err(e): panic("decode")
    let p1 = match json.pointer(j, "/a/b/1"):
        Some(v): v
        None: panic("p1")
    match json.as_int(p1):
        Some(n): print(n)
        None: print("no int")
    let p2 = match json.pointer(j, "/a~1b"):
        Some(v): v
        None: panic("p2")
    match json.as_int(p2):
        Some(n): print(n)
        None: print("no int")
    match json.pointer(j, "/a/b/01"):
        Some(v): print("bad")
        None: print("none")
    match json.pointer(j, ""):
        Some(v):
            match json.as_map(v):
                Some(m): print(len(m) == 4)
                None: print("no map")
        None: print("bad root")
    let patch = match json.decode(r"""{"a":{"b":[1]},"x":{"z":2},"k":null,"new":true}"""):
        Ok(v): v
        Err(e): panic("patch")
    let m = json.merge_patch(j, patch)
    print(json.encode(m))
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
fn json_pointer_merge_patch_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "20\n3\nnone\ntrue\nOk({\"a\":{\"b\":[1]},\"a/b\":3,\"x\":{\"y\":1,\"z\":2},\"new\":true})\n",
        "stdout không khớp"
    );
}
