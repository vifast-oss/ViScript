// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 154 (VD-552)** — parity interp ≡ VM cho `list.reduce` (fold trái).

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
    let d = super::TamDir::moi("vis-list-reduce");
    let p = d.0.join("list_reduce.vis");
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
fn reduce_fold_trai_va_rang() {
    let src = r#"use std/list
fn main():
    print(list.reduce([1, 2, 3, 4], 0, (acc, x) => acc + x))
    print(list.reduce(["a", "b", "c"], "", (acc, x) => acc + x))
    print(list.reduce([], 42, (acc, x) => acc + x))
    print(list.reduce([1, 2, 3], 1, (acc, x) => acc * x))
    print(list.reduce([1, 2, 3], "0", (acc, x) => acc + str(x)))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    // `f(acc, x)` trái → phải; rỗng ⇒ init (không gọi `f`); `init` và kết quả **cùng kiểu**.
    assert_eq!(o, "10\nabc\n42\n6\n0123\n");
}

#[test]
fn reduce_annot_sai_kieu_bi_tu_choi() {
    // **Sóng 157 (VD-555)**: `x: int` mâu thuẫn `list[str]` — trước đây lọt `check` rồi trả `str`.
    let src = r#"use std/list
fn main():
    let r: int = list.reduce(["a"], 0, (acc: int, x: int) -> int => x)
    print(r)
"#;
    let (c, _o, e) = hai_duong(src);
    assert_eq!(c, 2, "phải bị từ chối tĩnh; stderr: {e}");
    assert!(e.contains("VS0412"), "stderr: {e}");
    assert!(e.contains("lambda tham số 2"), "stderr: {e}");
}

#[test]
fn reduce_doi_kieu_khong_chu_thich_bi_trap() {
    // Lambda chưa chú thích: tyck không biết kiểu `x` ⇒ tầng chạy phải trap, không trả `str` lặng lẽ.
    let src = r#"use std/list
fn main():
    print(list.reduce(["a"], 0, (acc, x) => x))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 101, "phải trap runtime; stdout: {o}");
    assert!(
        e.contains("cùng kiểu với `init` (`int`), được `str`"),
        "stderr: {e}"
    );
}
