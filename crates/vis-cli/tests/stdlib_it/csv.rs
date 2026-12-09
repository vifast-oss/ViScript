// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 123 (VD-520)** — parity interp ≡ VM cho `std.csv` RFC 4180 (thuần Rust).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn chay(engine: &str) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-csv-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("csv.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std.csv

fn main():
    match csv.parse("a,b\r\n\"x,y\",\"z\"\"q\"\r\n"):
        Ok(rows): print(csv.encode(rows))
        Err(e): print("err")
    print(csv.encode([["a", "b,c"], ["x\"y", "dòng\nmới"]]))
    match csv.parse("\"chưa đóng"):
        Ok(rows): print("bad")
        Err(e): print("parse err")
"#,
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg(engine)
        .arg(&p)
        .output()
        .expect("chạy vis");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn csv_hai_ham_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "a,b\r\n\"x,y\",\"z\"\"q\"\na,\"b,c\"\r\n\"x\"\"y\",\"dòng\nmới\"\nparse err\n",
        "stdout không khớp"
    );
}
