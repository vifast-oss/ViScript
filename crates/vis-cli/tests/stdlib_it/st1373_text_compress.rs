// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1373 (VD-1007/ADR-039)** — `std/text` + `std/compress`: Unicode tiếng Việt/emoji,
//! gzip/zlib round-trip, lỗi dữ liệu và parity interp ≡ VM.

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
fn st1373_text_unicode_tieng_viet_emoji_parity() {
    let d = super::TamDir::moi("vis-st1373-text");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/text
use std/str

fn main():
    match text.normalize("Tiếng Việt", "NFD"):
        Ok(s):
            print(str.char_count(s))
            match text.normalize(s, "NFC"):
                Ok(lai): print(lai == "Tiếng Việt")
                Err(e): print("err-nfc")
        Err(e): print("err-nfd")
    match text.normalize("Việt", "NFD"):
        Ok(s):
            print(str.char_count(s))
            print(text.graphemes(s).len())
        Err(e): print("err")
    match text.normalize("ﬁ", "NFKC"):
        Ok(s): print(s)
        Err(e): print("err-nfkc")
    match text.normalize("a", "nfx"):
        Ok(s): print("bad")
        Err(e): print("err-form")
    print(text.casefold("ĐẠI HỌC BÁCH KHOA"))
    print(text.casefold("Straße"))
    print(text.casefold("ΟΣ"))
    print(str.join(text.graphemes("Tiếng Việt"), "|"))
    print(text.graphemes("👨‍👩‍👧‍👦").len())
    print(text.graphemes("👍🏽").len())
    print(text.graphemes("🇻🇳🇺🇸").len())
    print(text.graphemes("a\r\nb").len())
    print(text.word_count("  Tiếng Việt\tcó 3 từ  "))
    print(text.word_count(" \t\n"))
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "text");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "text");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "14\ntrue\n6\n4\nfi\nerr-form\nđại học bách khoa\nstrasse\nοσ\nT|i|ế|n|g| |V|i|ệ|t\n1\n1\n2\n3\n5\n0\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st1373_compress_gzip_zlib_roundtrip_va_loi_parity() {
    let d = super::TamDir::moi("vis-st1373-compress");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes
use std/compress

fn main():
    let goc = "ViScript nén tiếng Việt 🇻🇳 — gzip/zlib"
    let b = bytes.from_str(goc)
    match compress.gzip_encode(b):
        Ok(nen):
            print(bytes.len(nen) > 0)
            match compress.gzip_decode(nen):
                Ok(giai):
                    match bytes.to_str(giai):
                        Ok(s): print(s == goc)
                        Err(e): print("err-utf8")
                Err(e): print("err-gzip-decode")
        Err(e): print("err-gzip-encode")
    match compress.gzip_encode(b""):
        Ok(nen):
            match compress.gzip_decode(nen):
                Ok(giai): print(bytes.len(giai))
                Err(e): print("err-empty")
        Err(e): print("err-empty-enc")
    match compress.zlib_encode(b):
        Ok(nen):
            match compress.zlib_decode(nen):
                Ok(giai):
                    match bytes.to_str(giai):
                        Ok(s): print(s == goc)
                        Err(e): print("err-utf8")
                Err(e): print("err-zlib-decode")
        Err(e): print("err-zlib-encode")
    match compress.gzip_decode(bytes.from_str("khong phai gzip")):
        Ok(x): print("bad")
        Err(e): print("err-gzip-hong")
    match compress.zlib_decode(bytes.from_str("khong phai zlib")):
        Ok(x): print("bad")
        Err(e): print("err-zlib-hong")
    match compress.zlib_encode(b"abc"):
        Ok(nen):
            match compress.gzip_decode(nen):
                Ok(x): print("bad-cross")
                Err(e): print("err-cross")
        Err(e): print("err-cross-enc")
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "compress");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "compress");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "true\ntrue\n0\ntrue\nerr-gzip-hong\nerr-zlib-hong\nerr-cross\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st1493_compress_deflate_roundtrip_va_loi_parity() {
    let d = super::TamDir::moi("vis-st1493-deflate");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes
use std/compress

fn main():
    let goc = "ViScript deflate thô RFC 1951 — tiếng Việt 🇻🇳"
    let b = bytes.from_str(goc)
    match compress.deflate_encode(b):
        Ok(nen):
            print(bytes.len(nen) > 0)
            match bytes.to_str(nen):
                Ok(_): print("bad-as-text")
                Err(e): print("raw-bytes")
            match compress.deflate_decode(nen):
                Ok(giai):
                    match bytes.to_str(giai):
                        Ok(s): print(s == goc)
                        Err(e): print("err-utf8")
                Err(e): print("err-deflate-decode")
        Err(e): print("err-deflate-encode")
    match compress.deflate_encode(b""):
        Ok(nen):
            match compress.deflate_decode(nen):
                Ok(giai): print(bytes.len(giai))
                Err(e): print("err-empty-dec")
        Err(e): print("err-empty-enc")
    match compress.deflate_decode(bytes.from_str("khong phai deflate")):
        Ok(x): print("bad")
        Err(e): print("err-deflate-hong")
    match compress.gzip_encode(b"abc"):
        Ok(gz):
            match compress.deflate_decode(gz):
                Ok(x): print("bad-cross-gz")
                Err(e): print("err-cross-gz")
        Err(e): print("err-gz-enc")
    match compress.zlib_encode(b"abc"):
        Ok(zl):
            match compress.deflate_decode(zl):
                Ok(x): print("bad-cross-zl")
                Err(e): print("err-cross-zl")
        Err(e): print("err-zl-enc")
    match compress.deflate_encode(b"abc"):
        Ok(df):
            match compress.gzip_decode(df):
                Ok(x): print("bad-cross-df")
                Err(e): print("err-cross-df")
        Err(e): print("err-df-enc")
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "deflate");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "deflate");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "true
raw-bytes
true
0
err-deflate-hong
err-cross-gz
err-cross-zl
err-cross-df
",
        "stdout: {oi:?}"
    );
}

#[test]
fn st1496_compress_encode_level_roundtrip_va_loi_parity() {
    let d = super::TamDir::moi("vis-st1496-level");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes
use std/compress

fn main():
    let goc = "ViScript encode_level tiếng Việt 🇻🇳 — 0123456789"
    let b = bytes.from_str(goc)
    kiem_tra(b, goc)
    match compress.gzip_encode(b):
        Ok(mac):
            match compress.gzip_encode_level(b, 6):
                Ok(lv): print(mac == lv)
                Err(e): print("err-gz-eq")
        Err(e): print("err-gz-mac")
    match compress.zlib_encode(b):
        Ok(mac):
            match compress.zlib_encode_level(b, 6):
                Ok(lv): print(mac == lv)
                Err(e): print("err-zl-eq")
        Err(e): print("err-zl-mac")
    match compress.deflate_encode(b):
        Ok(mac):
            match compress.deflate_encode_level(b, 6):
                Ok(lv): print(mac == lv)
                Err(e): print("err-df-eq")
        Err(e): print("err-df-mac")
    match compress.gzip_encode_level(b, -1):
        Ok(x): print("bad")
        Err(e): print("err-gz-neg")
    match compress.gzip_encode_level(b, 10):
        Ok(x): print("bad")
        Err(e): print("err-gz-10")
    match compress.zlib_encode_level(b, -1):
        Ok(x): print("bad")
        Err(e): print("err-zl-neg")
    match compress.zlib_encode_level(b, 10):
        Ok(x): print("bad")
        Err(e): print("err-zl-10")
    match compress.deflate_encode_level(b, -1):
        Ok(x): print("bad")
        Err(e): print("err-df-neg")
    match compress.deflate_encode_level(b, 10):
        Ok(x): print("bad")
        Err(e): print("err-df-10")

fn kiem_tra(b: bytes, goc: str):
    match compress.gzip_encode_level(b, 0):
        Ok(nen0):
            match compress.gzip_decode(nen0):
                Ok(g):
                    match bytes.to_str(g):
                        Ok(s): print(s == goc)
                        Err(e): print("err-gz-0")
                Err(e): print("err-gz-0-dec")
            match compress.gzip_encode_level(b, 9):
                Ok(nen9):
                    match compress.gzip_decode(nen9):
                        Ok(g):
                            match bytes.to_str(g):
                                Ok(s): print(s == goc)
                                Err(e): print("err-gz-9")
                        Err(e): print("err-gz-9-dec")
                Err(e): print("err-gz-9-enc")
        Err(e): print("err-gz-0-enc")
    match compress.zlib_encode_level(b, 0):
        Ok(nen0):
            match compress.zlib_decode(nen0):
                Ok(g):
                    match bytes.to_str(g):
                        Ok(s): print(s == goc)
                        Err(e): print("err-zl-0")
                Err(e): print("err-zl-0-dec")
            match compress.zlib_encode_level(b, 9):
                Ok(nen9):
                    match compress.zlib_decode(nen9):
                        Ok(g):
                            match bytes.to_str(g):
                                Ok(s): print(s == goc)
                                Err(e): print("err-zl-9")
                        Err(e): print("err-zl-9-dec")
                Err(e): print("err-zl-9-enc")
        Err(e): print("err-zl-0-enc")
    match compress.deflate_encode_level(b, 0):
        Ok(nen0):
            match compress.deflate_decode(nen0):
                Ok(g):
                    match bytes.to_str(g):
                        Ok(s): print(s == goc)
                        Err(e): print("err-df-0")
                Err(e): print("err-df-0-dec")
            match compress.deflate_encode_level(b, 9):
                Ok(nen9):
                    match compress.deflate_decode(nen9):
                        Ok(g):
                            match bytes.to_str(g):
                                Ok(s): print(s == goc)
                                Err(e): print("err-df-9")
                        Err(e): print("err-df-9-dec")
                Err(e): print("err-df-9-enc")
        Err(e): print("err-df-0-enc")
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "level");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "level");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "true\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\nerr-gz-neg\nerr-gz-10\nerr-zl-neg\nerr-zl-10\nerr-df-neg\nerr-df-10\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st1373_chan_sai_kieu_kieu_tinh() {
    let d = super::TamDir::moi("vis-st1373-type");
    for (tag, src, can) in [
        (
            "text",
            "use std/text\n\nfn main():\n    print(text.casefold(1))\n",
            "`str`",
        ),
        (
            "compress",
            "use std/compress\n\nfn main():\n    print(compress.gzip_encode(\"x\"))\n",
            "`bytes`",
        ),
    ] {
        let p = d.0.join(format!("sai-{tag}.vis"));
        std::fs::write(&p, src).expect("ghi tệp");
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
        assert!(!o.status.success(), "{tag}: phải báo lỗi kiểu: {out}");
        assert!(
            out.contains(can),
            "{tag}: thiếu chẩn đoán kiểu `{can}`: {out}"
        );
    }
}
