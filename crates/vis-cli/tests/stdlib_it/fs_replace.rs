// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-762a (VD-796)** — `fs.replace`: đổi tên **ghi đè** đích đã có.
//! Khoá: thay tệp đích ⇒ nội dung mới, nguồn biến mất; đích mới ⇒ tạo; thiếu nguồn ⇒ `Err`;
//! đích là thư mục ⇒ `Err` và thư mục còn nguyên. Chạy `--no-strict-caps`, so interp ↔ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st762-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let src = r#"use std.env
use std.fs
use std.path
use std.rand

fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let goc = path.join(base, "vis-rep-" + rand.uuid())
    fs.mkdir_all(goc)
    let a = path.join(goc, "a.txt")
    let b = path.join(goc, "b.txt")
    let c = path.join(goc, "c.txt")
    fs.write(a, "cu")
    fs.write(b, "moi")
    match fs.replace(b, a):
        Ok(_): print("thay: ok")
        Err(e): print("thay: " + e.message)
    match fs.read(a):
        Ok(s): print("a=" + s)
        Err(e): print("doc-a: " + e.message)
    print("b-con=" + str(fs.exists(b)))
    fs.write(c, "x")
    let d = path.join(goc, "d.txt")
    match fs.replace(c, d):
        Ok(_): print("moi: ok")
        Err(e): print("moi: " + e.message)
    match fs.read(d):
        Ok(s): print("d=" + s)
        Err(e): print("doc-d: " + e.message)
    match fs.replace(path.join(goc, "khong-co"), d):
        Ok(_): print("thieu: ok (sai)")
        Err(_): print("thieu: err")
    let sub = path.join(goc, "sub")
    fs.mkdir(sub)
    fs.write(a, "z")
    match fs.replace(a, sub):
        Ok(_): print("thu-muc: ok (sai)")
        Err(_): print("thu-muc: err")
    print("sub-con=" + str(fs.exists(sub)))
    print("a-con=" + str(fs.exists(a)))
    match fs.remove_all(goc):
        Ok(_): print("don: ok")
        Err(e): print("don: " + e.message)
"#;
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache", "--no-strict-caps"]);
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
fn replace_ghi_de_va_loi_parity() {
    let (ci, oi, ei) = chay("interp", false);
    let (cv, ov, ev) = chay("vm", true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = "thay: ok\na=moi\nb-con=false\nmoi: ok\nd=x\nthieu: err\nthu-muc: err\nsub-con=true\na-con=true\ndon: ok\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
