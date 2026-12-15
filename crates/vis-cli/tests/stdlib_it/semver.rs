// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 146 (VD-544)** — parity interp ≡ VM cho `std.semver` (SemVer 2.0.0).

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
    let d = super::TamDir::moi("vis-semver");
    let p = d.0.join("semver.vis");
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
fn semver_chay_hai_duong_cung_byte() {
    let src = r#"use std/semver
fn main():
    print(semver.is_valid("1.2.3"))
    print(semver.is_valid("01.2.3"))
    print(semver.is_valid("1.0.0-alpha.1+build.5"))
    print(semver.compare("1.0.0-alpha", "1.0.0"))
    print(semver.compare("1.0.0", "1.0.0+build"))
    print(semver.compare("2.0.0", "1.9.9"))
    print(semver.compare("1.2", "1.2.3"))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(
        c, 0,
        "Err dữ liệu không được làm đỏ chương trình; stderr: {e}"
    );
    assert_eq!(
        o,
        "true\nfalse\ntrue\nOk(-1)\nOk(0)\nOk(1)\n\
         Err(`semver.compare`: \"1.2\": cần đúng `major.minor.patch`, được 2 phần: \"1.2\")\n",
        "stdout không khớp"
    );
}

#[test]
fn semver_thu_tu_prerelease() {
    let src = r#"use std/semver
fn main():
    print(semver.compare("1.0.0-alpha", "1.0.0-alpha.1"))
    print(semver.compare("1.0.0-alpha.1", "1.0.0-alpha.beta"))
    print(semver.compare("1.0.0-beta.2", "1.0.0-beta.11"))
    print(semver.compare("1.0.0-rc.1", "1.0.0"))
    print(semver.compare("1.0.0-999", "1.0.0-1000"))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "Ok(-1)\nOk(-1)\nOk(-1)\nOk(-1)\nOk(-1)\n");
}
