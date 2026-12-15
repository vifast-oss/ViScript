// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 151 (VD-549)** — parity interp ≡ VM cho `str.chars` + `str.from_chars`.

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
    let d = super::TamDir::moi("vis-str-chars");
    let p = d.0.join("str_chars.vis");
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
fn chars_va_from_chars_tron_vong() {
    let src = r#"use std/str
fn main():
    print(str.chars("đ😀x"))
    print(str.chars(""))
    print(str.chars("abc"))
    print(str.from_chars(["đ", "😀", "x"]))
    print(str.from_chars([]))
    print(str.from_chars(["a", "bc"]))
    print(str.from_chars([""]))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(
        c, 0,
        "Err dữ liệu không được làm đỏ chương trình; stderr: {e}"
    );
    assert_eq!(
        o,
        "[đ, 😀, x]\n[]\n[a, b, c]\nOk(đ😀x)\nOk()\n\
         Err(`str.from_chars`: phần tử 1 phải đúng 1 scalar, được \"bc\")\n\
         Err(`str.from_chars`: phần tử 0 phải đúng 1 scalar, được \"\")\n",
        "stdout không khớp"
    );
}
