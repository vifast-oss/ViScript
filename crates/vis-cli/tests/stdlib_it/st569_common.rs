// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-569 (VD-647)** — `list.min_by/max_by` + `list.remove_at`: parity interp ≡ VM,
//! hoà giữ đầu, rỗng ⇒ None, remove_at âm/ngoài biên trap.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st569-{tag}-{}-{n}", std::process::id()));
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
fn min_max_by_va_remove_at_parity() {
    let src = r#"use std.list

fn main():
    let ds = [{ten: "A", diem: 9}, {ten: "B", diem: 8}, {ten: "C", diem: 8}]
    match list.min_by(ds, r => r.diem):
        Some(r): print("min: {r.ten}")
        None: print("min: none")
    match list.max_by(ds, r => r.diem):
        Some(r): print("max: {r.ten}")
        None: print("max: none")
    let hoa = [{ten: "a", diem: 1}, {ten: "b", diem: 1}]
    match list.min_by(hoa, r => r.diem):
        Some(r): print("hoa-min: {r.ten}")
        None: print("hoa-min: none")
    match list.max_by(hoa, r => r.diem):
        Some(r): print("hoa-max: {r.ten}")
        None: print("hoa-max: none")
    let rong = list.take(ds, 0)
    print(list.min_by(rong, r => r.diem))
    print(list.max_by(rong, r => r.diem))
    let chu = ["ab", "c", "aa"]
    match list.min_by(chu, s => s):
        Some(s): print("chu-min: {s}")
        None: print("chu-min: none")
    match list.max_by(chu, s => s):
        Some(s): print("chu-max: {s}")
        None: print("chu-max: none")
    print(list.remove_at([10, 20, 30], 1))
    print(list.remove_at([10, 20, 30], 0))
    print(list.remove_at([10, 20, 30], 2))
    let goc = [10, 20, 30]
    let moi = list.remove_at(goc, 1)
    print("goc: {goc} moi: {moi}")
"#;
    let (ci, oi, ei) = chay("interp", src, false);
    let (cv, ov, ev) = chay("vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = concat!(
        "min: B\n",
        "max: A\n",
        "hoa-min: a\n",
        "hoa-max: a\n",
        "None\n",
        "None\n",
        "chu-min: aa\n",
        "chu-max: c\n",
        "[10, 30]\n",
        "[20, 30]\n",
        "[10, 20]\n",
        "goc: [10, 20, 30] moi: [10, 30]\n",
    );
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}

#[test]
fn remove_at_ngoai_bien_trap() {
    let src = r#"use std.list

fn main():
    print(list.remove_at([1, 2], 2))
"#;
    let (ci, _, _) = chay("interp", src, false);
    let (cv, _, _) = chay("vm", src, true);
    assert_ne!(ci, 0, "interp phải trap");
    assert_ne!(cv, 0, "VM phải trap");
    let am = r#"use std.list

fn main():
    print(list.remove_at([1, 2], -1))
"#;
    assert_ne!(chay("interp-am", am, false).0, 0);
    assert_ne!(chay("vm-am", am, true).0, 0);
}

#[test]
fn min_max_by_khoa_float_va_so_sanh_duoc() {
    let src = r#"use std.list

fn main():
    match list.min_by([9.5, 8.0, 8.0], x => x):
        Some(v): print(v)
        None: print("none")
    match list.max_by([9.5, 8.0, 10.5], x => x):
        Some(v): print(v)
        None: print("none")
    match list.max_by([{ten: "A", diem: 8.5}, {ten: "B", diem: 9.5}], r => r.diem):
        Some(r): print(r.ten)
        None: print("none")
    print(list.min_by([], x => x))
"#;
    let (ci, oi, ei) = chay("float-interp", src, false);
    let (cv, ov, ev) = chay("float-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = "8\n10.5\nB\nNone\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}

#[test]
fn sort_by_khoa_float_va_record() {
    let src = r#"use std.list

fn main():
    print(list.sort_by([3.5, 1.5, 2.5], x => x))
    print(list.sort_by([{ten: "A", diem: 8.5}, {ten: "B", diem: 9.5}], r => r.diem))
"#;
    let (ci, oi, ei) = chay("sort-float-interp", src, false);
    let (cv, ov, ev) = chay("sort-float-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = "[1.5, 2.5, 3.5]\n[{ten: A, diem: 8.5}, {ten: B, diem: 9.5}]\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
