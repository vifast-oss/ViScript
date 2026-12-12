// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-557 (VD-637)** — `fs.remove_dir` (thư mục rỗng) và `fs.remove_all` (đệ quy).
//! Khoá: non-empty ⇒ `Err`; rỗng ⇒ `Ok`; `remove_all` xoá cả cây; gốc là tệp ⇒ `Err`;
//! `fs.remove` trên thư mục vẫn `Err` (không đổi API cũ). Chạy `--no-strict-caps`.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st557-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

/// Đường dẫn kiểu ViScript (dấu `/`) để nhúng vào chương trình.
#[cfg(unix)]
fn duong(p: &std::path::Path) -> String {
    p.display().to_string().replace('\\', "/")
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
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
fn remove_dir_va_remove_all_parity() {
    let src = r#"use std.env
use std.fs
use std.path
use std.rand
fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let goc = path.join(base, "vis-rm-" + rand.uuid())
    fs.mkdir_all(path.join(goc, "sub"))
    fs.write(path.join(goc, "a.txt"), "x")
    match fs.remove_dir(goc):
        Ok(_): print("non-empty: ok (sai)")
        Err(_): print("non-empty: err")
    match fs.remove_dir(path.join(goc, "sub")):
        Ok(_): print("empty: ok")
        Err(e): print("empty: " + e.message)
    fs.mkdir_all(path.join(goc, "sub2"))
    fs.write(path.join(path.join(goc, "sub2"), "b.txt"), "y")
    match fs.remove_all(goc):
        Ok(_): print("all: ok")
        Err(e): print("all: " + e.message)
    print(fs.exists(goc))
    let tep = path.join(base, "vis-rm-file-" + rand.uuid())
    fs.write(tep, "z")
    match fs.remove_all(tep):
        Ok(_): print("file-all: ok (sai)")
        Err(_): print("file-all: err")
    fs.remove(tep)
    let thu_muc = path.join(base, "vis-rm-dir2-" + rand.uuid())
    fs.mkdir_all(thu_muc)
    match fs.remove(thu_muc):
        Ok(_): print("remove-dir: ok (sai)")
        Err(_): print("remove-dir: err")
    match fs.remove_dir(thu_muc):
        Ok(_): print("remove-dir-empty: ok")
        Err(e): print("remove-dir-empty: " + e.message)
"#;
    let (ci, oi, ei) = chay("interp", src, false);
    let (cv, ov, ev) = chay("vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = "non-empty: err\nempty: ok\nall: ok\nfalse\nfile-all: err\nremove-dir: err\nremove-dir-empty: ok\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}

/// **ST-557 (VD-637)** — `remove_all` **không đi theo symlink**: link bên trong bị xoá chính
/// nó, đích ngoài cây còn nguyên; symlink ở **gốc** ⇒ `Err` và đích không bị chạm.
#[cfg(unix)]
#[test]
fn remove_all_khong_di_theo_symlink() {
    use std::os::unix::fs::symlink;

    fn chay_mot(tag: &str, vm: bool) -> (i32, String, String) {
        let d = tam(tag);
        let ngoai = d.join("ngoai");
        std::fs::create_dir_all(&ngoai).expect("tạo đích ngoài");
        let giu = ngoai.join("giu.txt");
        std::fs::write(&giu, "giu").expect("ghi đích ngoài");
        let cay = d.join("cay");
        std::fs::create_dir_all(&cay).expect("tạo cây");
        let a = cay.join("a.txt");
        std::fs::write(&a, "a").expect("ghi a");
        symlink(&ngoai, cay.join("link")).expect("tạo symlink trong cây");
        let linkgoc = d.join("linkgoc");
        symlink(&ngoai, &linkgoc).expect("tạo symlink ở gốc");
        let src = format!(
            r#"use std.fs
fn main():
    match fs.remove_all("{cay}"):
        Ok(_): print("cay: ok")
        Err(e): print("cay: " + e.message)
    print("a-con=" + str(fs.exists("{a}")))
    print("ngoai-con=" + str(fs.exists("{giu}")))
    match fs.remove_dir("{linkgoc}"):
        Ok(_): print("link-dir: ok (sai)")
        Err(_): print("link-dir: err")
    match fs.remove_all("{linkgoc}"):
        Ok(_): print("link-all: ok (sai)")
        Err(_): print("link-all: err")
    print("ngoai-sau-link=" + str(fs.exists("{giu}")))
"#,
            cay = duong(&cay),
            a = duong(&a),
            giu = duong(&giu),
            linkgoc = duong(&linkgoc),
        );
        let f = d.join("main.vis");
        std::fs::write(&f, &src).expect("ghi tệp tạm");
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

    let (ci, oi, ei) = chay_mot("link-interp", false);
    let (cv, ov, ev) = chay_mot("link-vm", true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong =
        "cay: ok\na-con=false\nngoai-con=true\nlink-dir: err\nlink-all: err\nngoai-sau-link=true\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
