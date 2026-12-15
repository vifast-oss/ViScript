// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-607 (VD-674)** — `csv.records`: header → `list[map[str, str]]`, khoá nguyên văn,
//! header trùng last-wins, hàng ngắn pad `""`, cột thừa bỏ, rỗng/chỉ-header ⇒ `[]`;
//! parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st607-{tag}-{}-{n}", std::process::id()));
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
fn csv_records_parity() {
    let src = r#"use std/csv
use std/json

fn main():
    let rows = match csv.parse("ten,diem\nAn,8\nBinh,9\nCu\n"):
        Ok(r): r
        Err(e): panic(e.message)
    let recs = csv.records(rows)
    print(recs.len())
    match json.encode(recs[0]):
        Ok(s): print(s)
        Err(e): print(e.message)
    print(recs[1]["diem"])
    print(recs[2]["diem"] == "")
    let dup = match csv.parse("a,a\n1,2\n"):
        Ok(r): r
        Err(e): panic(e.message)
    match json.encode(csv.records(dup)[0]):
        Ok(s): print(s)
        Err(e): print(e.message)
    print(csv.records([]).len())
    print(csv.records([["x", "y"]]).len())
"#;
    let a = chay("p", src, false);
    let b = chay("p", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1, "3\n{\"ten\":\"An\",\"diem\":\"8\"}\n9\ntrue\n{\"a\":\"2\"}\n0\n0\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
