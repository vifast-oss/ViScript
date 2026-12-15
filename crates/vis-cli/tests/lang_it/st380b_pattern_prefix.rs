// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-380b / VD-419 (Sóng 69)** — pattern enum có tiền tố `Shape.Circle(r)` trong
//! `match` / `if let` / `while let`, tương thích ngược 100% với `Circle(r)`.
//!
//! Mỗi ca chạy **cả hai đường** (interp và `--vm`) và so stdout byte-for-byte. Riêng ca
//! xét hết dùng `vis check` để chứng minh tiền tố không làm mating bỏ qua `VS0402`.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st380b-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn ghi(tag: &str, src: &str) -> PathBuf {
    let p = tam(tag).join(format!("{tag}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp tạm");
    p
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let p = ghi(tag, src);
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-strict-caps", "--no-cache"]);
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(&p).output().expect("chạy vis run");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(p.parent().expect("thư mục tạm"));
    r
}

fn chay_ca_hai(tag: &str, src: &str, mong: &str) {
    let a = chay(tag, src, false);
    let b = chay(tag, src, true);
    assert_eq!(a.0, 0, "interp exit={} stderr={}", a.0, a.2);
    assert_eq!(a.1, mong, "interp stdout khác kỳ vọng: {}", a.1);
    assert_eq!(a.1, b.1, "VM khác byte stdout: vm={:?}", b.1);
    assert_eq!(a.0, b.0, "VM khác exit code: vm={:?}", b.0);
}

fn check(tag: &str, src: &str) -> (i32, String) {
    let p = ghi(tag, src);
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    let _ = std::fs::remove_dir_all(p.parent().expect("thư mục tạm"));
    (o.status.code().unwrap_or(-1), out)
}

/// (1) `match` trộn nhánh có tiền tố và nhánh trần — chứng minh tương thích ngược.
#[test]
fn st380b_match_hon_hop() {
    let src = "enum Shape:\n    Circle(r: int)\n    Rect(w: int, h: int)\n    Empty\n\nfn area(s: Shape) -> int:\n    match s:\n        Shape.Circle(r): r\n        Rect(w, h): w * h\n        Shape.Empty: 0\n\nfn main():\n    print(area(Shape.Circle(3)))\n    print(area(Rect(2, 4)))\n    print(area(Shape.Empty))\n";
    chay_ca_hai("match_hon_hop", src, "3\n8\n0\n");
}

/// (2) `if let Shape.Circle(r) = s:` — cả hai nhánh if/else.
#[test]
fn st380b_if_let_co_tien_to() {
    let src = "enum Shape:\n    Circle(r: int)\n    Empty\n\nfn main():\n    let s: Shape = Shape.Circle(7)\n    if let Shape.Circle(r) = s:\n        print(\"co {r}\")\n    else:\n        print(\"khong\")\n    let e: Shape = Shape.Empty\n    if let Shape.Circle(r) = e:\n        print(\"co {r}\")\n    else:\n        print(\"khong\")\n";
    chay_ca_hai("if_let", src, "co 7\nkhong\n");
}

/// (3) `while let Shape.Circle(r) = xs[i]:` — dừng ở sentinel `Shape.Empty`.
#[test]
fn st380b_while_let_co_tien_to() {
    let src = "enum Shape:\n    Circle(r: int)\n    Empty\n\nfn main():\n    var xs: list[Shape] = [Shape.Circle(1), Shape.Circle(2), Shape.Empty]\n    var i = 0\n    while let Shape.Circle(r) = xs[i]:\n        print(r)\n        i = i + 1\n    print(\"xong\")\n";
    chay_ca_hai("while_let", src, "1\n2\nxong\n");
}

/// (4) Xét hết: đủ nhánh có tiền tố ⇒ xanh; thiếu nhánh ⇒ vẫn `VS0402`.
#[test]
fn st380b_xet_het() {
    let base = "enum Shape:\n    Circle(r: int)\n    Empty\n\nlet s: Shape = Shape.Empty\nmatch s:\n    Shape.Circle(r): print(r)\n";
    let (rc, out) = check("thieu_nhanh", base);
    assert_ne!(rc, 0, "match thiếu nhánh phải đỏ: {out}");
    assert!(out.contains("VS0402"), "phải báo VS0402: {out}");

    let day = format!("{base}    Shape.Empty: print(0)\n");
    let (rc, out) = check("du_nhanh", &day);
    assert_eq!(rc, 0, "match đủ nhánh (có tiền tố) phải xanh: {out}");
}

/// (5) Hồi quy: pattern trần giữ nguyên hành vi (kể cả biến thể không đối số).
#[test]
fn st380b_tro_lai_tran() {
    let src = "enum Shape:\n    Circle(r: int)\n    Empty\n\nfn main():\n    let s: Shape = Shape.Circle(5)\n    match s:\n        Circle(r): print(\"tran {r}\")\n        Empty: print(\"rong\")\n";
    chay_ca_hai("tro_lai_tran", src, "tran 5\n");
}
