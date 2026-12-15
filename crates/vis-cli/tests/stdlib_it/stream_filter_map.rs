// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-701 (VD-753)** — parity interp ≡ VM cho `stream.filter_map` (lười, hàm trả `Option`).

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
    let d = super::TamDir::moi("vis-stream-filter-map");
    let p = d.0.join("stream_filter_map.vis");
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
fn stream_filter_map_luoi_va_parity() {
    let src = r#"use std/list
fn main():
    let s = [0, 1, 2, 3, 4, 5, 6].stream().filter_map(x => if x % 3 == 0: Some(x * 10) else: None)
    print(s.collect())
    print([1, 2, 3, 4, 5].stream().filter_map(x => if x > 2: Some("v{x}") else: None).take(2).collect())
    print([1, 2].stream().filter_map(x => Some(x)).collect())
    print([1, 2].stream().filter_map(x => None).collect())
    # Lười: phần tử thứ 3 panic nhưng `take(2)` không chạm tới.
    print([1, 2, 3].stream().filter_map(x => if x == 3: panic("không được chạy") else: Some(x)).take(2).collect())
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "[0, 30, 60]\n[v3, v4]\n[1, 2]\n[]\n[1, 2]\n");
}

#[test]
fn stream_filter_map_chan_lambda_sai_kieu() {
    for (body, msg) in [
        (
            "print([1].stream().filter_map(x => x).collect())",
            "cần hàm trả `Option`, được `int`",
        ),
        (
            "print([1].stream().filter_map((a, b) => Some(a)).collect())",
            "`filter_map` cần hàm **1 tham số**",
        ),
    ] {
        let out = check("vis-stream-filter-map-chan", body);
        assert!(out.contains(msg), "thiếu `{msg}` trong: {out}");
    }
}
