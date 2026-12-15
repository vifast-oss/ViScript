// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 150 (VD-548)** — parity interp ≡ VM cho `fs.read_json`/`fs.write_json`.

use std::path::Path;
use std::process::Command;

fn chay(p: &Path, engine: &str) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn hai_duong(src: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-fs-json");
    let p = d.0.join("fs_json.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp");
    let a = chay(&p, "--interp");
    let b = chay(&p, "--vm");
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

#[test]
fn doc_ghi_json_tron_vong_va_loi_du_lieu() {
    let src = r#"use std/env
use std/fs
use std/json
use std/path
use std/rand

fn main():
    let d = match env.temp_dir():
        Ok(s): s
        Err(e): "/tmp"
    let p = path.join(d, "vis-json-" + rand.uuid() + ".json")
    match fs.write_json(p, {"ten": "ViScript", "phien_ban": "0.2.0"}):
        Ok(_): print("ghi ok")
        Err(e): print("ghi loi: " + e.message)
    match fs.read_json(p):
        Ok(v): print(json.encode(v))
        Err(e): print("doc loi: " + e.message)
    let cau = """{{"a": 1, "b": [true, null]}}"""
    let cay = match json.decode(cau):
        Ok(v): v
        Err(e): panic("json mau: " + e.message)
    match fs.write_json(p, cay):
        Ok(_): print("ghi cay ok")
        Err(e): print("ghi cay loi: " + e.message)
    match fs.read_json(p):
        Ok(v): print(json.encode(v))
        Err(e): print("doc cay loi: " + e.message)
    fs.write(p, r"{sai")
    match fs.read_json(p):
        Ok(v): print("la")
        Err(e): print("loi json")
    match fs.write_json(p, 0.0 / 0.0):
        Ok(_): print("la")
        Err(e): print("loi encode")
    fs.remove(p)
    print("xong")
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(
        c, 0,
        "Err dữ liệu không được làm đỏ chương trình; stderr: {e}"
    );
    assert_eq!(
        o,
        "ghi ok\nOk({\"ten\":\"ViScript\",\"phien_ban\":\"0.2.0\"})\nghi cay ok\n\
         Ok({\"a\":1,\"b\":[true,null]})\nloi json\nloi encode\nxong\n",
        "stdout không khớp"
    );
}
