// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-400c** (Sóng 90, Track v1.3, ADR-008) — E2E interp≡VM cho 9 hàm stdlib mới:
//! `time.format_utc/parse_utc/from_utc`, `crypto.sha256/sha256_bytes/hmac_sha256/ct_eq/hex_encode/hex_decode`.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn tmp_dir(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-stdlib-v13-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn vis(cwd: &PathBuf, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn chay_hai_duong(tag: &str, src: &str) -> String {
    let d = tmp_dir(tag);
    let script = d.join("main.vis");
    std::fs::write(&script, src).expect("write script");
    let sp = script.to_str().unwrap();
    let (ci, oi, ei) = vis(&d, &["run", sp]);
    let (cv, ov, ev) = vis(&d, &["run", "--vm", sp]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(ci, 0, "interp lỗi [{tag}]: {ei}\nstdout: {oi}");
    assert_eq!(cv, 0, "vm lỗi [{tag}]: {ev}\nstdout: {ov}");
    assert_eq!(oi, ov, "interp≡vm lệch [{tag}]");
    oi
}

#[test]
fn time_format_utc_roundtrip() {
    let src = r#"use std.time

fn main():
    let ms = match time.from_utc(2026, 12, 1, 0, 0, 0, 0):
        Ok(v): v
        Err(_): -1
    let s = match time.format_utc(ms):
        Ok(v): v
        Err(_): ""
    print(s)
    let ms2 = match time.parse_utc("2026-12-01T00:00:00.000Z"):
        Ok(v): v
        Err(_): -2
    print(ms2 == ms)
    match time.parse_utc("2026-12-01T07:00:00+07:00"):
        Ok(v): print(v == ms)
        Err(_): print(false)
"#;
    let out = chay_hai_duong("time-fmt", src);
    assert_eq!(out, "2026-12-01T00:00:00.000Z\ntrue\ntrue\n");
}

#[test]
fn time_bien_va_loi() {
    let src = r#"use std.time

fn main():
    match time.format_utc(-62167219200001):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.from_utc(2026, 2, 30, 0, 0, 0, 0):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.parse_utc("2026-12-01T00:00:00"):
        Ok(_): print("ok")
        Err(_): print("err")
"#;
    let out = chay_hai_duong("time-err", src);
    assert_eq!(out, "err\nerr\nerr\n");
}

#[test]
fn crypto_sha256_va_bytes() {
    let src = r#"use std.crypto

fn main():
    print(crypto.sha256("abc"))
    let bs = [97, 98, 99]
    match crypto.sha256_bytes(bs):
        Ok(v): print(v)
        Err(_): print("err")
    match crypto.sha256_bytes([256]):
        Ok(_): print("ok")
        Err(_): print("err")
"#;
    let out = chay_hai_duong("sha256", src);
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(out, format!("{hash}\n{hash}\nerr\n"));
}

#[test]
fn crypto_hmac_va_ct_eq() {
    let src = r#"use std.crypto

fn main():
    print(crypto.hmac_sha256("key", "msg"))
    print(crypto.ct_eq("abc", "abc"))
    print(crypto.ct_eq("abc", "abd"))
    print(crypto.ct_eq("abc", "ab"))
"#;
    let out = chay_hai_duong("hmac", src);
    let ky_vong = "2d93cbc1be167bcb1637a4a23cbff01a7878f0c50ee833954ea5221bb1b8c628";
    assert_eq!(out, format!("{ky_vong}\ntrue\nfalse\nfalse\n"));
}

#[test]
fn crypto_hex_encode_decode() {
    let src = r#"use std.crypto

fn main():
    match crypto.hex_encode([0, 15, 255, 16]):
        Ok(v): print(v)
        Err(_): print("err")
    match crypto.hex_decode("00ff10"):
        Ok(v): print(len(v))
        Err(_): print("err")
    match crypto.hex_decode("0f"):
        Ok(_): print("ok")
        Err(_): print("err")
    match crypto.hex_decode("0g"):
        Ok(_): print("ok")
        Err(_): print("err")
"#;
    let out = chay_hai_duong("hex", src);
    assert_eq!(out, "000fff10\n3\nok\nerr\n");
}

#[test]
fn crypto_hex_roundtrip_bytes() {
    let src = r#"use std.crypto

fn main():
    let bs = [1, 2, 3, 254, 255]
    let hex = match crypto.hex_encode(bs):
        Ok(v): v
        Err(_): ""
    print(hex)
    match crypto.hex_decode(hex):
        Ok(v):
            print(len(v))
            print(v[0])
            print(v[4])
        Err(_): print("err")
"#;
    let out = chay_hai_duong("hex-rt", src);
    assert_eq!(out, "010203feff\n5\n1\n255\n");
}
