// SPDX-License-Identifier: MIT OR Apache-2.0
//! **P0 (VD-170) + R12a (VD-178)** — `newtype`/`alias` là từ khoá **đã bỏ** ⇒ `VS0203` ngay dòng
//! khai báo; cú pháp mới `type X = T` / `type Email(str)` xanh.
//!
//! Đỏ-trước (P0): trước P0, `newtype Met = float` một mình ⇒ `vis check` exit 0 (im lặng).
//! **R12a**: parser chặn `alias`/`newtype` ⇒ `VS0203` + gợi ý; `type Met(float)` thay thế.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-p0-newtype-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("phải tạo được thư mục tạm");
    d
}

fn write(d: &Path, name: &str, src: &str) -> String {
    let p = d.join(name);
    std::fs::write(&p, src).expect("phải ghi được tệp tạm");
    p.to_string_lossy().into_owned()
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("phải chạy được binary `vis`")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn newtype_tu_khoa_da_bo() {
    let d = dir("decl");
    let f = write(&d, "a.vis", "newtype Met = float\n");
    let o = run(&["check", &f]);
    let out = stdout(&o);
    assert_eq!(
        o.status.code(),
        Some(1),
        "phải đỏ vì `newtype` đã bỏ: {out}"
    );
    assert!(out.contains("not ok"), "phải có dòng not ok: {out}");
    assert!(
        out.contains("VS0203"),
        "phải là VS0203 (từ khoá đã bỏ): {out}"
    );
    assert!(
        out.contains("type Email(str)"),
        "gợi ý phải nêu cú pháp mới: {out}"
    );
    assert!(
        out.contains("1:1"),
        "phải báo ở **dòng khai báo** (1:1): {out}"
    );
}

#[test]
fn type_newtype_cu_phap_moi_xanh() {
    // Cổng doc-examples (QD §7.4) chạy `vis check --syntax` — cú pháp mới phải xanh.
    let d = dir("syntax");
    let f = write(&d, "a.vis", "type Met(float)\n");
    let o = run(&["check", "--syntax", &f]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "`--syntax` phải xanh (cổng tài liệu): {}",
        stdout(&o)
    );
}

/// **ST-783** — `type Email(str)` là newtype **trong suốt**: dùng được làm kiểu tham số/biến
/// (trước đây `VS0303` "chưa hỗ trợ"), và chạy ra cùng byte trên hai engine.
#[test]
fn newtype_dung_lam_kieu_va_chay_hai_engine() {
    let d = dir("dung-kieu");
    let f = write(
        &d,
        "a.vis",
        "type Email(str)\n\nfn chuan_hoa(e: Email) -> str:\n    let Email(s) = e\n    s.lower()\n\nfn main():\n    print(chuan_hoa(Email(\"A@B\")))\n",
    );
    let c = run(&["check", &f]);
    assert_eq!(
        c.status.code(),
        Some(0),
        "`check` phải xanh: {}",
        stdout(&c)
    );
    let i = run(&["run", "--no-strict-caps", "--no-cache", "--interp", &f]);
    let v = run(&["run", "--no-strict-caps", "--no-cache", "--vm", &f]);
    assert_eq!(
        i.status.code(),
        Some(0),
        "interp phải chạy: {}",
        String::from_utf8_lossy(&i.stderr)
    );
    assert_eq!(stdout(&i), "a@b\n", "interp stdout");
    assert_eq!(
        v.status.code(),
        Some(0),
        "VM phải chạy: {}",
        String::from_utf8_lossy(&v.stderr)
    );
    assert_eq!(stdout(&v), stdout(&i), "hai engine phải cùng byte stdout");
}

#[test]
fn alias_tu_khoa_da_bo() {
    let d = dir("alias");
    let f = write(
        &d,
        "a.vis",
        "alias Met = float\nlet x: Met = 1.5\nprint(x)\n",
    );
    let o = run(&["check", &f]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(1), "`alias` đã bỏ ⇒ đỏ: {out}");
    assert!(out.contains("VS0203"), "phải là VS0203: {out}");
    assert!(
        out.contains("type X = T"),
        "gợi ý phải nêu `type X = T`: {out}"
    );
}
