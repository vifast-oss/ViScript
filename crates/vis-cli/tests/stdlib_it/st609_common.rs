// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-609 (VD-676)** — `csv.encode_records`: map → CSV có header theo `cols`; thiếu khoá `""`,
//! thừa khoá bỏ, `cols` rỗng ⇒ `Err`, `recs` rỗng ⇒ chỉ header; round-trip với `csv.records`;
//! parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st609-{tag}-{}-{n}", std::process::id()));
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
fn csv_encode_records_parity() {
    let src = r#"use std/csv

fn main():
    let recs: list[map[str, str]] = [{"ten": "An", "diem": "8"}, {"ten": "Bình, \"B\"", "diem": "9"}]
    let out = match csv.encode_records(recs, ["ten", "diem"]):
        Ok(s): s
        Err(e): panic(e.message)
    let lines = out.split("\r\n")
    print(lines.len())
    print(lines[0])
    print(lines[2])
    match csv.parse(out):
        Ok(rows):
            let recs2 = csv.records(rows)
            print(recs2.len())
            print(recs2[1]["ten"])
            print(recs2[1]["diem"])
        Err(e): print("parse loi: " + e.message)
    match csv.encode_records([], ["a", "b"]):
        Ok(s): print("header-only: [" + s + "]")
        Err(e): print("loi: " + e.message)
    match csv.encode_records(recs, []):
        Ok(_): print("KHONG-DUOC")
        Err(e): print("cols-rong: " + str(e.message.len() > 0))
"#;
    let a = chay("p", src, false);
    let b = chay("p", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(
        a.1,
        "3\nten,diem\n\"Bình, \"\"B\"\"\",9\n2\nBình, \"B\"\n9\nheader-only: [a,b]\ncols-rong: true\n",
        "stdout bất ngờ: {:?}",
        a.1
    );
    assert_eq!(a.1, b.1, "interp ≢ vm");
}
