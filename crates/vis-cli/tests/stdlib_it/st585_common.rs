// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-585 (VD-656)** — `list.drop_last/split_at/repeat` + `sqlite.as_str/as_float`:
//! parity interp ≡ VM + biên/trap.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st585-{tag}-{}-{n}", std::process::id()));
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
fn list_drop_last_split_at_repeat_parity() {
    let src = r#"use std.list

fn main():
    print(list.drop_last([1, 2, 3], 0))
    print(list.drop_last([1, 2, 3], 1))
    print(list.drop_last([1, 2, 3], 5))
    print(list.split_at([1, 2, 3], 0))
    print(list.split_at([1, 2, 3], 1))
    print(list.split_at([1, 2, 3], 3))
    print(list.repeat([1, 2], 0))
    print(list.repeat([1, 2], 2))
    let goc = [1, 2, 3]
    let moi = list.drop_last(goc, 1)
    print("{goc} / {moi}")
"#;
    let a = chay("list", src, false);
    let b = chay("list", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "[1, 2, 3]\n[1, 2]\n[]\n[[], [1, 2, 3]]\n[[1], [2, 3]]\n[[1, 2, 3], []]\n[]\n[1, 2, 1, 2]\n[1, 2, 3] / [1, 2]\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn sqlite_as_str_float_parity() {
    let src = r#"use std.env
use std.fs
use std.path
use std.rand
use std.sqlite

fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let f = path.join(base, "vis-st585-" + rand.uuid() + ".db")
    let h = match sqlite.open(f):
        Ok(s): s
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t(x INTEGER, y TEXT, z REAL)", [])
    sqlite.execute(h, "INSERT INTO t VALUES (7, 'a', 1.5)", [])
    match sqlite.query(h, "SELECT x, y, z FROM t", []):
        Ok(rs):
            for row in rs.rows:
                print(sqlite.as_str(row[1]))
                print(sqlite.as_str(row[0]))
                print(sqlite.as_float(row[2]))
                print(sqlite.as_float(row[0]))
        Err(e): print("query loi: " + e.message)
    sqlite.close(h)
    match fs.remove(f):
        Ok(_): return
        Err(_): return
"#;
    let a = chay("sqlite", src, false);
    let b = chay("sqlite", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1, "Some(a)\nNone\nSome(1.5)\nNone\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn list_v7_trap_bien() {
    for (tag, src) in [
        (
            "drop",
            r#"use std.list
fn main():
    print(list.drop_last([1, 2], -1))
"#,
        ),
        (
            "split",
            r#"use std.list
fn main():
    print(list.split_at([1, 2], 3))
"#,
        ),
        (
            "repeat",
            r#"use std.list
fn main():
    print(list.repeat([1, 2], 5000001))
"#,
        ),
    ] {
        let a = chay(tag, src, false);
        let b = chay(tag, src, true);
        assert_ne!(a.0, 0, "[{tag}] interp phải trap: {}", a.2);
        assert_eq!(a.0, b.0, "[{tag}] mã thoát interp ≢ vm");
        assert!(a.2.contains("VS0501"), "[{tag}] thiếu VS0501: {}", a.2);
    }
}
