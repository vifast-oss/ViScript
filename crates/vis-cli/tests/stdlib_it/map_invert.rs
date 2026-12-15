// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 153 (VD-551)** — parity interp ≡ VM cho `map.invert`.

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
    let d = super::TamDir::moi("vis-map-invert");
    let p = d.0.join("map_invert.vis");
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
fn map_invert_trung_gia_tri_last_wins() {
    let src = r#"use std/map
fn main():
    print(map.invert({"a": 1, "b": 2, "c": 1}))
    print(map.invert({"x": "một", "y": "hai"}))
    print(map.invert({}))
    print(map.invert({10: "a", 20: "b"}))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    // Giá trị trùng (1) ⇒ khoá cuối (`c`) thắng, giữ vị trí xuất hiện đầu; khoá `int` cũng đảo được.
    assert_eq!(
        o,
        "{1: c, 2: b}\n{\"một\": x, \"hai\": y}\n{}\n{\"a\": 10, \"b\": 20}\n"
    );
}

#[test]
fn map_invert_gia_tri_dac_biet_va_chi_muc() {
    // **Sóng 157 (VD-555)**: `VisMap` + chỉ mục băm phải giữ đúng `1` vs `1.0` (cùng float) và
    // NaN (không bao giờ `eq` chính nó) trên map ≥ 8 entry.
    let src = r#"use std/map
fn main():
    var m: map[str, float] = {}
    m["a"] = 1
    m["b"] = 1.0
    m["c"] = 2
    print(map.invert(m))
    let nan = 0.0 / 0.0
    var n: map[str, float] = {}
    for i in 0..9:
        n["k" + str(i)] = nan
    print(len(map.invert(n)))
    print(map.keys(map.invert(n)))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "{1: b, 2: c}\n9\n[NaN, NaN, NaN, NaN, NaN, NaN, NaN, NaN, NaN]\n"
    );
}
