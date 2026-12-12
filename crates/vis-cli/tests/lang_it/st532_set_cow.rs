// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-532 (VD-626)** — tách ô đích cho `set.add`/`set.remove` ở interp:
//! `a = a.add(x)` sửa tại chỗ O(1) thay vì `Rc::make_mut` chép cả set mỗi vòng.
//! Các ca dưới khoá **ngữ nghĩa giá trị + CoW**: alias `let b = a` phải giữ bản
//! cũ; `let b = a.add(x)` không được đổi `a`; thêm trùng là idempotent.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st532-{tag}-{}-{n}", std::process::id()));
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

fn chay_duoc(tag: &str, src: &str, mong: &str) {
    let (ci, oi, ei) = chay(tag, src, false);
    let (cv, ov, ev) = chay(tag, src, true);
    assert_eq!(ci, 0, "{tag} [interp]: exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "{tag} [vm]: exit {cv}, stderr: {ev}");
    assert_eq!(oi, mong, "{tag} [interp]: stdout khác kỳ vọng");
    assert_eq!(oi, ov, "{tag}: VM khác byte stdout");
}

/// Alias `let b = a` phải giữ bản cũ khi `a = a.add(x)` (CoW).
#[test]
fn alias_add_giu_ban_cu() {
    chay_duoc(
        "alias-add",
        r#"fn main():
    var a = set{1}
    let b = a
    a = a.add(2)
    print(b.len())
    print(a.len())
"#,
        "1\n2\n",
    );
}

/// Alias + remove: `b` vẫn đủ phần tử, `a` mất phần tử đã xoá.
#[test]
fn alias_remove_giu_ban_cu() {
    chay_duoc(
        "alias-remove",
        r#"fn main():
    var a = set{1, 2}
    let b = a
    a = a.remove(1)
    print(b.len())
    print(a.len())
"#,
        "2\n1\n",
    );
}

/// Không tự gán: `let b = a.add(x)` không được đổi `a`.
#[test]
fn add_khong_tu_gan_khong_doi_bien_goc() {
    chay_duoc(
        "no-self-assign",
        r#"fn main():
    var a = set{1}
    let b = a.add(2)
    print(a.len())
    print(b.len())
"#,
        "1\n2\n",
    );
}

/// Thêm trùng là idempotent; xoá phần tử không có là no-op.
#[test]
fn add_trung_va_remove_khong_co() {
    chay_duoc(
        "idempotent",
        r#"fn main():
    var a = set{1}
    a = a.add(1)
    a = a.add(2)
    a = a.remove(9)
    print(a.len())
"#,
        "2\n",
    );
}

/// Chuỗi add/remove xen kẽ vẫn đúng thứ tự và nội dung.
#[test]
fn chuoi_add_remove_xen_ke() {
    chay_duoc(
        "interleaved",
        r#"fn main():
    var a = set{}
    for i in 0..5:
        a = a.add(i)
    a = a.remove(2)
    print(a.to_list())
"#,
        "[0, 1, 3, 4]\n",
    );
}
