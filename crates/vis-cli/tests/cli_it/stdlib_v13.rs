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

fn vis_env(cwd: &PathBuf, args: &[&str], envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.current_dir(cwd).args(args);
    for (k, v) in envs {
        c.env(k, v);
    }
    let o = c.output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn chay_hai_duong(tag: &str, src: &str) -> String {
    chay_hai_duong_env(tag, src, &[])
}

fn chay_hai_duong_env(tag: &str, src: &str, envs: &[(&str, &str)]) -> String {
    let d = tmp_dir(tag);
    let script = d.join("main.vis");
    std::fs::write(&script, src).expect("write script");
    let sp = script.to_str().unwrap();
    let (ci, oi, ei) = vis_env(&d, &["run", "--no-strict-caps", "--interp", sp], envs);
    let (cv, ov, ev) = vis_env(&d, &["run", "--no-strict-caps", sp], envs);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(ci, 0, "interp lỗi [{tag}]: {ei}\nstdout: {oi}");
    assert_eq!(cv, 0, "vm lỗi [{tag}]: {ev}\nstdout: {ov}");
    assert_eq!(oi, ov, "interp≡vm lệch [{tag}]");
    oi
}

#[test]
fn time_format_utc_roundtrip() {
    let src = r#"use std/time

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
    let src = r#"use std/time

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
    let src = r#"use std/crypto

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
    let src = r#"use std/crypto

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
    let src = r#"use std/crypto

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
    let src = r#"use std/crypto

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

#[test]
fn crypto_hmac_rfc4231_va_key_dai() {
    let src = r#"use std/crypto

fn main():
    print(crypto.hmac_sha256("Jefe", "what do ya want for nothing?"))
    let k = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk"
    print(crypto.hmac_sha256(k, "msg"))
"#;
    let out = chay_hai_duong("hmac-rfc", src);
    let case2 = "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";
    let key80 = "6c0ef9343f64d60e10e393142e97ab0ffb0d1a472a1339a52db76104cf88da1e";
    assert_eq!(out, format!("{case2}\n{key80}\n"));
}

#[test]
fn time_truoc_1970_va_nam_nhuan() {
    let src = r#"use std/time

fn main():
    match time.format_utc(-86400000):
        Ok(v): print(v)
        Err(_): print("err")
    match time.parse_utc("1969-12-31T00:00:00.000Z"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.parse_utc("2000-02-29T00:00:00Z"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.parse_utc("2024-02-29T00:00:00Z"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.parse_utc("1900-02-29T00:00:00Z"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.parse_utc("2025-02-29T00:00:00Z"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.from_utc(1900, 2, 29, 0, 0, 0, 0):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.from_utc(2000, 2, 29, 0, 0, 0, 0):
        Ok(_): print("ok")
        Err(_): print("err")
"#;
    let out = chay_hai_duong("time-leap", src);
    assert_eq!(
        out,
        "1969-12-31T00:00:00.000Z\n-86400000\nok\nok\nerr\nerr\nerr\nok\n"
    );
}

#[test]
fn st1375_time_rfc3339_va_so_hoc_parity() {
    let src = r#"use std/time

fn main():
    let goc = match time.parse_rfc3339("2026-12-01T00:00:00.000Z"):
        Ok(v): v
        Err(_): -1
    match time.format_rfc3339(goc):
        Ok(s): print(s)
        Err(_): print("err")
    match time.parse_rfc3339("2026-12-01T07:00:00+07:00"):
        Ok(v): print(v == goc)
        Err(_): print(false)
    match time.parse_rfc3339("2026-11-30T18:30:00-05:30"):
        Ok(v): print(v == goc)
        Err(_): print(false)
    match time.parse_rfc3339("2024-02-29T00:00:00.12Z"):
        Ok(v):
            match time.format_rfc3339(v):
                Ok(s): print(s)
                Err(_): print("err")
        Err(_): print("err")
    match time.parse_rfc3339("2023-02-29T00:00:00Z"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.parse_rfc3339("2026-12-01T00:00:00"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.parse_rfc3339("0000-01-01T00:00:00Z"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.parse_rfc3339("9999-12-31T23:59:59.999Z"):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.format_rfc3339_offset(goc, 420):
        Ok(s): print(s)
        Err(_): print("err")
    match time.format_rfc3339_offset(goc, -330):
        Ok(s): print(s)
        Err(_): print("err")
    match time.format_rfc3339_offset(goc, 1440):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.add_ms(goc, 86_400_000):
        Ok(v):
            match time.format_rfc3339(v):
                Ok(s): print(s)
                Err(_): print("err")
        Err(_): print("err")
    match time.add_ms(253402300799999, 1):
        Ok(_): print("ok")
        Err(_): print("err")
    match time.start_of_day(goc + 3_600_000):
        Ok(v):
            match time.format_rfc3339(v):
                Ok(s): print(s)
                Err(_): print("err")
        Err(_): print("err")
    match time.start_of_day(-1):
        Ok(v):
            match time.format_rfc3339(v):
                Ok(s): print(s)
                Err(_): print("err")
        Err(_): print("err")
    match time.now_rfc3339():
        Ok(s):
            match time.parse_rfc3339(s):
                Ok(_): print("now ok")
                Err(_): print("now err")
        Err(_): print("now err")
"#;
    let out = chay_hai_duong("time-rfc3339", src);
    assert_eq!(
        out,
        "2026-12-01T00:00:00.000Z\ntrue\ntrue\n2024-02-29T00:00:00.120Z\nerr\nerr\nok\nok\n2026-12-01T07:00:00.000+07:00\n2026-11-30T18:30:00.000-05:30\nerr\n2026-12-02T00:00:00.000Z\nerr\n2026-12-01T00:00:00.000Z\n1969-12-31T00:00:00.000Z\nnow ok\n"
    );
}

fn tz_days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y as i128 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i128;
    let d = d as i128;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as i64
}

fn tz_epoch(y: i64, m: i64, d: i64, h: i64, mi: i64, s: i64) -> i64 {
    tz_days_from_civil(y, m, d) * 86_400 + h * 3600 + mi * 60 + s
}

fn tz_header(version: u8, timecnt: usize, typecnt: usize, charcnt: usize) -> Vec<u8> {
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"TZif");
    h.push(version);
    h.extend_from_slice(&[0u8; 15]);
    for v in [0usize, 0, 0, timecnt, typecnt, charcnt] {
        h.extend_from_slice(&(v as u32).to_be_bytes());
    }
    h
}

fn tz_block(tsize: usize, transitions: &[(i64, u8)], types: &[(i32, u8, &str)]) -> Vec<u8> {
    let mut chars = Vec::new();
    let mut abbr = Vec::new();
    for &(_, _, name) in types {
        abbr.push(chars.len() as u8);
        chars.extend_from_slice(name.as_bytes());
        chars.push(0);
    }
    let mut out = Vec::new();
    for &(t, _) in transitions {
        if tsize == 4 {
            out.extend_from_slice(&(t as i32).to_be_bytes());
        } else {
            out.extend_from_slice(&t.to_be_bytes());
        }
    }
    for &(_, idx) in transitions {
        out.push(idx);
    }
    for (i, &(off, dst, _)) in types.iter().enumerate() {
        out.extend_from_slice(&off.to_be_bytes());
        out.push(dst);
        out.push(abbr[i]);
    }
    out.extend_from_slice(&chars);
    out
}

fn ghi_tzif_v2(
    root: &std::path::Path,
    name: &str,
    transitions: &[(i64, u8)],
    types: &[(i32, u8, &str)],
    footer: &str,
) {
    let charcnt: usize = types.iter().map(|(_, _, n)| n.len() + 1).sum();
    let mut out = tz_header(b'2', transitions.len(), types.len(), charcnt);
    out.extend_from_slice(&tz_block(4, transitions, types));
    out.extend_from_slice(&tz_header(b'2', transitions.len(), types.len(), charcnt));
    out.extend_from_slice(&tz_block(8, transitions, types));
    out.push(b'\n');
    out.extend_from_slice(footer.as_bytes());
    out.push(b'\n');
    let p = root.join(name);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, out).unwrap();
}

/// **ST-1385 (0.13-4a/ADR-037)** — parity interp≡VM cho `time.zone_offset` và
/// `time.format_rfc3339_zone` bằng tzdb fixture TZif v2 (không phụ thuộc tzdb hệ thống).
#[test]
fn st1385_time_zone_parity() {
    let d = tmp_dir("time-zone");
    let root = d.join("zoneinfo");
    std::fs::create_dir_all(&root).unwrap();
    ghi_tzif_v2(&root, "Asia/Tokyo", &[], &[(32400, 0, "JST")], "JST-9");
    let ny_trans = [
        (tz_epoch(2026, 3, 8, 7, 0, 0), 1u8),
        (tz_epoch(2026, 11, 1, 6, 0, 0), 0u8),
    ];
    let ny_types = [(-18000, 0, "EST"), (-14400, 1, "EDT")];
    ghi_tzif_v2(
        &root,
        "America/New_York",
        &ny_trans,
        &ny_types,
        "EST5EDT,M3.2.0,M11.1.0",
    );
    let root_s = root.to_str().unwrap().to_string();
    let src = r#"use std/time

fn main():
    let ms = match time.parse_rfc3339("2026-01-15T20:30:00.000Z"):
        Ok(v): v
        Err(_): -1
    match time.zone_offset(ms, "Asia/Tokyo"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.format_rfc3339_zone(ms, "Asia/Tokyo"):
        Ok(v): print(v)
        Err(_): print("err")
    let ny_w = match time.parse_rfc3339("2026-01-15T12:00:00Z"):
        Ok(v): v
        Err(_): 0
    match time.zone_offset(ny_w, "America/New_York"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.format_rfc3339_zone(ny_w, "America/New_York"):
        Ok(v): print(v)
        Err(_): print("err")
    let ny_s = match time.parse_rfc3339("2026-07-15T12:00:00Z"):
        Ok(v): v
        Err(_): 0
    match time.zone_offset(ny_s, "America/New_York"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.format_rfc3339_zone(ny_s, "America/New_York"):
        Ok(v): print(v)
        Err(_): print("err")
    let truoc = match time.parse_rfc3339("2026-03-08T06:59:59Z"):
        Ok(v): v
        Err(_): 0
    let sau = match time.parse_rfc3339("2026-03-08T07:00:00Z"):
        Ok(v): v
        Err(_): 0
    match time.zone_offset(truoc, "America/New_York"):
        Ok(v): print(v == -300)
        Err(_): print("err")
    match time.zone_offset(sau, "America/New_York"):
        Ok(v): print(v == -240)
        Err(_): print("err")
    match time.format_rfc3339_zone(truoc, "America/New_York"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.format_rfc3339_zone(sau, "America/New_York"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.zone_offset(ny_w, "UTC"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.zone_offset(ny_w, "utc"):
        Ok(v): print(v)
        Err(_): print("err")
    match time.format_rfc3339_zone(ny_w, "UTC"):
        Ok(v): print(v)
        Err(_): print("err")
    for bad in ["", "../etc/passwd", "/etc/passwd", "Khong/Co"]:
        match time.zone_offset(ny_w, bad):
            Ok(_): print("ok")
            Err(_): print("err")
        match time.format_rfc3339_zone(ny_w, bad):
            Ok(_): print("ok")
            Err(_): print("err")
    match time.format_rfc3339_zone(253402300799999, "Asia/Tokyo"):
        Ok(_): print("ok")
        Err(_): print("err")
"#;
    let out = chay_hai_duong_env("time-zone", src, &[("VIS_TZDIR", &root_s)]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(
        out,
        "540\n2026-01-16T05:30:00.000+09:00\n-300\n2026-01-15T07:00:00.000-05:00\n-240\n2026-07-15T08:00:00.000-04:00\ntrue\ntrue\n2026-03-08T01:59:59.000-05:00\n2026-03-08T03:00:00.000-04:00\n0\n0\n2026-01-15T12:00:00.000+00:00\nerr\nerr\nerr\nerr\nerr\nerr\nerr\nerr\nerr\n"
    );
}

#[test]
fn crypto_sha256_rong_va_byte_sai() {
    let src = r#"use std/crypto

fn main():
    print(crypto.sha256(""))
    match crypto.sha256_bytes([-1]):
        Ok(_): print("ok")
        Err(_): print("err")
"#;
    let out = chay_hai_duong("sha256-empty", src);
    let rong = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(out, format!("{rong}\nerr\n"));
}
