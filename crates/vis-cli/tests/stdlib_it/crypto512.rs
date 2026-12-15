// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 128 (VD-525)** — parity interp ≡ VM cho SHA-512/HMAC-SHA512.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-crypto512");
    let p: PathBuf = d.0.join("crypto512.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/crypto

fn main():
    print(crypto.sha512("abc"))
    match crypto.sha512_bytes([97, 98, 99]):
        Ok(s): print(s)
        Err(e): print("err")
    print(crypto.hmac_sha512("key", "The quick brown fox jumps over the lazy dog"))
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
fn crypto512_ba_ham_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    let sha = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
               2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        .replace(' ', "");
    let mac = "b42af09057bac1e2d41708e48a902e09b5ff7f12ab428a4fe86653c73dd248fb\
               82f948a549f7b791a5b41915ee4d1ec3935357e4e2317250d0372afa2ebeeb3a"
        .replace(' ', "");
    assert_eq!(i.1, format!("{sha}\n{sha}\n{mac}\n"), "stdout không khớp");
}
