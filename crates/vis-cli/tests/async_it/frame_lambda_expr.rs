// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-681 (VD-731)** — lambda thân **biểu thức** (`x => …`) trong chương trình có `async fn`:
//! đường frame của interp phải trả giá trị như VM, không phải `()`.
//!
//! Ca gốc: tệp chỉ cần **khai** `async fn` (không `spawn`) là CLI chọn frame driver; closure
//! `x => x * 2` trước đây trả `()` (`[(), (), ()]`, `filter` trap `VS0501`) trong khi VM đúng.

use std::path::PathBuf;
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-st681-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let p = d.join("main.vis");
    std::fs::write(&p, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache"]);
    c.args(if vm { None } else { Some("--interp") });
    let o = c.arg(&p).output().expect("chạy vis run");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn lambda_bieu_thuc_trong_chuong_trinh_async_tra_gia_tri() {
    let src = r#"async fn tang(x: int) -> int:
    x + 1

fn main():
    let a = spawn tang(19)
    print([1, 2, 3].map(x => x * 2))
    print([1, 2, 3, 4].filter(x => x > 2))
    let f = x => x * 5
    print(f(2), await a)
"#;
    let (ci, oi, ei) = chay("lambda-interp", src, false);
    let (cv, ov, ev) = chay("lambda-vm", src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    let mong = "[2, 4, 6]\n[3, 4]\n10 20\n";
    assert_eq!(oi, mong, "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
