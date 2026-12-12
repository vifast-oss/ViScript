// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-565 (VD-643)** — `time.format(ms, fmt)` UTC tuỳ biến: parity interp ≡ VM,
//! `%` hỗ trợ, `%%`, `%` hỏng, ngoài dải.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st565-{tag}-{}-{n}", std::process::id()));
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
fn time_format_parity() {
    let src = r#"use std.time

fn main():
    match time.format(0, "%Y-%m-%d %H:%M:%S.%f"):
        Ok(s): print("epoch: {s}")
        Err(e): print("epoch loi: " + e.message)
    match time.format(1700000000123, "%d/%m/%Y %H:%M:%S.%f"):
        Ok(s): print("mili: {s}")
        Err(e): print("mili loi: " + e.message)
    match time.format(-1, "%Y-%m-%d %H:%M:%S.%f"):
        Ok(s): print("am: {s}")
        Err(e): print("am loi: " + e.message)
    match time.format(0, "100%%"):
        Ok(s): print("phan-tram: {s}")
        Err(e): print("phan-tram loi: " + e.message)
    match time.format(0, "%q"):
        Ok(_): print("q: ok (sai)")
        Err(_): print("q: err")
    match time.format(0, "abc%"):
        Ok(_): print("cuoi: ok (sai)")
        Err(_): print("cuoi: err")
    match time.format(253402300800000, "%Y"):
        Ok(_): print("tran: ok (sai)")
        Err(_): print("tran: err")
"#;
    let (ci, oi, ei) = chay("interp", src, false);
    let (cv, ov, ev) = chay("vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = concat!(
        "epoch: 1970-01-01 00:00:00.000\n",
        "mili: 14/11/2023 22:13:20.123\n",
        "am: 1969-12-31 23:59:59.999\n",
        "phan-tram: 100%\n",
        "q: err\n",
        "cuoi: err\n",
        "tran: err\n",
    );
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
