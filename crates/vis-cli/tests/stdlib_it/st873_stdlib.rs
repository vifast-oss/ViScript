// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-873 (VD-892)** — parity interp ≡ VM: `fs.read_raw`/`fs.write_raw` dùng `bytes` thật,
//! `proc.run_out`/`proc.run_with_out` trả record `ProcOut{code, stdout, stderr}`, và CSPRNG.

use std::path::Path;
use std::process::Command;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn chay(cwd: &Path, src: &str, engine: &str, tag: &str) -> (i32, String, String) {
    let p = cwd.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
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
fn st873_read_raw_write_raw_parity() {
    let d = super::TamDir::moi("vis-st873-raw");
    let dir = esc(d.0.to_str().expect("UTF-8"));
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs
use std/bytes

fn main():
    let p = "{dir}/raw.bin"
    match fs.write_raw(p, b"\x00\xffAB"):
        Ok(_): print("w-ok")
        Err(e): print("w-err:" + e.message)
    match fs.read_raw(p):
        Ok(bs):
            print(bytes.len(bs))
            print(bytes.hex(bs))
            print(bytes.starts_with(bs, b"\x00\xff"))
        Err(e): print("r-err")
    match fs.write_raw(p, b"xyz"):
        Ok(_): print("trunc")
        Err(e): print("t-err")
    match fs.read_raw(p):
        Ok(bs):
            match bytes.to_str(bs):
                Ok(s): print(s)
                Err(e): print("utf8-err")
        Err(e): print("r2-err")
    match fs.read_raw(p + ".missing"):
        Ok(_): print("bad")
        Err(e): print("missing-err")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "raw");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "raw");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "w-ok\n4\n00ff4142\ntrue\ntrunc\nxyz\nmissing-err\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st873_proc_out_parity() {
    let d = super::TamDir::moi("vis-st873-procout");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let dir = esc(d.0.to_str().expect("UTF-8"));
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn ma_cua(o: ProcOut) -> int:
    o.code

fn main():
    match proc.run_out("{vis}", ["--version"], ""):
        Ok(o):
            print(ma_cua(o))
            print(o.code == 0)
            print(o.stdout != "")
            print(o.stderr == "")
        Err(e): print("err")
    match proc.run_out("{vis}", ["--khong-co-tham-so-nay"], ""):
        Ok(o):
            print(o.code != 0)
            print(o.stderr != "")
        Err(e): print("err2")
    match proc.run_with_out("{vis}", ["--version"], "", "{dir}", {{"VIS_873": "ok"}}):
        Ok(o):
            print(o.code)
            print(o.stdout != "")
        Err(e): print("err3")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "procout");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "procout");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "0\ntrue\ntrue\ntrue\ntrue\ntrue\n0\ntrue\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st873_crypto_random_parity() {
    let d = super::TamDir::moi("vis-st873-crypto");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/crypto
use std/bytes

fn main():
    match crypto.random_bytes(16):
        Ok(bs):
            print(bytes.len(bs))
            print(bytes.len(bs) == 16)
        Err(e): print("err")
    match crypto.random_token(16):
        Ok(t):
            print(t.len() > 0)
        Err(e): print("err")
    match crypto.uuid_v4():
        Ok(u):
            print(u.len())
        Err(e): print("err")
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "crypto");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "crypto");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(oi, "16\ntrue\ntrue\n36\n", "stdout: {oi:?}");
}

/// **ST-873 (VD-896)** — `.vish` có prelude (`FileEntry`/`FileEntryLong`/`ProcEntry`) phải khai
/// báo bản ghi dựng sẵn trước prelude để `ProcOut` giữ `RecId(3)` và kiểu trường `o.stdout`
/// không lệch (trước khi sửa thứ tự, `debug_assert` panic `RecId(6)`).
#[test]
fn st873_vish_procout_thu_tu_record_dung_san() {
    let d = super::TamDir::moi("vis-st873-vish");
    let p = d.0.join("thu.vish");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

cmd thu() -> str:
    let r = proc.run_out("/bin/echo", ["hi"], "")
    match r:
        Ok(o): o.stdout.trim()
        Err(e): e.message
print(thu())
"#,
    )
    .expect("ghi tệp .vish");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["check"])
        .arg(&p)
        .output()
        .expect("chạy vis check");
    assert!(
        o.status.success(),
        "vis check .vish lỗi: {}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}
