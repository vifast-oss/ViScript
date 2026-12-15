// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 137 (VD-535)** — parity interp ≡ VM cho `csv.parse_with`/`csv.encode_with`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-csv-delim");
    let p: PathBuf = d.0.join("csv_delim.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/csv

fn main():
    let rows = match csv.parse_with("a\tb\r\n1\t2", "\t"):
        Ok(v): v
        Err(e): panic("tsv")
    print(len(rows))
    match csv.parse_with("x;\"y;z\"\r\n", ";"):
        Ok(v):
            print(len(v))
            print(len(v[0]))
        Err(e): panic("semi")
    match csv.encode_with([["a", "b\tc"], ["1", "2"]], "\t"):
        Ok(s): print(s)
        Err(e): print("err")
    match csv.parse_with("a,b", ";"):
        Ok(v): print(len(v[0]))
        Err(e): print("err")
    match csv.parse_with("a", "||"):
        Ok(v): print("bad")
        Err(e): print("bad delim")
    match csv.encode_with([["a"]], "\n"):
        Ok(s): print("bad")
        Err(e): print("bad delim")
"#,
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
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
fn csv_delimiter_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "2\n1\n2\na\t\"b\tc\"\r\n1\t2\n1\nbad delim\nbad delim\n",
        "stdout không khớp"
    );
}
