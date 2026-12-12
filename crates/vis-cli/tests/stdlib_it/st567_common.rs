// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-567 (VD-646)** — `list.count/take_while/drop_while` + `str.remove_prefix/suffix`:
//! parity interp ≡ VM, biên rỗng/không khớp/dừng sớm.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st567-{tag}-{}-{n}", std::process::id()));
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
fn count_va_while_parity() {
    let src = r#"use std.list

fn main():
    let xs = [1, 2, 3, 4, 5]
    print(list.count(xs, n => n % 2 == 0))
    let rong: list[int] = []
    print(list.count(rong, n => true))
    print(list.take_while(xs, n => n < 3))
    print(list.take_while(xs, n => n < 9))
    print(list.take_while(xs, n => n < 0))
    print(list.drop_while(xs, n => n < 3))
    print(list.drop_while(xs, n => n < 0))
    print(list.drop_while(xs, n => n < 9))
"#;
    let (ci, oi, ei) = chay("list-interp", src, false);
    let (cv, ov, ev) = chay("list-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = concat!(
        "2\n",
        "0\n",
        "[1, 2]\n",
        "[1, 2, 3, 4, 5]\n",
        "[]\n",
        "[3, 4, 5]\n",
        "[1, 2, 3, 4, 5]\n",
        "[]\n",
    );
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}

#[test]
fn remove_prefix_suffix_parity() {
    let src = r#"use std.str

fn main():
    print(str.remove_prefix("abcabc", "ab"))
    print(str.remove_prefix("abc", "x"))
    print(str.remove_prefix("abc", ""))
    print(str.remove_suffix("abcabc", "bc"))
    print(str.remove_suffix("abc", "x"))
    print(str.remove_suffix("abc", ""))
    print(str.remove_prefix("ế😀x", "ế"))
    print(str.remove_suffix("x😀ế", "ế"))
"#;
    let (ci, oi, ei) = chay("str-interp", src, false);
    let (cv, ov, ev) = chay("str-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong =
        concat!("cabc\n", "abc\n", "abc\n", "abca\n", "abc\n", "abc\n", "😀x\n", "x😀\n",);
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
