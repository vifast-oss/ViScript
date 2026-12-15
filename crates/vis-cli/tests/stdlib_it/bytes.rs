// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 131 (VD-528)** — parity interp ≡ VM cho `std.bytes` (kiểu `bytes` thật).

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-bytes");
    let p: PathBuf = d.0.join("bytes.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.len(b"a\x00\xff"))
    print(bytes.hex(b"\x00\x0f\xff"))
    match bytes.to_str(bytes.from_str("a😀")):
        Ok(s): print(s == "a😀")
        Err(e): print("err")
    match bytes.to_str(b"\xff"):
        Ok(s): print("bad")
        Err(e): print("utf8 err")
    print(bytes.hex(bytes.slice(b"abcd", 1, 3)))
    print(bytes.hex(bytes.slice(b"abcd", -2, 99)))
    print(bytes.hex(bytes.slice(b"abcd", 2, 1)) == "")
    print(bytes.hex(bytes.concat(b"ab", b"cd")))
    print(bytes.starts_with(b"abc", b"ab"))
    print(bytes.ends_with(b"abc", b"bc"))
    match bytes.index_of(b"abab", b"ab"):
        Some(i): print(i)
        None: print(-1)
    match bytes.index_of(b"abc", b"zz"):
        Some(i): print(i)
        None: print(-1)
    match bytes.index_of(b"abc", b""):
        Some(i): print(i)
        None: print(-1)
    print(bytes.list(b"\x00\xff") == [0, 255])
    print(bytes.hex(b"") == "")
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
fn bytes_from_hex_parity() {
    let d = super::TamDir::moi("vis-bytes-hex");
    let p: PathBuf = d.0.join("bytes_hex.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    match bytes.from_hex("00ffAB"):
        Ok(b): print(bytes.hex(b))
        Err(e): print("bad")
    match bytes.from_hex(""):
        Ok(b): print(bytes.len(b))
        Err(e): print("bad")
    match bytes.from_hex("0g"):
        Ok(b): print("bad")
        Err(e): print(e.message)
    match bytes.from_hex("abc"):
        Ok(b): print("bad")
        Err(e): print(e.message)
"#,
    )
    .expect("ghi tệp");
    let chay = |engine: &str| {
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
    };
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "00ffab\n0\n`bytes.from_hex`: ký tự hex không hợp lệ tại vị trí byte 1\n`bytes.from_hex`: chuỗi hex có độ dài lẻ tại vị trí byte 3\n",
        "stdout không khớp"
    );
}

#[test]
fn bytes_muoi_ham_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "3\n000fff\ntrue\nutf8 err\n6263\n6364\ntrue\n61626364\ntrue\ntrue\n0\n-1\n0\ntrue\ntrue\n",
        "stdout không khớp"
    );
}
