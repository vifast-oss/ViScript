// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-821** — toán tử `in` / `not in`: 5 kiểu vế phải (`list`, `set`, `map`, `str`, `range`),
//! `not in`, và ca âm (`VS0412`/`VS0414`/`VS0416`/chuỗi so sánh `VS0201`).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st821-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, mode: &[&str]) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp");
    let bin = env!("CARGO_BIN_EXE_vis");
    let out = Command::new(bin)
        .args(mode)
        .arg(&f)
        .current_dir(&d)
        .output()
        .expect("chạy vis");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// 5 kiểu vế phải + `not in` + `not (…)`: hai engine phải cùng byte stdout.
#[test]
fn in_nam_kieu_hai_engine() {
    let src = r#"fn main():
    let xs = [1, 2, 3]
    print(2 in xs)
    print(9 not in xs)
    let st = set{1, 2, 3}
    print(2 in st)
    print(9 not in st)
    let m = {"a": 1, "b": 2}
    print("a" in m)
    print("z" not in m)
    print("bc" in "abcd")
    print("zz" not in "abcd")
    let r = 0..3
    print(1 in r)
    print(3 not in r)
    print(3 in 0..=3)
    print(not 1 in xs)
    print(1 + 1 in xs)
"#;
    let (ca, oa, ea) = chay("duong", src, &["run", "--interp", "--no-cache"]);
    assert_eq!(ca, 0, "interp: {oa} {ea}");
    let (cb, ob, eb) = chay("duong-vm", src, &["run", "--no-cache"]);
    assert_eq!(cb, 0, "VM: {ob} {eb}");
    assert_eq!(
        oa, "true\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\nfalse\ntrue\n",
        "interp sai: {oa} {ea}"
    );
    assert_eq!(ob, oa, "VM phải cùng byte stdout");
}

/// `not in` nhiều dòng + `for … in` cũ không bị đụng; `fmt --check` idempotent.
#[test]
fn in_khong_dung_for_va_fmt() {
    let src = "fn main():\n    for v in [1, 2]:\n        print(v)\n    print(\n        2\n        not in [1]\n    )\n";
    let (c, o, e) = chay("for", src, &["run", "--no-cache"]);
    assert_eq!(c, 0, "{o} {e}");
    assert_eq!(o, "1\n2\ntrue\n");
    let (cf, of, ef) = chay("fmt", src, &["fmt", "--check"]);
    assert_eq!(cf, 0, "fmt --check phải xanh: {of} {ef}");
}

#[test]
fn in_ca_am() {
    for (tag, body, ma) in [
        ("str", "print(1 in \"abc\")", "VS0412"),
        ("int", "print(1 in 5)", "VS0414"),
        ("float-list", "print(1.5 in [1, 2])", "VS0412"),
        ("float-range", "print(1 in 0.0..3.0)", "VS0416"),
        ("chain", "print(1 in [1] in [[1]])", "VS0201"),
    ] {
        let src = format!("fn main():\n    {body}\n");
        let (c, o, e) = chay(tag, &src, &["check"]);
        let all = format!("{o}{e}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(ma), "[{tag}] cần {ma}: {all}");
    }
}
