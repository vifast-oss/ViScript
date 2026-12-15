// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-822** — cắt lát `xs[a..b]` / `[..b]` / `[a..]` / `[a..=b]` cho `list`/`str`/`bytes`;
//! `xs[i]` giữ nguyên, map không cắt lát, gán lát bị chối tĩnh.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st822-{tag}-{}-{n}", std::process::id()));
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

const CHUONG_TRINH: &str = r#"fn main():
    let xs = [0, 1, 2, 3, 4]
    print(xs[1..3])
    print(xs[..2])
    print(xs[3..])
    print(xs[..])
    print(xs[1..=3])
    print(xs[-2..])
    print(xs[..-1])
    print(xs[3..1])
    print(xs[1..=1])
    print(xs[1..=100])
    let s = "aốb😀c"
    print(s[1..3])
    print(s[..2])
    print(s[2..])
    print(s[1..=1])
    let b = b"\x00\x01\x02\x03"
    print(b[1..3])
    print(b[..=1])
    print(xs[0])
    let m = {"a": 1}
    print(m["a"])
"#;

/// 4 dạng × 3 kiểu + biên âm/quá dài/start>end; hai engine cùng byte stdout.
#[test]
fn cat_lat_hai_engine() {
    let (ca, oa, ea) = chay("duong", CHUONG_TRINH, &["run", "--interp", "--no-cache"]);
    assert_eq!(ca, 0, "interp: {oa} {ea}");
    let (cb, ob, eb) = chay("duong-vm", CHUONG_TRINH, &["run", "--no-cache"]);
    assert_eq!(cb, 0, "VM: {ob} {eb}");
    assert_eq!(ob, oa, "VM phải cùng byte stdout");
    assert_eq!(
        oa,
        "[1, 2]\n[0, 1]\n[3, 4]\n[0, 1, 2, 3, 4]\n[1, 2, 3]\n[3, 4]\n[0, 1, 2, 3]\n[]\n[1]\n[1, 2, 3, 4]\nốb\naố\nb😀c\nố\nb\"\\x01\\x02\"\nb\"\\x00\\x01\"\n0\n1\n",
        "interp sai: {oa} {ea}"
    );
    let (cf, of, ef) = chay("fmt", CHUONG_TRINH, &["fmt", "--check"]);
    assert_eq!(cf, 0, "fmt --check phải xanh: {of} {ef}");
}

#[test]
fn cat_lat_ca_am() {
    for (tag, body, ma) in [
        ("map", "let m = {\"a\": 1}\n    print(m[0..1])", "VS0412"),
        (
            "map-incl",
            "let m = {\"a\": 1}\n    print(m[0..=1])",
            "VS0412",
        ),
        ("gan", "var xs = [1, 2]\n    xs[0..1] = [9]", "VS0412"),
        ("str-index", "let s = \"abc\"\n    print(s[0])", "VS0412"),
        (
            "khong-int",
            "let xs = [1, 2]\n    print(xs[\"a\"..1])",
            "VS0412",
        ),
    ] {
        let src = format!("fn main():\n    {body}\n");
        let (c, o, e) = chay(tag, &src, &["check"]);
        let all = format!("{o}{e}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(ma), "[{tag}] cần {ma}: {all}");
    }
}

/// **ST-822b** — cận trên âm **quá sâu** của `..=` phải rỗng; `b = -len` vẫn gồm phần tử đầu.
#[test]
fn cat_lat_incl_am_sau() {
    let src = "fn main():\n    let xs = [0, 1, 2, 3, 4]\n    print(xs[..=-100])\n    print(xs[..=-5])\n    print(xs[..=-1])\n    print(xs[2..=-100])\n    print(xs[-100..=-1])\n    print(\"aốb\"[..=-100])\n";
    let (ca, oa, ea) = chay("incl-am", src, &["run", "--interp", "--no-cache"]);
    assert_eq!(ca, 0, "interp: {oa} {ea}");
    let (cb, ob, eb) = chay("incl-am-vm", src, &["run", "--no-cache"]);
    assert_eq!(cb, 0, "VM: {ob} {eb}");
    assert_eq!(ob, oa, "VM phải cùng byte stdout");
    assert_eq!(
        oa, "[]\n[0]\n[0, 1, 2, 3, 4]\n[]\n[0, 1, 2, 3, 4]\n\n",
        "interp sai: {oa} {ea}"
    );
}
