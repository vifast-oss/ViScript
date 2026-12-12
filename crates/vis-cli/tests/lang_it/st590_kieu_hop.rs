// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-590 (VD-657)** — gợi ý khi người dùng thử **kiểu hợp** `A | B`:
//! ViScript không có kiểu hợp; chẩn đoán phải nói thẳng thay vì "mong `=`, thật `|`".

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st590-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn check(tag: &str, src: &str) -> (i32, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["check"])
        .arg(&f)
        .output()
        .expect("chạy vis check");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

#[test]
fn let_kieu_hop_goi_y() {
    let (c, e) = check(
        "let",
        "fn main():\n    let x: int | str = 1\n    print(x)\n",
    );
    assert_eq!(c, 1, "phải là lỗi tĩnh (TAP not ok): {e}");
    assert!(e.contains("VS0201"), "cần VS0201: {e}");
    assert!(e.contains("không có kiểu hợp"), "cần gợi ý kiểu hợp: {e}");
}

#[test]
fn return_kieu_hop_goi_y() {
    let (c, e) = check(
        "ret",
        "fn f(x: int) -> int | str:\n    return x\n\nfn main():\n    print(f(1))\n",
    );
    assert_eq!(c, 1, "phải là lỗi tĩnh (TAP not ok): {e}");
    assert!(e.contains("VS0201"), "cần VS0201: {e}");
    assert!(e.contains("không có kiểu hợp"), "cần gợi ý kiểu hợp: {e}");
}
