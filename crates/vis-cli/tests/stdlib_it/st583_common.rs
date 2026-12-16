// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-583 (VD-654)** — `fs.write_lines`, `csv.column_index`, `regex.group`,
//! `sqlite.as_int`, `list.take_last`: parity interp ≡ VM + biên.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st583-{tag}-{}-{n}", std::process::id()));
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
    if !vm {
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
fn fs_write_lines_va_csv_regex_list_parity() {
    let src = r#"use std/csv
use std/env
use std/fs
use std/list
use std/path
use std/rand
use std/regex

fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let f = path.join(base, "vis-st583-" + rand.uuid() + ".txt")
    match fs.write_lines(f, ["a", "", "b"]):
        Ok(_):
            match fs.read_lines(f):
                Ok(xs): print(xs)
                Err(e): print("read loi: " + e.message)
        Err(e): print("write loi: " + e.message)
    match fs.write_lines(f, []):
        Ok(_):
            match fs.read(f):
                Ok(s): print("rong=" + str(s.len() == 0))
                Err(e): print("read loi: " + e.message)
        Err(e): print("write loi: " + e.message)
    match fs.write_lines(f, ["x\ny"]):
        Ok(_): print("sai: nhan dong moi")
        Err(_): print("chan xuong dong")
    fs.remove(f)
    print(csv.column_index([" ID ", "Ten"], "id"))
    print(csv.column_index([" ID ", "Ten"], "TEN"))
    print(csv.column_index([" ID ", "Ten"], "thieu"))
    print(regex.group(r"^(\w+)=(\d+)$", "port=8080", 1))
    print(regex.group(r"^(\w+)=(\d+)$", "port=8080", 0))
    print(regex.group(r"^(a)?b$", "b", 1))
    print(regex.group(r"^(\w+)$", "khong khop", 1))
    print(regex.group(r"^(\w+)$", "abc", 99))
    match regex.group(r"(", "abc", 1):
        Ok(_): print("sai: mau hong")
        Err(_): print("mau hong")
    print(list.take_last([1, 2, 3], 0))
    print(list.take_last([1, 2, 3], 1))
    print(list.take_last([1, 2, 3], 5))
"#;
    let a = chay("nhom", src, false);
    let b = chay("nhom", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "[a, , b]\nrong=true\nchan xuong dong\nSome(0)\nSome(1)\nNone\nOk(Some(port))\nOk(Some(port=8080))\nOk(None)\nOk(None)\nOk(None)\nmau hong\n[]\n[3]\n[1, 2, 3]\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn sqlite_as_int_parity() {
    let src = r#"use std/env
use std/path
use std/rand
use std/sqlite

fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let f = path.join(base, "vis-st583-" + rand.uuid() + ".db")
    let h = match sqlite.open(f):
        Ok(s): s
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t(x INTEGER, y TEXT, z REAL)", [])
    sqlite.execute(h, "INSERT INTO t VALUES (7, 'a', 1.5)", [])
    match sqlite.query(h, "SELECT x, y, z FROM t", []):
        Ok(rs):
            for row in rs.rows:
                print(sqlite.as_int(row[0]))
                print(sqlite.as_int(row[1]))
                print(sqlite.as_int(row[2]))
        Err(e): print("query loi: " + e.message)
    sqlite.close(h)
    fs_remove(f)

fn fs_remove(p: str):
    match fs.remove(p):
        Ok(_): return
        Err(_): return
"#;
    // `fs_remove` cần `use std/fs`; chèn qua thay thế để giữ src gọn ở trên.
    let src = src.replace("use std/sqlite", "use std/fs\nuse std/sqlite");
    let a = chay("sqlite", &src, false);
    let b = chay("sqlite", &src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, "Some(7)\nNone\nNone\n", "stdout bất ngờ: {:?}", a.1);
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn take_last_am_trap_va_regex_group_am_la_err_du_lieu() {
    let src_take = r#"use std/list
fn main():
    print(list.take_last([1, 2, 3], -1))
"#;
    let a = chay("take", src_take, false);
    let b = chay("take", src_take, true);
    assert_ne!(a.0, 0, "[take] interp phải trap: {}", a.2);
    assert_eq!(a.0, b.0, "[take] mã thoát interp ≢ vm");
    assert!(a.2.contains("VS0501"), "[take] thiếu VS0501: {}", a.2);
    // **ST-1189 (VD-927 #5)**: `regex.group` chỉ số âm là lỗi dữ liệu ⇒ `Err` bắt được (exit 0).
    let src_group = r#"use std/regex
fn main():
    match regex.group(r"(\w+)", "abc", -1):
        Ok(_): print("ok")
        Err(e): print("err: " + e.message)
"#;
    let a = chay("group", src_group, false);
    let b = chay("group", src_group, true);
    assert_eq!(a.0, 0, "[group] interp phải exit 0: {}", a.2);
    assert_eq!(b.0, 0, "[group] vm phải exit 0: {}", b.2);
    assert_eq!(a.1, b.1, "[group] interp ≢ vm: {} vs {}", a.1, b.1);
    assert!(
        a.1.contains("chỉ số nhóm phải ≥ 0"),
        "[group] thiếu thông điệp: {}",
        a.1
    );
}
