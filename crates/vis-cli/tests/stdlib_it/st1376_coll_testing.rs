// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1376 (0.13-4d/5d, ADR-039)** — parity interp ≡ VM cho `std/coll` và `std/testing`.
//!
//! Khoá:
//! - `coll.sorted_insert`/`sorted_remove`/`merge_sorted` trả `Result[list[T], Error]`; lỗi dữ
//!   liệu (không sắp tăng, NaN/không so được) là `Err(Error)`, **không trap**; danh sách gốc
//!   không đổi.
//! - `coll.rotate_left`/`rotate_right`: modulo độ dài, `n` âm xoay ngược, rỗng/1 phần tử an toàn.
//! - `testing.assert_eq/ne/true/false/ok/err` trả `Result[(), Error]`; đạt `Ok(())`, không đạt
//!   `Err(Error)` dữ liệu có thông điệp in giá trị an toàn.
//! - Chữ ký generic chặn sai kiểu tĩnh (`VS0412`).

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

fn hai_duong(tag: &str, src: &str) -> (i32, String, String) {
    let d = super::TamDir::moi(tag);
    let p = d.0.join("main.vis");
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
        "{tag}: interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

fn tu_choi(tag: &str, src: &str, ma: &str) {
    let d = super::TamDir::moi(tag);
    let p = d.0.join("main.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let co = String::from_utf8_lossy(&o.stdout).to_string();
    let ce = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(
        o.status.code().unwrap_or(-1),
        1,
        "{tag}: `check` phải đỏ (exit 1)\nstdout: {co}\nstderr: {ce}"
    );
    assert!(
        co.contains(ma) || ce.contains(ma),
        "{tag}: thiếu `{ma}`\nstdout: {co}\nstderr: {ce}"
    );
}

#[test]
fn coll_sorted_va_rotate_parity() {
    let src = r#"use std/coll

fn main():
    print(coll.sorted_insert([1, 3, 5], 4))
    print(coll.sorted_insert([], 9))
    print(coll.sorted_insert([2, 2, 2], 2))
    print(coll.sorted_insert(["b", "d"], "c"))
    print(coll.sorted_remove([1, 2, 2, 3], 2))
    print(coll.sorted_remove([1, 2, 3], 9))
    print(coll.sorted_remove([], 1))
    print(coll.sorted_remove([1, 1, 2], 1))
    print(coll.merge_sorted([1, 3, 3, 7], [0, 3, 4]))
    print(coll.merge_sorted([], [2, 4]))
    print(coll.merge_sorted([1, 2], []))
    print(coll.merge_sorted([], []))
    let xs = [1, 2, 3, 4, 5]
    print(coll.rotate_left(xs, 2))
    print(coll.rotate_left(xs, 0))
    print(coll.rotate_left(xs, 5))
    print(coll.rotate_left(xs, 7))
    print(coll.rotate_left(xs, -2))
    print(coll.rotate_left([], 3))
    print(coll.rotate_left([7], -99))
    print(coll.rotate_right(xs, 2))
    print(coll.rotate_right(xs, -2))
    print(coll.rotate_right(xs, 0))
    print(coll.rotate_right([7], -99))
    print(xs)
"#;
    let (c, o, e) = hai_duong("st1376-coll", src);
    assert_eq!(c, 0, "phải chạy sạch; stderr: {e}");
    assert!(e.is_empty(), "stderr phải rỗng: {e}");
    assert_eq!(
        o,
        "Ok([1, 3, 4, 5])\n\
         Ok([9])\n\
         Ok([2, 2, 2, 2])\n\
         Ok([b, c, d])\n\
         Ok([1, 2, 3])\n\
         Ok([1, 2, 3])\n\
         Ok([])\n\
         Ok([1, 2])\n\
         Ok([0, 1, 3, 3, 3, 4, 7])\n\
         Ok([2, 4])\n\
         Ok([1, 2])\n\
         Ok([])\n\
         [3, 4, 5, 1, 2]\n\
         [1, 2, 3, 4, 5]\n\
         [1, 2, 3, 4, 5]\n\
         [3, 4, 5, 1, 2]\n\
         [4, 5, 1, 2, 3]\n\
         []\n\
         [7]\n\
         [4, 5, 1, 2, 3]\n\
         [3, 4, 5, 1, 2]\n\
         [1, 2, 3, 4, 5]\n\
         [7]\n\
         [1, 2, 3, 4, 5]\n",
        "stdout không khớp"
    );
}

#[test]
fn coll_loi_du_lieu_la_err_khong_trap() {
    let src = r#"use std/coll

fn main():
    print(coll.sorted_insert([2, 1], 3))
    print(coll.sorted_remove([3, 1], 2))
    print(coll.merge_sorted([2, 1], [3]))
    print(coll.merge_sorted([1, 2], [3, 1]))
    let nan = 0.0 / 0.0
    print(coll.sorted_insert([1.0, nan], 2.0))
    print(coll.sorted_insert([1.0, 2.0], nan))
    print(coll.sorted_remove([nan], 1.0))
    print(coll.merge_sorted([nan], [1.0]))
    print(coll.merge_sorted([[1]], [[2]]))
"#;
    let (c, o, e) = hai_duong("st1376-coll-err", src);
    assert_eq!(
        c, 0,
        "lỗi dữ liệu phải là Result::Err (exit 0), không trap; stderr: {e}"
    );
    let lines: Vec<&str> = o.lines().collect();
    assert_eq!(lines.len(), 9, "phải in 9 dòng: {o:?}");
    assert!(lines[0].starts_with("Err("), "{:?}", lines[0]);
    assert!(lines[0].contains("không sắp tăng"), "{:?}", lines[0]);
    assert!(lines[1].starts_with("Err("), "{:?}", lines[1]);
    assert!(lines[1].contains("không sắp tăng"), "{:?}", lines[1]);
    assert!(lines[2].starts_with("Err("), "{:?}", lines[2]);
    assert!(lines[3].starts_with("Err("), "{:?}", lines[3]);
    for l in &lines[4..] {
        assert!(l.starts_with("Err("), "NaN/khác kiểu phải Err: {l:?}");
        assert!(l.contains("không so được"), "thiếu thông điệp: {l:?}");
    }
}

#[test]
fn testing_assert_parity_va_khong_panic() {
    let src = r#"use std/testing
use std/coll
use std/str

fn main():
    print(testing.assert_eq(1, 1))
    print(testing.assert_eq(1.5, 1.5))
    print(testing.assert_eq("a", "a"))
    print(testing.assert_eq([1, 2], [1, 2]))
    print(testing.assert_eq(1, 2))
    print(testing.assert_eq("a", "b"))
    print(testing.assert_ne(1, 2))
    print(testing.assert_ne(1, 1))
    print(testing.assert_true(true))
    print(testing.assert_true(false))
    print(testing.assert_false(false))
    print(testing.assert_false(true))
    print(testing.assert_ok(Ok(5)))
    print(testing.assert_ok(coll.sorted_insert([3, 1], 2)))
    print(testing.assert_err(coll.sorted_insert([3, 1], 2)))
    print(testing.assert_err(coll.sorted_insert([1, 3], 2)))
    let nan = 0.0 / 0.0
    print(testing.assert_ne(nan, nan))
    print(testing.assert_eq(nan, nan))
    let lon = str.repeat("x", 1000)
    print(testing.assert_eq(lon, "y"))
"#;
    let (c, o, e) = hai_duong("st1376-testing", src);
    assert_eq!(
        c, 0,
        "assert không đạt phải là Result::Err (exit 0), không trap; stderr: {e}"
    );
    let lines: Vec<&str> = o.lines().collect();
    assert_eq!(lines.len(), 19, "phải in 19 dòng: {o:?}");
    for i in [0, 1, 2, 3, 6, 8, 10, 12, 14, 16] {
        assert_eq!(lines[i], "Ok(())", "dòng {i} phải Ok(()): {o:?}");
    }
    assert_eq!(
        lines[4], "Err(assert_eq thất bại: trái = 1, phải = 2)",
        "{:?}",
        lines[4]
    );
    assert_eq!(
        lines[5], "Err(assert_eq thất bại: trái = \"a\", phải = \"b\")",
        "{:?}",
        lines[5]
    );
    assert_eq!(
        lines[7], "Err(assert_ne thất bại: trái == phải = 1)",
        "{:?}",
        lines[7]
    );
    assert_eq!(
        lines[9], "Err(assert_true thất bại: nhận false)",
        "{:?}",
        lines[9]
    );
    assert_eq!(
        lines[11], "Err(assert_false thất bại: nhận true)",
        "{:?}",
        lines[11]
    );
    assert!(
        lines[13].starts_with("Err(assert_ok thất bại: nhận Err("),
        "{:?}",
        lines[13]
    );
    assert_eq!(
        lines[15], "Err(assert_err thất bại: nhận Ok([1, 2, 3]))",
        "{:?}",
        lines[15]
    );
    assert_eq!(
        lines[17], "Err(assert_eq thất bại: trái = NaN, phải = NaN)",
        "{:?}",
        lines[17]
    );
    assert!(
        lines[18].starts_with("Err(assert_eq thất bại: trái = \"xxxx"),
        "{:?}",
        lines[18]
    );
    assert!(
        lines[18].len() <= 300,
        "giá trị dài phải bị cắt gọn, dòng dài {}",
        lines[18].len()
    );
}

#[test]
fn coll_testing_sai_kieu_tinh_la_vs0412() {
    tu_choi(
        "st1376-coll-type",
        "use std/coll\nfn main():\n    print(coll.sorted_insert([1], \"x\"))\n",
        "VS0412",
    );
    tu_choi(
        "st1376-testing-type",
        "use std/testing\nfn main():\n    print(testing.assert_eq(1, \"x\"))\n",
        "VS0412",
    );
}
