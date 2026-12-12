// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-564 (VD-642)** — `list.get` (an toàn chỉ số) + `list.stdev` (dân số):
//! parity interp ≡ VM, biên âm/ngoài biên/rỗng.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st564-{tag}-{}-{n}", std::process::id()));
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
fn list_get_va_stdev_parity() {
    let src = r#"use std.list

fn main():
    let xs = [10, 20, 30]
    print(xs.get(0))
    print(xs.get(2))
    print(xs.get(3))
    print(xs.get(-1))
    print(xs.get(1))
    print(list.stdev([2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]))
    let rong: list[float] = []
    print(list.stdev(rong))
"#;
    let (ci, oi, ei) = chay("interp", src, false);
    let (cv, ov, ev) = chay("vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = concat!(
        "Some(10)\n",
        "Some(30)\n",
        "None\n",
        "None\n",
        "Some(20)\n",
        "Some(2)\n",
        "None\n",
    );
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
