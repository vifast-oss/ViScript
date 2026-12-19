// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1382 (VD-1007/ADR-039)** — parity interp ≡ VM cho `crypto.blake3`/`crypto.blake3_bytes`
//! và vector chính thức BLAKE3.

use std::process::Command;

fn chay(engine: Option<&str>) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-blake3");
    let p = d.0.join("blake3.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/crypto

fn main():
    print(crypto.blake3(""))
    print(crypto.blake3("abc"))
    print(crypto.blake3("hello world"))
    match crypto.blake3_bytes([97, 98, 99]):
        Ok(s): print(s)
        Err(e): print("err-bytes")
    match crypto.blake3_bytes([]):
        Ok(s): print(s)
        Err(e): print("err-rong")
    match crypto.blake3_bytes([256]):
        Ok(s): print("bad-256")
        Err(e): print("err-256")
    match crypto.blake3_bytes([-1]):
        Ok(s): print("bad-neg")
        Err(e): print("err-neg")
"#,
    )
    .expect("ghi tệp");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.arg("run").arg("--no-cache");
    if let Some(e) = engine {
        cmd.arg(e);
    }
    let o = cmd.arg(&p).output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st1382_blake3_parity_interp_va_vm_mac_dinh() {
    let i = chay(Some("--interp"));
    let v = chay(None);
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm mặc định exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM mặc định");
    assert_eq!(
        i.1,
        concat!(
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262\n",
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85\n",
            "d74981efa70a0c880b8d8c1985d075dbcbf679b99a5f9914e5aaf96b831a9e24\n",
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85\n",
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262\n",
            "err-256\n",
            "err-neg\n",
        ),
        "stdout không khớp: {:?}",
        i.1
    );
}

/// **ST-1429** — `crypto.blake3_keyed` / `blake3_keyed_bytes` (khóa đúng 32 byte) parity
/// interp≡VM: vector `keyed_hash` rỗng/1 byte từ `test_vectors.json`, lỗi khóa sai độ dài và
/// byte ngoài miền trả `Err(Error{kind:"crypto", code:...})`.
#[test]
fn st1429_blake3_keyed_parity() {
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/crypto

fn main():
    let k = "whats the Elvish word for friend"
    match crypto.blake3_keyed(k, ""):
        Ok(s): print("k0=" + s)
        Err(e): print("e0=" + e.message)
    match crypto.blake3_keyed_bytes(k, [0]):
        Ok(s): print("k1=" + s)
        Err(e): print("e1=" + e.message)
    match crypto.blake3_keyed("ngan", "x"):
        Ok(_): print("bad-short")
        Err(e): print("short=" + e.kind + "|" + e.code)
    match crypto.blake3_keyed(k + "x", "x"):
        Ok(_): print("bad-long")
        Err(e): print("long=" + e.kind + "|" + e.code)
    match crypto.blake3_keyed_bytes(k, [256]):
        Ok(_): print("bad-256")
        Err(e): print("b256=" + e.kind + "|" + e.code)
"#;
    let run = |engine: Option<&str>| {
        let d = super::TamDir::moi("vis-blake3-keyed");
        let p = d.0.join("bk.vis");
        std::fs::write(&p, src).expect("ghi");
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.arg("run").arg("--no-cache");
        if let Some(e) = engine {
            c.arg(e);
        }
        let o = c.arg(&p).output().expect("chạy vis");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let a = run(Some("--interp"));
    let b = run(None);
    assert_eq!(a.0, 0, "interp: {}", a.2);
    assert_eq!(b.0, 0, "vm: {}", b.2);
    assert_eq!(a.1, b.1, "interp ≠ VM");
    assert_eq!(
        a.1,
        "k0=92b2b75604ed3c761f9d6f62392c8a9227ad0ea3f09573e783f1498a4ed60d26\n\
         k1=6d7878dfff2f485635d39013278ae14f1454b8c0a3a2d34bc1ab38228a80c95b\n\
         short=crypto|crypto.blake3_keyed\n\
         long=crypto|crypto.blake3_keyed\n\
         b256=crypto|crypto.blake3_keyed_bytes\n"
    );
}
