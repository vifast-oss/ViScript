// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-553 (VD-632)** — ba hàm thường dùng append cuối registry:
//! `list.first(xs) -> T?`, `list.last(xs) -> T?`, `map.get(m, k) -> V?`.
//!
//! Hợp đồng: rỗng/vắng khoá ⇒ `None` (không trap); giữ đúng kiểu phần tử/giá trị
//! (`int`, `str`); chạy byte-identical hai engine. Không đổi API cũ.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st553-{tag}-{}-{n}", std::process::id()));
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

fn chay_duoc(tag: &str, src: &str, mong: &str) {
    let (ci, oi, ei) = chay(tag, src, false);
    let (cv, ov, ev) = chay(tag, src, true);
    assert_eq!(ci, 0, "{tag} [interp]: exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "{tag} [vm]: exit {cv}, stderr: {ev}");
    assert_eq!(oi, mong, "{tag} [interp]: stdout khác kỳ vọng");
    assert_eq!(oi, ov, "{tag}: VM khác byte stdout");
}

#[test]
fn list_first_last_int_str_rong() {
    chay_duoc(
        "list",
        r#"use std.list
fn main():
    let xs: list[int] = [10, 20, 30]
    print(list.first(xs) ?? -1)
    print(list.last(xs) ?? -1)
    let rong: list[int] = []
    print(list.first(rong) ?? -1)
    print(list.last(rong) ?? -1)
    let ss: list[str] = ["a", "b"]
    print(list.first(ss) ?? "?")
    print(list.last(ss) ?? "?")
    print(xs.first() ?? -1)
    print(xs.last() ?? -1)
"#,
        "10\n30\n-1\n-1\na\nb\n10\n30\n",
    );
}

#[test]
fn map_get_khoa_van_none() {
    chay_duoc(
        "map",
        r#"use std.map
fn main():
    let m: map[str, int] = {"a": 1, "b": 2}
    print(map.get(m, "b") ?? -1)
    print(map.get(m, "z") ?? -1)
    let ms: map[int, str] = {1: "x"}
    print(map.get(ms, 1) ?? "?")
    print(map.get(ms, 2) ?? "?")
    print(m.get("a") ?? -1)
    print(m.get("z") ?? -1)
"#,
        "2\n-1\nx\n?\n1\n-1\n",
    );
}
