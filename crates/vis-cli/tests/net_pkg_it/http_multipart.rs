// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1449 (0.16-2/VD-1043)** — CLI E2E `http.parse_multipart`: tyck + dispatch + parity
//! interp ≡ VM, parse thân form-data (field + file + escape), và lỗi data trả `Err` không trap.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-http-mp-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi chương trình");
    p
}

fn chay(p: &Path, vm: bool) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(p).output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st1449_parse_multipart_ok_va_loi_parity() {
    let d = tam("it");
    let p = ghi(
        &d,
        "mp",
        r#"use std/http
use std/map

fn main():
    let ct = "multipart/form-data; boundary=xyz"
    let raw = "--xyz\r\nContent-Disposition: form-data; name=\"\u{74}en\"\r\n\r\nViScript\r\n--xyz\r\nContent-Disposition: form-data; name=\"tep\"; filename=\"a.txt\"\r\nContent-Type: text/plain\r\n\r\nnoi dung\r\n--xyz--"
    match http.parse_multipart(ct, raw):
        Ok(ps):
            print(ps.len())
            for p in ps:
                let n = map.get_or(p, "name", "")
                let f = map.get_or(p, "filename", "")
                let c = map.get_or(p, "content_type", "")
                let b = map.get_or(p, "body", "")
                print(n + "|" + f + "|" + c + "|" + b)
        Err(e): print("ERR " + e.message)
    match http.parse_multipart("text/plain", raw):
        Ok(_): print("BAD")
        Err(e): print("ERR2 " + e.code + ":" + e.kind)
    match http.parse_multipart(ct, "--xyz\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1"):
        Ok(_): print("BAD2")
        Err(e): print("ERR3 " + e.message)
"#,
    );
    let (c1, o1, e1) = chay(&p, false);
    let (c2, o2, e2) = chay(&p, true);
    assert_eq!(c1, 0, "interp stderr: {e1}");
    assert_eq!(c2, 0, "vm stderr: {e2}");
    assert_eq!(o1, o2, "parity interp ≡ VM");
    let lines: Vec<&str> = o1.lines().collect();
    assert_eq!(lines[0], "2");
    assert_eq!(lines[1], "ten|||ViScript");
    assert_eq!(lines[2], "tep|a.txt|text/plain|noi dung");
    assert_eq!(lines[3], "ERR2 http.parse_multipart:network");
    assert!(lines[4].starts_with("ERR3 "), "{o1}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1461 (tiếp `ST-1449`/`ST-1451`)** — `filename*` RFC 5987 UTF-8 (ưu tiên hơn `filename`)
/// + obs-fold gấp dòng header, parity interp ≡ VM; `filename*` charset lạ ⇒ `Err(Error)` data.
#[test]
fn st1461_parse_multipart_filename_sao_va_obs_fold_parity() {
    let d = tam("st1461");
    let p = ghi(
        &d,
        "mp",
        r#"use std/http
use std/map

fn main():
    let ct = "multipart/form-data; boundary=xyz"
    let raw = "--xyz\r\nContent-Disposition: form-data;\r\n\tname=\"f\";\r\n filename=\"cu.txt\"; filename*=UTF-8''%E2%9C%93%20m%E1%BB%9Bi.txt\r\nContent-Type: text/plain;\r\n charset=utf-8\r\n\r\nnoi dung\r\n--xyz--"
    match http.parse_multipart(ct, raw):
        Ok(ps):
            let p = ps[0]
            print(map.get_or(p, "name", "") + "|" + map.get_or(p, "filename", "") + "|" + map.get_or(p, "content_type", "") + "|" + map.get_or(p, "body", ""))
        Err(e): print("ERR " + e.message)
    let bad = "--xyz\r\nContent-Disposition: form-data; name=\"f\"; filename*=ISO-8859-1''caf%E9.txt\r\n\r\nx\r\n--xyz--"
    match http.parse_multipart(ct, bad):
        Ok(_): print("BAD")
        Err(e): print("ERR2 " + e.kind + ":" + e.code + ":" + str(e.message.contains("filename*")))
"#,
    );
    let (c1, o1, e1) = chay(&p, false);
    let (c2, o2, e2) = chay(&p, true);
    assert_eq!(c1, 0, "interp stderr: {e1}");
    assert_eq!(c2, 0, "vm stderr: {e2}");
    assert_eq!(o1, o2, "parity interp ≡ VM");
    let lines: Vec<&str> = o1.lines().collect();
    assert_eq!(lines[0], "f|✓ mới.txt|text/plain; charset=utf-8|noi dung");
    assert_eq!(lines[1], "ERR2 network:http.parse_multipart:true");
    let _ = std::fs::remove_dir_all(&d);
}
