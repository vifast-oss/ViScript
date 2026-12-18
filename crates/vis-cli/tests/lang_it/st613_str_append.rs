// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-613 (VD-680)** — `s = s + t` (t là biến) nối chuỗi **tại chỗ** trong VM.
//! Trước đây fast-op `AddLocalLocalAssign` chỉ xử lý `Int`, nên chuỗi rơi về đường tổng quát
//! clone mỗi vòng (O(n²)). Test này khoá ngữ nghĩa: tham chiếu, tự nối, đích ≠ nguồn trái,
//! trộn nối biến/hằng, closure ghi ngược — parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st613-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache", "--unlimited-budget"]);
    if !vm {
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

fn parity(tag: &str, src: &str, want: &str) {
    let a = chay(tag, src, false);
    let b = chay(tag, src, true);
    assert_eq!(a.0, 0, "[{tag}] interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "[{tag}] vm stderr: {}", b.2);
    assert_eq!(a.1, want, "[{tag}] stdout: {:?}", a.1);
    assert_eq!(a.1, b.1, "[{tag}] interp ≢ vm");
}

#[test]
fn noi_chuoi_bien_trong_vong_lap() {
    let src = r#"fn main():
    var s = ""
    let t = "abc"
    var i = 0
    while i < 10000:
        s = s + t
        i = i + 1
    print(s.len())
    print(s.len() == 30000)
"#;
    parity("loop", src, "30000\ntrue\n");
}

#[test]
fn tham_chieu_va_tu_noi() {
    // `let b = a` sao chép String ⇒ nối tại chỗ `a` không được đổi `b`.
    let src = r#"fn main():
    var a = "ab"
    let b = a
    a = a + b
    print(a)
    print(b)
    var c = "xy"
    c = c + c
    print(c)
"#;
    parity("alias", src, "abab\nab\nxyxy\n");
}

#[test]
fn dich_khac_nguon_trai_va_tron_hang() {
    let src = r#"fn main():
    var s = "b"
    let t = "a"
    s = t + s
    print(s)
    var u = "x"
    let v = "y"
    u = u + v
    u = u + "z"
    print(u)
    var n = 1
    let m = 2
    n = n + m
    print(n)
"#;
    parity("order-mix", src, "ab\nxyz\n3\n");
}

#[test]
fn cong_gan_va_hang_van_parity() {
    let src = r#"fn main():
    var s = "a"
    let t = "bc"
    s += t
    s += "d"
    print(s)
    var u = ""
    var i = 0
    while i < 100:
        u = u + "x"
        u += t
        i = i + 1
    print(u.len())
"#;
    parity("plus-eq", src, "abcd\n300\n");
}

#[test]
fn closure_ghi_nguoc_van_dung() {
    let src = r#"fn main():
    var s = "a"
    let f = fn() -> str: s
    s = s + "b"
    print(f())
    print(s)
"#;
    parity("closure", src, "a\nab\n");
}
