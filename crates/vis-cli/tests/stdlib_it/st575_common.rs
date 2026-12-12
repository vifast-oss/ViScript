// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-575 (VD-650)** — `str.parse_int_or` + `list.sum_by`: parity interp ≡ VM,
//! biên rỗng/sai cú pháp/tràn.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st575-{tag}-{}-{n}", std::process::id()));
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
fn parse_int_or_va_sum_by_parity() {
    let src = r#"use std.list
use std.str

fn main():
    print(str.parse_int_or("42", 0))
    print(str.parse_int_or("+7", 0))
    print(str.parse_int_or("-0", 9))
    print(str.parse_int_or("abc", -5))
    print(str.parse_int_or("", 7))
    print(str.parse_int_or("999999999999999999999999", 11))
    print(list.sum_by([], x => x))
    print(list.sum_by([1, 2, 3], x => x))
    print(list.sum_by([-4, -6], x => x * 2))
"#;
    let a = chay("parity", src, false);
    let b = chay("parity", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1, "42\n7\n0\n-5\n7\n11\n0\n6\n-20\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
    assert_eq!(a.2, b.2, "stderr interp ≢ vm");
}

#[test]
fn sum_by_tran_va_khoa_khong_int_parity() {
    // Tràn i64 ⇒ trap VS0507 ở cả hai engine.
    let tran = r#"use std.list
fn main():
    print(list.sum_by([9223372036854775807, 1], x => x))
"#;
    let a = chay("tran", tran, false);
    let b = chay("tran", tran, true);
    assert_ne!(a.0, 0, "interp phải trap: {}", a.2);
    assert_eq!(a.0, b.0, "mã thoát interp ≢ vm");
    assert_eq!(a.1, b.1, "stdout interp ≢ vm");
    assert!(a.2.contains("VS0507"), "thiếu VS0507: {}", a.2);
}

#[test]
fn math_int_va_list_insert_parity() {
    let src = r#"use std.list
use std.math

fn main():
    print(math.min_int(3, 5))
    print(math.min_int(-2, -9))
    print(math.max_int(3, 5))
    print(math.max_int(9223372036854775807, 5))
    print(math.clamp_int(7, 0, 10))
    print(math.clamp_int(-1, 0, 10))
    print(math.clamp_int(11, 0, 10))
    print(math.clamp_int(5, 9, 1))
    print(math.signum_int(-42))
    print(math.signum_int(0))
    print(math.signum_int(9223372036854775807))
    print(list.insert([1, 2, 3], 0, 0))
    print(list.insert([1, 2, 3], 2, 9))
    print(list.insert([1, 2, 3], 3, 4))
    print(list.insert([], 0, 7))
    let goc = [1, 2, 3]
    let moi = list.insert(goc, 1, 8)
    print("{goc} / {moi}")
"#;
    let a = chay("toan", src, false);
    let b = chay("toan", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "3\n-9\n5\n9223372036854775807\n7\n0\n10\n9\n-1\n0\n1\n[0, 1, 2, 3]\n[1, 2, 9, 3]\n[1, 2, 3, 4]\n[7]\n[1, 2, 3] / [1, 8, 2, 3]\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn list_insert_ngoai_bien_trap() {
    for chi_so in ["-1", "4"] {
        let src = format!(
            r#"use std.list
fn main():
    print(list.insert([1, 2, 3], {chi_so}, 0))
"#
        );
        let a = chay("insert-oob", &src, false);
        let b = chay("insert-oob", &src, true);
        assert_ne!(a.0, 0, "interp phải trap: {}", a.2);
        assert_eq!(a.0, b.0, "mã thoát interp ≢ vm");
        assert!(a.2.contains("VS0501"), "thiếu VS0501: {}", a.2);
    }
}

#[test]
fn f10_range_bien_va_long_parity() {
    let src = r#"fn main():
    var s = 0
    for i in 0..5:
        s += i % 3
    print(s)
    var t = 0
    for i in -2..3:
        t += i % 3
    print(t)
    var u = 0
    for i in 0..6:
        if i == 4:
            break
        u += i % 2
    print(u)
    var v = 0
    for i in 0..3:
        for j in 0..3:
            v += j % 2
    print(v)
"#;
    let a = chay("f10-bien", src, false);
    let b = chay("f10-bien", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, "4\n6\n2\n3\n", "stdout bất ngờ: {:?}", a.1);
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
