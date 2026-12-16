// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-594 (VD-663)** — API vòng 8: `json.get_path_list/map`, `csv.column`,
//! `fs.copy_all`, `sqlite.row_maps`: parity interp ≡ VM + biên/trap.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st594-{tag}-{}-{n}", std::process::id()));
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

fn parity(tag: &str, src: &str, want: &str) {
    let a = chay(tag, src, false);
    let b = chay(tag, src, true);
    assert_eq!(a.0, 0, "[{tag}] interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "[{tag}] vm stderr: {}", b.2);
    assert_eq!(a.1, want, "[{tag}] interp stdout");
    assert_eq!(a.1, b.1, "[{tag}] interp ≢ vm");
}

#[test]
fn json_get_path_list_map() {
    let src = r#"use std/json

fn main():
    let v = match json.decode(r"""{"a":[1,2],"m":{"x":1}}"""):
        Ok(j): j
        Err(e): panic(e.message)
    print(json.get_path_list(v, "a"))
    print(json.get_path_map(v, "m"))
    print(json.get_path_list(v, "m"))
    print(json.get_path_map(v, "a"))
    print(json.get_path_list(v, "khong_co"))
"#;
    parity(
        "json",
        src,
        "Some([Num(1), Num(2)])\nSome({\"x\": Num(1)})\nNone\nNone\nNone\n",
    );
}

#[test]
fn csv_column_ke_ca_hang_ngan() {
    let src = r#"use std/csv

fn lay(r: Result[list[str], Error]) -> list[str]:
    match r:
        Ok(v): v
        Err(e): panic(e.message)

fn main():
    let rows = match csv.parse("a,b\n1,2"):
        Ok(r): r
        Err(e): panic(e.message)
    print(lay(csv.column(rows, 0)))
    print(lay(csv.column(rows, 1)))
    print(lay(csv.column([["a"], ["b", "c"]], 1)))
    print(lay(csv.column([], 0)))
"#;
    parity("csv", src, "[a, 1]\n[b, 2]\n[, c]\n[]\n");
}

#[test]
fn csv_column_am_tra_err_hai_engine() {
    let src = r#"use std/csv

fn main():
    match csv.column([["a"]], -1):
        Ok(v): print(v)
        Err(e): print(e.message)
"#;
    parity(
        "csv-am",
        src,
        "`csv.column`: chỉ số cột phải ≥ 0, được -1\n",
    );
}

#[test]
fn fs_copy_all_cay_va_chan_ghi_de() {
    let src = r#"use std/env
use std/fs
use std/path
use std/rand

fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let goc = path.join(base, "vis-st594-" + rand.uuid())
    let dich = goc + "-copy"
    match fs.mkdir_all(path.join(goc, "sub")):
        Ok(_): ()
        Err(e): panic(e.message)
    match fs.write(path.join(goc, "a.txt"), "A"):
        Ok(_): ()
        Err(e): panic(e.message)
    match fs.write(path.join(path.join(goc, "sub"), "b.txt"), "B"):
        Ok(_): ()
        Err(e): panic(e.message)
    match fs.copy_all(goc, dich):
        Ok(_): print(fs.read(path.join(path.join(dich, "sub"), "b.txt")))
        Err(e): print("copy loi: " + e.message)
    match fs.copy_all(goc, dich):
        Ok(_): print("khong duoc ghi de")
        Err(e): print("ghi de bi chan")
    match fs.remove_all(goc):
        Ok(_): ()
        Err(e): panic(e.message)
    match fs.remove_all(dich):
        Ok(_): ()
        Err(e): panic(e.message)
"#;
    parity("copy", src, "Ok(B)\nghi de bi chan\n");
}

#[test]
fn sqlite_row_maps() {
    let src = r#"use std/env
use std/fs
use std/path
use std/rand
use std/sqlite

fn main():
    let base = match env.temp_dir():
        Ok(s): s
        Err(e): panic(e.message)
    let f = path.join(base, "vis-st594-" + rand.uuid() + ".db")
    let h = match sqlite.open(f):
        Ok(s): s
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t(x INTEGER, y TEXT)", [])
    sqlite.execute(h, "INSERT INTO t VALUES (7, 'a')", [])
    match sqlite.query(h, "SELECT x, y FROM t", []):
        Ok(rs):
            let ms = sqlite.row_maps(rs)
            print(ms.len())
            for m in ms:
                print(sqlite.as_int(m["x"]))
                print(sqlite.as_str(m["y"]))
        Err(e): print("query loi: " + e.message)
    match sqlite.query(h, "SELECT x FROM t WHERE 0", []):
        Ok(rs): print(sqlite.row_maps(rs))
        Err(e): print("query loi: " + e.message)
    sqlite.close(h)
    match fs.remove(f):
        Ok(_): ()
        Err(_): ()
"#;
    parity("sqlite", src, "1\nSome(7)\nSome(a)\n[]\n");
}
