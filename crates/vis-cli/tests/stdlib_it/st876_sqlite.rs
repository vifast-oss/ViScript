// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-876 (VD-900)** — `sqlite.transaction` tự COMMIT/ROLLBACK + `as_bool` + `row_map`.

use std::path::Path;
use std::process::Command;

fn chay(cwd: &Path, src: &str, engine: &str, tag: &str) -> (i32, String, String) {
    let p = cwd.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st876_transaction_as_bool_row_map_parity() {
    let d = super::TamDir::moi("vis-st876-sqlite");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/sqlite
from std/sqlite use SqlValue

fn dem(h: str) -> int:
    match sqlite.query_one(h, "SELECT COUNT(*) AS n FROM t", []):
        Ok(r): sqlite.as_int(r.rows[0][0]) ?? -1
        Err(_): -1

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT)", [])

    let tx_a = fn() -> Result[int, Error]:
        let _ = sqlite.execute(h, "INSERT INTO t (v) VALUES (?)", [SqlValue.Text("a")])?
        sqlite.last_insert_rowid(h)
    let r = sqlite.transaction(h, tx_a)
    match r:
        Ok(id): print("commit-id={id}")
        Err(e): print("commit-err=" + e.message)
    print("dem-sau-commit={dem(h)}")

    let tx_loi = fn() -> Result[int, Error]:
        let _ = sqlite.execute(h, "INSERT INTO t (v) VALUES (?)", [SqlValue.Text("b")])?
        Err(Error(message: "hong-co-y", source: None, span: None))
    let r2 = sqlite.transaction(h, tx_loi)
    match r2:
        Ok(_): print("bad-ok")
        Err(e): print("rollback-err=" + e.message)
    print("dem-sau-rollback={dem(h)}")

    match sqlite.begin(h):
        Ok(_): ()
        Err(e): panic(e.message)
    let tx_ok1 = fn() -> Result[int, Error]: Ok(1)
    let r3 = sqlite.transaction(h, tx_ok1)
    match r3:
        Ok(_): print("bad-nested-ok")
        Err(e): print("nested-err=true")
    match sqlite.in_transaction(h):
        Ok(b): print("outer-con-song={b}")
        Err(e): print("outer-err=" + e.message)
    sqlite.rollback(h)

    let vals = [SqlValue.Integer(1), SqlValue.Integer(0), SqlValue.Integer(2), SqlValue.Text("true"), SqlValue.Null()]
    for v in vals:
        match sqlite.as_bool(v):
            Some(b): print("bool={b}")
            None: print("bool=none")

    let rs = match sqlite.query(h, "SELECT id, v FROM t ORDER BY id", []):
        Ok(r): r
        Err(e): panic(e.message)
    match sqlite.row_map(rs, 0):
        Some(m):
            let id = sqlite.as_int(m["id"]) ?? -9
            let v = sqlite.as_str(m["v"]) ?? "?"
            print("row0={id},{v}")
        None: print("row0=none")
    match sqlite.row_map(rs, 2):
        Some(_): print("bad-row2")
        None: print("row2=none")
    match sqlite.row_map(rs, -1):
        Some(_): print("bad-neg")
        None: print("neg=none")
    let _ = sqlite.close(h)
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "tx");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "tx");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "commit-id=1\ndem-sau-commit=1\nrollback-err=hong-co-y\ndem-sau-rollback=1\nnested-err=true\nouter-con-song=true\nbool=true\nbool=false\nbool=none\nbool=none\nbool=none\nrow0=1,a\nrow2=none\nneg=none\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st876_trap_trong_callback_tu_rollback_tren_tep() {
    let d = super::TamDir::moi("vis-st876-trap");
    for (engine, tag) in [("--interp", "trap-i"), ("--vm", "trap-v")] {
        let db = d.0.join(format!("{tag}.db"));
        let db_str = db.to_string_lossy().replace('\\', "\\\\");
        let mo = format!(
            r#"use std/sqlite
from std/sqlite use SqlValue
fn main():
    let h = match sqlite.open("{db_str}"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE IF NOT EXISTS t (v TEXT)", [])
    let tx_trap = fn() -> Result[int, Error]:
        let _ = sqlite.execute(h, "INSERT INTO t (v) VALUES (?)", [SqlValue.Text("x")])?
        panic("boom-trong-tx")
    let _ = sqlite.transaction(h, tx_trap)
"#
        );
        let (c1, _o1, e1) = chay(&d.0, &mo, engine, tag);
        assert_ne!(c1, 0, "{engine} phải trap; stderr: {e1}");
        assert!(
            e1.contains("VS0501") || e1.contains("boom-trong-tx"),
            "{engine} stderr: {e1}"
        );
        let dem = format!(
            r#"use std/sqlite
fn main():
    let h = match sqlite.open("{db_str}"):
        Ok(v): v
        Err(e): panic(e.message)
    match sqlite.query_one(h, "SELECT COUNT(*) FROM t", []):
        Ok(r):
            match sqlite.as_int(r.rows[0][0]):
                Some(n): print("rows={{n}}")
                None: print("rows=none")
        Err(e): print("err=" + e.message)
    match sqlite.in_transaction(h):
        Ok(b): print("tx={{b}}")
        Err(e): print("txerr=" + e.message)
    let _ = sqlite.close(h)
"#
        );
        let (c2, o2, e2) = chay(&d.0, &dem, engine, &format!("{tag}-dem"));
        assert_eq!(c2, 0, "{engine} đọc lại: {e2}");
        assert_eq!(
            o2, "rows=0\ntx=false\n",
            "{engine} rollback sau trap: {o2:?}"
        );
    }
}
