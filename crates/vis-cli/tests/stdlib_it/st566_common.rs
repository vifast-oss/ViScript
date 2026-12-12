// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-566 (VD-644)** — `fs.modified` (epoch ms, không đi theo symlink): parity interp ≡ VM,
//! tệp/thư mục/thiếu; giá trị gần `time.now_ms`.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st566-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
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
fn fs_modified_parity() {
    let src = r#"use std.env
use std.fs
use std.path
use std.rand
use std.time

fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let goc = path.join(base, "vis-mod-" + rand.uuid())
    fs.mkdir_all(goc)
    let tep = path.join(goc, "f.txt")
    fs.write(tep, "x")
    let now = time.now_ms()
    match fs.modified(tep):
        Ok(ms): print("tep: " + str(ms > 0 and ms <= now))
        Err(e): print("tep loi: " + e.message)
    match fs.modified(goc):
        Ok(ms): print("thu-muc: " + str(ms > 0 and ms <= now))
        Err(e): print("thu-muc loi: " + e.message)
    match fs.modified(path.join(goc, "khong-co.txt")):
        Ok(_): print("thieu: ok (sai)")
        Err(_): print("thieu: err")
    match fs.remove_all(goc):
        Ok(_): print("don: ok")
        Err(e): print("don loi: " + e.message)
"#;
    let (ci, oi, ei) = chay("interp", src, false);
    let (cv, ov, ev) = chay("vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = "tep: true\nthu-muc: true\nthieu: err\ndon: ok\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}

/// **ST-573 (VD-649)** — khoá hai bản vá review: mốc trước 1970 làm tròn **xuống** (khớp
/// đường cap) và FIFO/thiết bị bị từ chối (chỉ tệp/thư mục thường). Unix-only vì `mkfifo`.
#[cfg(unix)]
#[test]
fn fs_modified_pre_1970_va_fifo() {
    use std::fs::{FileTimes, OpenOptions};
    use std::time::{Duration, UNIX_EPOCH};

    let d = tam("edge");
    let old = d.join("old.txt");
    std::fs::write(&old, "x").expect("ghi old.txt");
    let t = UNIX_EPOCH - Duration::from_micros(500);
    OpenOptions::new()
        .write(true)
        .open(&old)
        .expect("mở old.txt")
        .set_times(FileTimes::new().set_modified(t))
        .expect("đặt mtime trước 1970");
    let fifo = d.join("fifo");
    let st = Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("chạy mkfifo");
    assert!(st.success(), "mkfifo thất bại: {st:?}");

    let src = format!(
        r#"use std.fs
fn main():
    match fs.modified("{old}"):
        Ok(ms): print("old: {{ms}}")
        Err(e): print("old loi: " + e.message)
    match fs.modified("{fifo}"):
        Ok(_): print("fifo: ok (sai)")
        Err(_): print("fifo: err")
"#,
        old = old.display(),
        fifo = fifo.display(),
    );
    let f = d.join("main.vis");
    std::fs::write(&f, &src).expect("ghi tệp tạm");
    for (tag, vm) in [("interp", false), ("vm", true)] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.args(["run", "--no-cache", "--no-strict-caps"]);
        if vm {
            c.arg("--vm");
        } else {
            c.arg("--interp");
        }
        let o = c.arg(&f).output().expect("chạy vis run");
        assert_eq!(
            o.status.code(),
            Some(0),
            "[{tag}] stderr: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "old: -1\nfifo: err\n",
            "[{tag}] stdout khác kỳ vọng"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
