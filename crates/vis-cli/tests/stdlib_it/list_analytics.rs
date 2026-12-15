// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 144 (VD-542)** — parity interp ≡ VM cho `list.frequency`/`group_by`/`partition`.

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
    let src = r#"use std/list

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
    let khoa = r#"use std/list
fn main():
    print(list.group_by([1, 2], n => n))
"#;
    // **ST-682 (VD-732)**: khoá `int` bị chối tại `check` (VS0412), không còn trap runtime.
    let (c, o, e) = hai_duong(khoa);
    assert_eq!(c, 2, "khoá `int` phải là lỗi tĩnh; stdout: {o}");
    assert!(
        e.contains("VS0412") && e.contains("khoá phải `str`"),
        "stderr: {e}"
    );

    let loc = r#"use std/list
fn main():
    print(list.partition([1, 2], n => n + 1))
"#;
    // **ST-690 (VD-742)**: hàm điều kiện trả `int` bị chối tại `check` (VS0412).
    let (c, o, e) = hai_duong(loc);
    assert_eq!(
        c, 2,
        "hàm điều kiện trả `int` phải là lỗi tĩnh; stdout: {o}"
    );
    assert!(
        e.contains("VS0412") && e.contains("hàm điều kiện phải trả `bool`"),
        "stderr: {e}"
    );
}

/// **Sóng 162 (VD-560)** — `unique`/`frequency` dùng `VisMap` (băm) thay quét tuyến tính:
/// giữ nguyên thứ tự xuất hiện đầu, `NaN` không khớp chính nó, khoá phức tạp so cấu trúc,
/// `1`/`1.0` cùng miền số; `group_by` dùng `HashMap<String, _>` nhưng vẫn giữ thứ tự.
#[test]
fn list_analytics_bam_giu_nguyen_ngu_nghia_va_thu_tu() {
    let src = r#"use std/list

fn main():
    var xs: list[int] = []
    var i = 0
    while i < 5000:
        xs.push(i % 1000)
        i += 1
    let u = list.unique(xs)
    print(u.len())
    print(u[0])
    print(u[999])
    print(list.frequency(xs).keys().len())
    print(list.frequency(xs)[0])
    let nan = 0.0 / 0.0
    print(list.unique([nan, nan, 1.0, nan]).len())
    print(list.unique([[1], [1], [2]]))
    print(list.frequency([3, 1, 3, 2]))
    let chu = ["b", "a", "b", "c", "a", "b"]
    print(list.group_by(chu, s => s))
    print(list.unique([1.0, 1.0, 2.0, 2.0]))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "1000\n0\n999\n1000\n5\n4\n[[1], [2]]\n{3: 2, 1: 1, 2: 1}\n{\"b\": [b, b, b], \"a\": [a, a], \"c\": [c]}\n[1, 2]\n"
    );
}

/// **ST-774 (VD-808)** — `list.dedup` bỏ trùng **liền kề**, giữ thứ tự; so cấu trúc
/// (list lồng), NaN không bằng chính nó nên không gộp; list rỗng ⇒ `[]`.
#[test]
fn list_dedup_bo_trung_lien_ke() {
    let src = r#"use std/list

fn main():
    print(list.dedup([1, 1, 2, 2, 1, 3, 3]))
    print(list.dedup(["a", "a", "b", "a"]))
    print(list.dedup([]))
    print(list.dedup([[1], [1], [2], [2]]))
    print(list.dedup([1.0, 1.0, 2.0]))
    let nan = 0.0 / 0.0
    print(list.dedup([nan, nan, 1.0]).len())
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "[1, 2, 1, 3]\n[a, b, a]\n[]\n[[1], [2]]\n[1, 2]\n3\n");
}
