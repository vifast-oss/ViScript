// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-705 (VD-756)** — parity interp ≡ VM cho `map.entries` (method, `list[tuple[K, V]]`).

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
    let d = super::TamDir::moi("vis-map-entries");
    let p = d.0.join("entries.vis");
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
    std::fs::write(&p, format!("fn main():\n    {body}\n")).expect("ghi tệp");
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
fn entries_giu_thu_tu_chen_va_dung_cap() {
    let src = r#"fn main():
    let m = {"b": 2, "a": 1, "c": 3}
    print(m.entries())
    for (k, v) in m.entries():
        print(k, v)
    print(m.entries().len())
    print({}.entries())
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "[[b, 2], [a, 1], [c, 3]]\nb 2\na 1\nc 3\n3\n[]\n");
}

#[test]
fn entries_khong_doi_map_goc_va_ho_tro_int_key() {
    let src = r#"fn main():
    let m = {2: "hai", 1: "một"}
    let e = m.entries()
    print(m, e)
    print(m.len(), e.len())
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "{2: hai, 1: một} [[2, hai], [1, một]]\n2 2\n");
}

#[test]
fn entries_lambda_kieu_khoa_va_gia_tri_suy_ra() {
    // Nếu `k` không phải `str`, câu `k + 1` sẽ không báo VS0414; nếu `v` không phải `int`,
    // câu `v.upper()` sẽ không báo VS0403 — hai lần check riêng khoá đúng kiểu từng phần tử
    // (tyck dừng sau lỗi đầu nên không gộp một chương trình).
    let out = check(
        "vis-map-entries-kieu-k",
        "let m = {\"a\": 1}\n    for (k, v) in m.entries():\n        print(k + 1)",
    );
    assert!(
        out.contains("VS0414"),
        "thiếu VS0414 cho `str` + `int`: {out}"
    );
    assert!(out.contains("`str` và `int`"), "{out}");

    let out = check(
        "vis-map-entries-kieu-v",
        "let m = {\"a\": 1}\n    for (k, v) in m.entries():\n        print(v.upper())",
    );
    assert!(out.contains("`int` không có trường `upper`"), "{out}");
}

#[test]
fn from_entries_nghich_dao_entries_va_last_wins() {
    let src = r#"use std/map
fn main():
    let m = map.from_entries([("b", 2), ("a", 1), ("b", 9)])
    print(m, m.get("b"), m.len())
    print(map.from_entries(m.entries()))
    let rong: map[str, int] = map.from_entries([])
    print(rong, rong.len())
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "{\"b\": 9, \"a\": 1} Some(9) 2\n{\"b\": 9, \"a\": 1}\n{} 0\n"
    );
}

#[test]
fn from_entries_chan_list_khong_phai_cap_va_suy_k_v() {
    let d = super::TamDir::moi("vis-map-from-entries-chan");
    let p = d.0.join("main.vis");
    std::fs::write(
        &p,
        "use std/map\nfn main():\n    print(map.from_entries([[1, 2]]))\n",
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(out.contains("VS0412"), "thiếu VS0412: {out}");
    assert!(out.contains("cần `tuple[K, V]`, được `list[int]`"), "{out}");
}

#[test]
fn entries_chan_sai_do_i_va_sai_receiver() {
    let out = check(
        "vis-map-entries-arity",
        "let m = {\"a\": 1}\n    print(m.entries(1))",
    );
    assert!(out.contains("`entries` cần 0 đối số, được 1"), "{out}");

    let out = check("vis-map-entries-recv", "print([1].entries())");
    assert!(
        out.contains("`list[int]` không có trường `entries`"),
        "{out}"
    );
}
