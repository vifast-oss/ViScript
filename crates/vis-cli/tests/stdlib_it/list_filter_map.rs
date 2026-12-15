// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-700 (VD-752)** — parity interp ≡ VM cho `list.filter_map` (hàm trả `Option`).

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
    let d = super::TamDir::moi("vis-list-filter-map");
    let p = d.0.join("filter_map.vis");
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
fn filter_map_bo_none_va_giu_cow() {
    let src = r#"use std/list
use std/str
fn main():
    print([1, 2, 3].filter_map(x => Some(x * 10)))
    print([1, 2, 3].filter_map(x => if x % 2 == 1: Some(x) else: None))
    print(["1", "x", "3"].filter_map(s => str.parse_int(s)))
    print([].filter_map(x => Some(x)))
    let a = [1, 2]
    let b = a.filter_map(x => Some(x))
    print(a, b)
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "[10, 20, 30]\n[1, 3]\n[1, 3]\n[]\n[1, 2] [1, 2]\n");
}

#[test]
fn filter_map_chan_lambda_sai_kieu() {
    for (body, msg) in [
        (
            "print([1].filter_map(x => x))",
            "cần hàm trả `Option`, được `int`",
        ),
        (
            "print([1].filter_map((a, b) => Some(a)))",
            "`filter_map` cần hàm **1 tham số**",
        ),
        (
            "print([1].filter_map(3))",
            "`filter_map` cần hàm, được `int`",
        ),
    ] {
        let out = check("vis-filter-map-chan", body);
        assert!(out.contains(msg), "thiếu `{msg}` trong: {out}");
    }
}
