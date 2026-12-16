// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-875 (VD-899)** — `std/bit` 7 phép bit + đọc/ghi `u16/u32/u64` LE/BE trên `std/bytes`.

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
fn st875_bit_va_bytes_endian_parity() {
    let d = super::TamDir::moi("vis-st875-bit");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bit
use std/bytes

fn lay(r: Result[int, Error]) -> int:
    match r:
        Ok(v): v
        Err(e): panic(e.message)

fn main():
    print(bit.band(12, 10))
    print(bit.bor(12, 10))
    print(bit.bxor(12, 10))
    print(bit.bnot(0))
    print(lay(bit.shl(1, 4)))
    print(lay(bit.shr(-8, 2)))
    print(lay(bit.ushr(-1, 1)))
    match bytes.from_hex("0102030405060708"):
        Ok(b):
            match bytes.read_u16_le(b, 0):
                Some(n): print(n)
                None: print("none")
            match bytes.read_u16_be(b, 0):
                Some(n): print(n)
                None: print("none")
            match bytes.read_u32_le(b, 0):
                Some(n): print(n)
                None: print("none")
            match bytes.read_u32_be(b, 0):
                Some(n): print(n)
                None: print("none")
            match bytes.read_u64_le(b, 0):
                Some(n): print(n)
                None: print("none")
            match bytes.read_u64_be(b, 0):
                Some(n): print(n)
                None: print("none")
            match bytes.read_u16_le(b, 7):
                Some(n): print(n)
                None: print("oob")
            match bytes.write_u16_be(b, 2, 43981):
                Ok(b2): print(bytes.hex(b2))
                Err(e): print("err-u16")
            match bytes.write_u32_le(b, 4, 305419896):
                Ok(b3): print(bytes.hex(b3))
                Err(e): print("err-u32")
            match bytes.write_u64_be(b, 0, 1):
                Ok(b4): print(bytes.hex(b4))
                Err(e): print("err-u64")
            match bytes.write_u16_le(b, 0, 65536):
                Ok(_): print("bad")
                Err(e): print("u16-range")
            match bytes.write_u32_le(b, 0, 4294967296):
                Ok(_): print("bad2")
                Err(e): print("u32-range")
            match bytes.write_u16_le(b, 7, 1):
                Ok(_): print("bad3")
                Err(e): print("oob-write")
        Err(e): print("hex-err")
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "bit");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "bit");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "8\n14\n6\n-1\n16\n-2\n9223372036854775807\n513\n258\n67305985\n16909060\n578437695752307201\n72623859790382856\noob\n0102abcd05060708\n0102030478563412\n0000000000000001\nu16-range\nu32-range\noob-write\n",
        "stdout: {oi:?}"
    );

    let shift_src = r#"use std/bit

fn main():
    match bit.shl(1, 64):
        Ok(v): print(v)
        Err(e): print(e.message)
    match bit.shr(8, -1):
        Ok(v): print(v)
        Err(e): print(e.message)
    match bit.ushr(-1, 63):
        Ok(v): print(v)
        Err(e): print(e.message)
"#;
    let (ct, ot, et) = chay(&d.0, shift_src, "--vm", "shift");
    assert_eq!(ct, 0, "shift ngoài 0..=63 phải Err, không trap: {et}");
    let (cti, oti, eti) = chay(&d.0, shift_src, "--interp", "shift-i");
    assert_eq!(cti, 0, "interp: {eti}");
    assert_eq!(oti, ot, "interp ≢ vm");
    assert!(
        ot.contains("số đếm dịch chuyển phải trong 0..=63, được 64"),
        "{ot}"
    );
    assert!(ot.contains("-1"), "{ot}");
    assert_eq!(ot.lines().last(), Some("1"), "ushr(-1, 63) = 1: {ot}");
}
