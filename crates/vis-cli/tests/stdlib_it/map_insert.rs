// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 158 (VD-556)** — parity interp ≡ VM cho `map.insert` (upsert).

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
    let d = super::TamDir::moi("vis-map-insert");
    let p = d.0.join("map_insert.vis");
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
fn map_insert_upsert_giu_vi_tri_va_cow() {
    let src = r#"use std/map
fn main():
    let m = {"a": 1, "b": 2}
    let n = map.insert(m, "a", 9)
    print(n)
    print(m)
    print(map.insert({"a": 1}, "b", 2))
    print(map.insert({1: "x"}, 2, "y"))
    let a = {"x": 1}
    let b = a
    let c = map.insert(b, "y", 2)
    print(a)
    print(b)
    print(c)
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    // Khoá cũ giữ vị trí (`a` vẫn đầu); khoá mới nối cuối; map gốc/bản chia sẻ không đổi.
    assert_eq!(
        o,
        "{\"a\": 9, \"b\": 2}\n{\"a\": 1, \"b\": 2}\n{\"a\": 1, \"b\": 2}\n{1: x, 2: y}\n{\"x\": 1}\n{\"x\": 1}\n{\"x\": 1, \"y\": 2}\n"
    );
}

#[test]
fn map_insert_khoa_dac_biet_va_remove_roi_insert() {
    // **Sóng 160 (VD-558)**: remove→insert đưa khoá về cuối (Q3); NaN không `eq` chính nó
    // ⇒ mỗi lần chèn một entry; khoá list lồng so cấu trúc ⇒ cập nhật tại chỗ.
    let src = r#"use std/map
fn main():
    let m = {"a": 1, "b": 2}
    let r = map.remove(m, "a")
    print(map.insert(r, "a", 9))

    var f: map[float, int] = {}
    let nan = 0.0 / 0.0
    let f1 = map.insert(f, nan, 1)
    let f2 = map.insert(f1, nan, 2)
    print(len(f2))
    print(f2)

    var l: map[list[int], str] = {}
    let l1 = map.insert(l, [1, 2], "a")
    let l2 = map.insert(l1, [1, 2], "b")
    print(l2)

    var mk: map[map[str, int], int] = {}
    let mk1 = map.insert(mk, {"x": 1}, 10)
    let mk2 = map.insert(mk1, {"x": 1}, 20)
    print(len(mk2))
    print(mk2)

    var a: map[str, int] = {}
    let b = a
    let c = map.insert(b, "k", 1)
    print(len(a))
    print(len(b))
    print(c)
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "{\"b\": 2, \"a\": 9}\n2\n{NaN: 1, NaN: 2}\n{[1, 2]: b}\n1\n{{\"x\": 1}: 20}\n0\n0\n{\"k\": 1}\n"
    );
}

/// **#217 (VD-597 Q8)**: khoá bản ghi chứa NaN — mỗi lần chèn một entry, không tra
/// lại được (khớp `NaN` sẵn có của khoá float trực tiếp trong cùng file).
#[test]
fn map_khoa_ban_ghi_chua_nan() {
    let src = r#"use std/map
type D:
    x: float
fn main():
    let nan = 0.0 / 0.0
    var m: map[D, int] = {}
    m = map.insert(m, D(x: nan), 1)
    m = map.insert(m, D(x: nan), 2)
    print(len(m))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "2\n");
}

/// **#217**: khoá `fn` trong map literal bị chối `VS0412`.
#[test]
fn map_khoa_fn_bi_tu_choi() {
    let src = r#"fn main():
    let g = fn(x: int) -> int: x
    print({(g): 1})
"#;
    let (c, _o, e) = hai_duong(src);
    assert_eq!(c, 2, "phải bị từ chối tĩnh; stderr: {e}");
    assert!(e.contains("VS0412"), "stderr: {e}");
}

#[test]
fn map_insert_sai_arity_va_sai_kieu_bi_tu_choi() {
    let arity = r#"use std/map
fn main():
    print(map.insert({"a": 1}, "b"))
"#;
    let (c, _o, e) = hai_duong(arity);
    assert_eq!(c, 2, "phải bị từ chối tĩnh; stderr: {e}");
    assert!(e.contains("VS0401"), "stderr: {e}");

    let sai_kieu = r#"use std/map
fn main():
    print(map.insert(1, "a", 2))
"#;
    let (c, _o, e) = hai_duong(sai_kieu);
    assert_eq!(c, 2, "phải bị từ chối tĩnh; stderr: {e}");
    assert!(e.contains("VS0412"), "stderr: {e}");
}

/// **Sóng 163 (VD-561)** — fast path sửa tại chỗ khi gán lại đúng ô: alias `let` giữ bản cũ
/// (CoW), `k`/`v` đọc receiver trước khi tách ô, `remove`/`merge` cả hai dạng, interp ≡ VM.
#[test]
fn map_insert_fast_path_alias_remove_merge() {
    let src = r#"use std/map

fn main():
    var m = {"a": 1}
    let a = m
    m = m.insert("b", m["a"] + 1)
    print(a)
    print(m)

    var n = {"a": 1, "b": 2, "c": 3}
    let al = n
    n = n.remove("b")
    print(al)
    print(n)

    var r = {"a": 1}
    let al2 = r
    r = map.merge(r, {"b": 2})
    print(al2)
    print(r)

    var r2 = {"a": 1}
    let al3 = r2
    r2 = r2.merge({"b": 2})
    print(al3)
    print(r2)

    var q: map[int, int] = {1: 1}
    let k = q
    q = map.insert(q, 2, 9)
    print(k)
    print(q)
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "{\"a\": 1}\n{\"a\": 1, \"b\": 2}\n{\"a\": 1, \"b\": 2, \"c\": 3}\n{\"a\": 1, \"c\": 3}\n{\"a\": 1}\n{\"a\": 1, \"b\": 2}\n{\"a\": 1}\n{\"a\": 1, \"b\": 2}\n{1: 1}\n{1: 1, 2: 9}\n"
    );
}
