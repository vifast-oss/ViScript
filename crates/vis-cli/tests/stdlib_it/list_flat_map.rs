// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-697 (VD-749)** — parity interp ≡ VM cho `list.flat_map` (method, hàm trả `list`).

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
    let d = super::TamDir::moi("vis-list-flat-map");
    let p = d.0.join("flat_map.vis");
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

fn check(tag: &str, body: &str) -> String {
    let d = super::TamDir::moi(tag);
    let p = d.0.join("main.vis");
    std::fs::write(&p, format!("use std/list\n\nfn main():\n    {body}\n")).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn flat_map_noi_va_giu_cow() {
    let src = r#"use std/list
fn main():
    print([1, 2].flat_map(x => [x, x * 10]))
    print([].flat_map(x => [x]))
    print(["ab", "c"].flat_map(s => s.chars()))
    let a = [1, 2]
    let b = a.flat_map(x => [x])
    print(a, b)
    print([{k: 1}, {k: 2}].flat_map(r => [r.k, r.k]))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "[1, 10, 2, 20]\n[]\n[a, b, c]\n[1, 2] [1, 2]\n[1, 1, 2, 2]\n"
    );
}

#[test]
fn flat_map_chan_lambda_sai_kieu() {
    for (body, msg) in [
        (
            "print([1].flat_map(x => x))",
            "cần hàm trả `list` (hoặc `stream` cho stream), được `int`",
        ),
        (
            "print([1].flat_map((a, b) => [a]))",
            "`flat_map` cần hàm **1 tham số**",
        ),
        ("print([1].flat_map(3))", "`flat_map` cần hàm, được `int`"),
    ] {
        let out = check("vis-flat-map-chan", body);
        assert!(out.contains(msg), "thiếu `{msg}` trong: {out}");
    }
}
