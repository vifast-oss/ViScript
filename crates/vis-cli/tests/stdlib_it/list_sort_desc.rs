// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 149 (VD-547)** — parity interp ≡ VM cho `list.sort_desc`/`sort_by_desc`.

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
    let d = super::TamDir::moi("vis-list-sort-desc");
    let p = d.0.join("sort_desc.vis");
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
fn sort_desc_va_sort_by_desc_on_dinh() {
    let src = r#"use std/list
fn main():
    print(list.sort_desc([3, 1, 2]))
    print(list.sort_desc(["b", "A", "a"]))
    print(list.sort_desc([1]))
    print(list.sort_desc([]))
    print(list.sort_by_desc([{k: 1, i: 0}, {k: 2, i: 1}, {k: 2, i: 2}, {k: 1, i: 3}], r => r.k).map(r => r.i))
    print(list.sort_by_desc([{k: 1, i: 0}, {k: 2, i: 1}, {k: 1, i: 2}], r => r.k).map(r => r.i))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    // Giảm dần ổn định: khoá bằng nhau giữ **thứ tự gốc** (i 1 trước i 2; i 0 trước i 2).
    assert_eq!(
        o,
        "[3, 2, 1]\n[b, a, A]\n[1]\n[]\n[1, 2, 0, 3]\n[1, 0, 2]\n"
    );
}

#[test]
fn sort_desc_gap_phan_tu_khong_so_duoc_la_trap() {
    let src = r#"use std/list
fn main():
    print(list.sort_desc([0.0 / 0.0]))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 101, "NaN phải trap runtime; stdout: {o}");
    assert!(e.contains("list.sort_desc"), "stderr: {e}");
    assert!(e.contains("không so được"), "stderr: {e}");
}
