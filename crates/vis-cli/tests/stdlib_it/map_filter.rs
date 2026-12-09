// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 156 (VD-554)** — parity interp ≡ VM cho `map.filter` (lambda 2 tham số).

use std::path::Path;
use std::process::Command;

fn chay(p: &Path, engine: &str) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .arg(engine)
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
    let d = super::TamDir::moi("vis-map-filter");
    let p = d.0.join("map_filter.vis");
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
fn map_filter_giu_thu_tu_va_khoa_int() {
    let src = r#"use std.map
fn main():
    print(map.filter({"a": 1, "b": 2, "c": 3}, (k, v) => v > 1))
    print(map.filter({}, (k, v) => true))
    print(map.filter({1: "x", 2: "y"}, (k, v) => k == 2))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "{\"b\": 2, \"c\": 3}\n{}\n{2: y}\n");
}

#[test]
fn map_filter_tra_khong_bool_la_trap() {
    let src = r#"use std.map
fn main():
    print(map.filter({"a": 1}, (k, v) => v))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 101, "phải trap runtime; stdout: {o}");
    assert!(e.contains("hàm lọc phải trả `bool`"), "stderr: {e}");
}
