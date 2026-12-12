// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-549 (nợ #252)** — ctor record/enum generic **không có expect** suy instantiation
//! bottom-up từ kiểu field (`Box(w: N(...))` ⇒ `Box[N]`), thay vì rơi về base có trường
//! `T` erase `{error}`. Ca âm #252 phải bị chối tĩnh; ca dương generic/thường giữ nguyên.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st549-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache"]);
    if vm {
        c.arg("--vm");
    } else {
        c.arg("--interp");
    }
    let o = c.arg(&f).output().expect("chạy vis run");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

fn check(tag: &str, src: &str) -> (i32, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&f)
        .output()
        .expect("chạy vis check");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

fn chay_duoc(tag: &str, src: &str, mong: &str) {
    let (ci, oi, ei) = chay(tag, src, false);
    let (cv, ov, ev) = chay(tag, src, true);
    assert_eq!(ci, 0, "{tag} [interp]: exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "{tag} [vm]: exit {cv}, stderr: {ev}");
    assert_eq!(oi, mong, "{tag} [interp]: stdout khác kỳ vọng");
    assert_eq!(oi, ov, "{tag}: VM khác byte stdout");
}

/// #252: `var h = Box(w: N(...))` phải suy `Box[N]`; gán `M` vào `h.w` bị chối tĩnh
/// (trước đây check xanh, chạy trap `VS0501`).
#[test]
fn ctor_record_generic_suy_tu_truong_khong_expect() {
    let (code, out) = check(
        "neg-252",
        r#"type Box[T]:
    w: T
type N:
    a: int
type M:
    b: str
fn main():
    var h = Box(w: N(a: 1))
    h.w = M(b: "hi")
    print(h.w.a)
"#,
    );
    assert_ne!(code, 0, "phải chối tĩnh, output: {out}");
    assert!(out.contains("VS0412"), "cần VS0412, got: {out}");
}

/// Suy lồng `Box(w: Hop(v: 5))` ⇒ `Box[Hop[int]]`, đọc/chạy đúng hai engine.
#[test]
fn ctor_record_generic_suy_long_khong_expect() {
    chay_duoc(
        "long",
        r#"type Hop[T]:
    v: T
type Box[T]:
    w: T
fn main():
    let h = Box(w: Hop(v: 5))
    print(h.w.v + 1)
"#,
        "6\n",
    );
}

/// Hai tham số: `Pair(a: 1, b: "s")` suy `Pair[int, str]`; dùng đúng kiểu.
#[test]
fn ctor_hai_tham_so_suy_doc_lap() {
    chay_duoc(
        "pair",
        r#"type Pair[A, B]:
    a: A
    b: B
fn main():
    let p = Pair(a: 1, b: "s")
    print(p.a + 2)
    print(p.b.upper())
"#,
        "3\nS\n",
    );
}

/// Xung đột (`P[T]{a:T,b:T}` với `a:int`, `b:str`) không crash, bị chối tĩnh.
#[test]
fn ctor_record_generic_xung_dot_bi_choi() {
    let (code, out) = check(
        "conflict",
        r#"type P[T]:
    a: T
    b: T
fn main():
    let p = P(a: 1, b: "s")
    print(p.a)
"#,
    );
    assert_ne!(code, 0, "xung đột phải chối, output: {out}");
    assert!(out.contains("VS0412"), "cần VS0412, got: {out}");
}

/// Hồi quy: ctor generic cùng kiểu và enum generic vẫn xanh như trước.
#[test]
fn ctor_hop_v1_va_enum_van_xanh() {
    chay_duoc(
        "giu-cu",
        r#"type Hop[T]:
    v: T
enum Or[T]:
    A(x: T)
    B
fn main():
    let h = Hop(v: 1)
    print(h.v + 1)
    let o = Or.A(7)
    match o:
        A(n): print(n + 3)
        B: print("b")
"#,
        "2\n10\n",
    );
}
