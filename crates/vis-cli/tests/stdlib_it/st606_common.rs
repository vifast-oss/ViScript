// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-606 (VD-673, F13)** — HOF 1 đối số dùng `Host::call_1` (đường `eval_tiny` của VM):
//! `list.map/filter/each`, `any/all/find` và shell `get/select/where/each` phải giữ nguyên
//! kết quả, trap arity và trap tràn **byte-bằng** giữa interp và VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st606-{tag}-{}-{n}", std::process::id()));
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

/// Bỏ tiền tố đường dẫn tệp tạm (mỗi engine một thư mục) để so phần chẩn đoán.
fn chuan(s: &str) -> String {
    match s.find("error ") {
        Some(i) => s[i..].to_string(),
        None => s.to_string(),
    }
}

#[test]
fn hof_tiny_ket_qua_parity() {
    let src = r#"use std/list
fn main():
    let xs = list.repeat([1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 2)
    print(xs.map(x => x * x).len())
    print(xs.filter(x => x % 3 == 0).len())
    print(xs.any(x => x == 7))
    print(xs.all(x => x > 0))
    match xs.find(x => x == 5):
        Some(v): print("find {v}")
        None: print("find ?")
    xs.each(x => ())
    print("each ok")
"#;
    let a = chay("ketqua", src, false);
    let b = chay("ketqua", src, true);
    assert_eq!(a.0, 0, "interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "vm stderr: {}", b.2);
    assert_eq!(a.1, "20\n6\ntrue\ntrue\nfind 5\neach ok\n", "{:?}", a.1);
    assert_eq!(a.1, b.1, "interp ≢ vm");
}

#[test]
fn hof_arity_va_tran_byte_bang() {
    // **ST-690 (VD-742)**: lambda 2 đối số cho HOF 1 đối số bị chối tại `check` (VS0412);
    // trước đây `check` xanh rồi trap `VS0501` ở lúc chạy.
    let arity =
        "use std/list\nfn main():\n    let xs = [1, 2, 3]\n    print(xs.map((a, b) => a + b))\n";
    let a = chay("arity", arity, false);
    let b = chay("arity", arity, true);
    assert_eq!(a.0, 2, "interp stderr: {}", a.2);
    assert_eq!(b.0, 2, "vm stderr: {}", b.2);
    for (ten, t) in [("interp", &a), ("vm", &b)] {
        assert!(t.2.contains("VS0412"), "[{ten}] stderr: {}", t.2);
        assert!(
            t.2.contains("`map` cần hàm **1 tham số**"),
            "[{ten}] phải cùng thông điệp arity: {}",
            t.2
        );
    }
    assert_eq!(chuan(&a.2), chuan(&b.2), "arity interp ≢ vm");
    // Tràn i64 trong thân lambda tí hon (`x * 2`) ⇒ `VS0507` byte-bằng.
    let ovf = "use std/list\nfn main():\n    let xs = list.repeat([9223372036854775807], 4)\n    let ys = xs.map(x => x * 2)\n    print(ys.len())\n";
    let c = chay("ovf", ovf, false);
    let d = chay("ovf", ovf, true);
    assert_eq!(c.0, 101, "interp stderr: {}", c.2);
    assert_eq!(d.0, 101, "vm stderr: {}", d.2);
    assert!(c.2.contains("VS0507"), "interp stderr: {}", c.2);
    assert!(d.2.contains("VS0507"), "vm stderr: {}", d.2);
    assert_eq!(chuan(&c.2), chuan(&d.2), "tràn interp ≢ vm");
}
