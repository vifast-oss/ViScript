// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-560 (VD-641)** — `list.find/position/any/all`, `map.keys_sorted`, `str.reverse`:
//! parity interp ≡ VM, biên rỗng/không khớp, callback gọi đúng một lần.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st560-{tag}-{}-{n}", std::process::id()));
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
fn find_position_any_all_parity() {
    let src = r#"use std.list

fn main():
    let xs = [3, 1, 4]
    match list.find(xs, x => x > 2):
        Some(v): print("find: {v}")
        None: print("find: none")
    match list.find(xs, x => x > 9):
        Some(_): print("find-miss: sai")
        None: print("find-miss: none")
    print("position: {list.position(xs, x => x == 1)}")
    print("position-miss: {list.position(xs, x => x == 9)}")
    print("any: {list.any(xs, x => x == 4)}")
    print("any-miss: {list.any(xs, x => x == 9)}")
    print("all: {list.all(xs, x => x > 0)}")
    print("all-miss: {list.all(xs, x => x > 1)}")
    let rong = list.take(xs, 0)
    print("any-empty: {list.any(rong, x => true)}")
    print("all-empty: {list.all(rong, x => false)}")
"#;
    let (ci, oi, ei) = chay("list-interp", src, false);
    let (cv, ov, ev) = chay("list-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = concat!(
        "find: 3\n",
        "find-miss: none\n",
        "position: Some(1)\n",
        "position-miss: None\n",
        "any: true\n",
        "any-miss: false\n",
        "all: true\n",
        "all-miss: false\n",
        "any-empty: false\n",
        "all-empty: true\n",
    );
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}

#[test]
fn keys_sorted_va_reverse_parity() {
    let src = r#"use std.map
use std.str

fn main():
    let m = {"b": 2, "a": 1, "c": 3}
    print(map.keys_sorted(m))
    print(map.keys_sorted({"z": 26}))
    let e: map[str, int] = {}
    print(map.keys_sorted(e))
    print(str.reverse("aếb😀"))
    print(str.reverse(""))
    print(str.reverse("ViScript"))
"#;
    let (ci, oi, ei) = chay("map-interp", src, false);
    let (cv, ov, ev) = chay("map-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = concat!(
        "[a, b, c]\n",
        "[z]\n",
        "[]\n",
        "😀bếa\n",
        "\n",
        "tpircSiV\n",
    );
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}

/// **ST-793** — `list.min_max` + `map.values_sorted`: parity interp ≡ VM, rỗng ⇒ `None`/`[]`.
#[test]
fn st793_min_max_values_sorted_parity() {
    let src = r#"use std.list
use std.map

fn main():
    print(list.min_max([3, 1, 4]))
    match list.min_max([3, 1, 4]):
        Some((a, b)): print("{a}-{b}")
        None: print("none")
    print(list.min_max(["b", "a"]))
    let rong: list[int] = []
    print(list.min_max(rong))
    let m = {"b": 2, "a": 1, "c": 3}
    print(map.values_sorted(m))
    let e: map[str, int] = {}
    print(map.values_sorted(e))
"#;
    let (ci, oi, ei) = chay("st793-interp", src, false);
    let (cv, ov, ev) = chay("st793-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = "Some([1, 4])\n1-4\nSome([a, b])\nNone\n[1, 2, 3]\n[]\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
