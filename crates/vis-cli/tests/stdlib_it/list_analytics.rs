// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 144 (VD-542)** — parity interp ≡ VM cho `list.frequency`/`group_by`/`partition`.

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

/// Ghi **một** tệp rồi chạy cả hai đường trên cùng đường dẫn ⇒ stderr (kèm đường dẫn) so được.
fn hai_duong(src: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-list-analytics");
    let p = d.0.join("list_analytics.vis");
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
fn list_analytics_parity() {
    let src = r#"use std.list

fn main():
    let xs = [1, 2, 3, 4, 5, 2, 3, 2]
    print(list.frequency(xs))
    print(list.frequency([]))
    let vung = ["Bắc", "Nam", "Bắc", "Trung", "Nam"]
    print(list.group_by(vung, s => s))
    print(list.group_by([], s => s))
    print(list.partition([1, 2, 3, 4, 5, 6], n => n % 2 == 0))
    print(list.partition([], n => n > 0))
    print(list.partition([1, 3, 5], n => n % 2 == 0))
    print(list.partition([2, 4], n => n % 2 == 0))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "{1: 1, 2: 3, 3: 2, 4: 1, 5: 1}\n{}\n\
         {\"Bắc\": [Bắc, Bắc], \"Nam\": [Nam, Nam], \"Trung\": [Trung]}\n{}\n\
         [[2, 4, 6], [1, 3, 5]]\n[[], []]\n[[], [1, 3, 5]]\n[[2, 4], []]\n",
        "stdout không khớp"
    );
}

#[test]
fn list_analytics_loi_kieu_khoa_va_loc() {
    let khoa = r#"use std.list
fn main():
    print(list.group_by([1, 2], n => n))
"#;
    let (c, o, e) = hai_duong(khoa);
    assert_eq!(c, 101, "khoá `int` phải trap runtime; stdout: {o}");
    assert!(e.contains("khoá nhóm phải là `str`"), "stderr: {e}");

    let loc = r#"use std.list
fn main():
    print(list.partition([1, 2], n => n + 1))
"#;
    let (c, o, e) = hai_duong(loc);
    assert_eq!(c, 101, "hàm lọc trả `int` phải trap runtime; stdout: {o}");
    assert!(e.contains("hàm lọc phải trả `bool`"), "stderr: {e}");
}
