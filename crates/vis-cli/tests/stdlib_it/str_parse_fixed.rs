// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 145 (VD-543)** — parity interp ≡ VM cho `str.parse_bool` + `str.to_fixed`.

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
    let d = super::TamDir::moi("vis-str-parse");
    let p = d.0.join("str_parse.vis");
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
fn parse_bool_chi_true_false() {
    let src = r#"use std/str
fn main():
    print(str.parse_bool("true"))
    print(str.parse_bool("false"))
    print(str.parse_bool("True"))
    print(str.parse_bool("FALSE"))
    print(str.parse_bool("1"))
    print(str.parse_bool(""))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "Some(true)\nSome(false)\nNone\nNone\nNone\nNone\n");
}

#[test]
fn to_fixed_dinh_dang_va_loi_du_lieu() {
    let src = r#"use std/str
fn main():
    print(str.to_fixed(12.3456, 2))
    print(str.to_fixed(2.0, 0))
    print(str.to_fixed(-0.0, 2))
    print(str.to_fixed(0.0 / 0.0, 2))
    print(str.to_fixed(1.0 / 0.0, 2))
    print(str.to_fixed(1.0, -1))
    print(str.to_fixed(1.0, 18))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(
        c, 0,
        "Err dữ liệu không được làm đỏ chương trình; stderr: {e}"
    );
    assert_eq!(
        o,
        "Ok(12.35)\nOk(2)\nOk(-0.00)\nOk(NaN)\nOk(inf)\n\
         Err(`str.to_fixed`: số chữ số thập phân phải trong 0..=17, được -1)\n\
         Err(`str.to_fixed`: số chữ số thập phân phải trong 0..=17, được 18)\n",
        "stdout không khớp"
    );
}
