// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 133 (VD-530)** — parity interp ≡ VM cho `std.toml` subset.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-toml");
    let p: PathBuf = d.0.join("toml.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/json
use std/toml

fn lay(j: Json, p: str) -> Json:
    match json.get_path(j, p):
        Some(v): v
        None: panic("missing")

fn main():
    let src = r"""
title = "ViScript"
[server]
host = "127.0.0.1"
port = 8080
[server.tls]
enabled = false
[[fruit]]
name = "apple"
[[fruit]]
name = "banana"
"""
    let j = match toml.decode(src):
        Ok(v): v
        Err(e): panic("decode")
    match json.as_str(lay(j, "title")):
        Some(s): print(s)
        None: print("no title")
    match json.as_int(lay(j, "server.port")):
        Some(n): print(n)
        None: print("no port")
    match json.as_bool(lay(j, "server.tls.enabled")):
        Some(b): print(b)
        None: print("no bool")
    match json.as_str(lay(j, "fruit.1.name")):
        Some(s): print(s)
        None: print("no fruit")
    match json.as_list(lay(j, "fruit")):
        Some(xs): print(len(xs))
        None: print("no list")
    match toml.encode(j):
        Ok(s):
            print(s.contains("[server]"))
            print(s.contains("[server.tls]"))
            print(s.contains("[[fruit]]"))
            print(s.contains("port = 8080"))
        Err(e): print("encode err")
    match toml.decode("x = 1979-05-27"):
        Ok(v):
            match json.as_str(lay(v, "x")):
                Some(s): print(s)
                None: print("no date")
        Err(e): print("date err")
    let d1 = match toml.decode("when = 1979-05-27T07:32:00Z"):
        Ok(v): v
        Err(e): panic("decode date-time")
    match json.as_str(lay(d1, "when")):
        Some(s): print(s)
        None: print("no when")
    let d2 = match toml.decode("when = 1979-05-27t00:32:00.123-07:00"):
        Ok(v): v
        Err(e): panic("decode date-time offset")
    match json.as_str(lay(d2, "when")):
        Some(s): print(s)
        None: print("no when")
    match toml.decode("when = 1979-05-27T07:32:00"):
        Ok(v):
            match json.as_str(lay(v, "when")):
                Some(s): print(s)
                None: print("no local dt")
        Err(e): print("missing offset err")
    let obj = match json.encode({when: "1979-05-27T07:32:00Z"}):
        Ok(s):
            match json.decode(s):
                Ok(v): v
                Err(e): panic("json decode")
        Err(e): panic("json encode")
    match toml.encode(obj):
        Ok(s): print(s.contains("when = 1979-05-27T07:32:00Z"))
        Err(e): print("encode date-time err")
    let nul = match json.decode("null"):
        Ok(v): v
        Err(e): panic("json null")
    match toml.encode(nul):
        Ok(s): print("bad null")
        Err(e): print("null err")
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
fn toml_decode_encode_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "ViScript\n8080\nfalse\nbanana\n2\ntrue\ntrue\ntrue\ntrue\n1979-05-27\n1979-05-27T07:32:00Z\n1979-05-27T00:32:00.123-07:00\n1979-05-27T07:32:00\ntrue\nnull err\n",
        "stdout không khớp"
    );
}
