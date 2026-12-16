// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-702 (VD-753)** — `std/hash.crc32`: vector chuẩn + parity interp ≡ VM.

use std::path::Path;
use std::process::Command;

fn chay(p: &Path, engine: &str) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn hai_duong(src: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-hash-crc32");
    let p = d.0.join("hash.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp");
    let a = chay(&p, "--interp");
    let b = chay(&p, "--vm");
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

#[test]
fn crc32_vector_chuan_va_parity() {
    let src = r#"use std/bytes
use std/hash
fn main():
    print(hash.crc32(bytes.from_str("")))
    print(hash.crc32(bytes.from_str("123456789")))
    print(hash.crc32(bytes.from_str("The quick brown fox jumps over the lazy dog")))
    print(hash.crc32(bytes.from_str("Tiếng Việt")))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "0\n3421780262\n1095738169\n1010232344\n");
}

#[test]
fn crc32_chan_sai_kieu() {
    let d = super::TamDir::moi("vis-hash-chan");
    let p = d.0.join("main.vis");
    std::fs::write(
        &p,
        "use std/hash\n\nfn main():\n    print(hash.crc32(\"x\"))\n",
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(out.contains("cần `bytes`, được `str`"), "{out}");
    assert!(out.contains("bytes.from_str(s)"), "thiếu gợi ý: {out}");
}
