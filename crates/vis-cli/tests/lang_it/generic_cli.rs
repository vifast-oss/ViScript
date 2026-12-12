// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-28 — generic qua **binary**: (1) `check` và `run` phải **cùng kết luận**, (2) VM chạy `fn main`
//! **như interp** (bug phát hiện ở ST-28: VM bỏ qua `main`), (3) thông điệp mâu thuẫn kiểu có `T`.

use std::process::Command;

const S: &str = "# SPDX-License-Identifier: MIT OR Apache-2.0\n";

fn tam(ten: &str, body: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("vis-gen-{}-{}", ten, std::process::id()));
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(&p, format!("{S}{body}")).expect("ghi");
    p
}

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

const DUNG: &str =
    "fn cong[T](a: T, b: T) -> T:\n    a + b\n\nfn main() -> ():\n    print(cong(1, 2))\n";
const SAI: &str =
    "fn cong[T](a: T, b: T) -> T:\n    a + b\n\nfn main() -> ():\n    print(cong(1, \"a\"))\n";

#[test]
fn check_va_run_cung_ket_luan_hop_le() {
    let p = tam("dung", DUNG);
    let (c1, o1, e1) = chay(&["check", p.to_str().unwrap()]);
    let (c2, o2, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_eq!(c1, 0, "check phải xanh: {o1} {e1}");
    assert_eq!(c2, 0, "run phải xanh: {o2} {e2}");
    assert_eq!(o2, "3\n");
}

#[test]
fn check_va_run_cung_ket_luan_mau_thuan() {
    let p = tam("sai", SAI);
    let (c1, o1, _e1) = chay(&["check", p.to_str().unwrap()]);
    let (c2, _o2, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c1, 0, "check phải `not ok`: {o1}");
    assert_ne!(c2, 0, "run phải lỗi: {e2}");
    assert!(o1.contains("VS0412"), "check: {o1}");
    assert!(e2.contains("VS0412"), "run: {e2}");
    for m in ["T", "int", "str"] {
        assert!(e2.contains(m), "thông điệp phải nêu `{m}`: {e2}");
    }
}

#[test]
fn vm_chay_ham_main_nhu_interp() {
    // Bug phát hiện ở ST-28: codegen trỏ entry vào **thân cấp tệp**, bỏ qua `fn main`.
    let p = tam(
        "mainfn",
        "fn giu[T](x: T) -> T:\n    x\n\nfn main() -> ():\n    print(giu(42))\n",
    );
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "42\n");
    assert_eq!(ov, oi, "VM phải chạy `main` **như interp**: {ev}");
}

#[test]
fn generic_hai_kieu_cung_chuong_trinh_hai_duong() {
    let p = tam(
        "haikieu",
        "fn giu[T](x: T) -> T:\n    x\n\nfn main() -> ():\n    print(giu(1))\n    print(giu(\"a\"))\n",
    );
    let (_, oi, _) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (_, ov, _) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(oi, "1\na\n");
    assert_eq!(ov, oi);
}

/// **ST-591 (VD-659, nợ #249)** — annot `let y: T` trong thân generic phải phân giải được
/// (trước đây `generic_scope` bị đóng trước thân ⇒ `VS0303` oan); interp ≡ VM.
#[test]
fn let_annot_t_trong_than_generic_parity() {
    let p = tam(
        "annot-t",
        "fn giu[T](x: T) -> T:\n    let y: T = x\n    return y\n\nfn main() -> ():\n    print(giu(42))\n    print(giu(\"hi\"))\n",
    );
    let path = p.to_str().unwrap();
    let (c1, o1, e1) = chay(&["check", path]);
    assert_eq!(c1, 0, "check phải xanh: {o1} {e1}");
    let (c2, o2, e2) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    assert_eq!(c2, 0, "interp phải chạy: {o2} {e2}");
    assert_eq!(o2, "42\nhi\n");
    let (c3, o3, e3) = chay(&["run", "--no-cache", "--no-strict-caps", "--vm", path]);
    assert_eq!(c3, 0, "vm phải chạy: {o3} {e3}");
    assert_eq!(o3, o2, "interp ≢ vm");
}

/// Mở scope **không** được nới lỏng kiểu: `let y: T = 1` vẫn `VS0412`.
#[test]
fn let_annot_t_sai_kieu_van_vs0412() {
    let p = tam(
        "annot-t-sai",
        "fn giu[T](x: T) -> T:\n    let y: T = 1\n    return y\n\nfn main() -> ():\n    print(giu(true))\n",
    );
    let path = p.to_str().unwrap();
    let (c, o, _e) = chay(&["check", path]);
    assert_ne!(c, 0, "phải bị chối tĩnh: {o}");
    assert!(o.contains("VS0412"), "cần VS0412: {o}");
    assert!(
        o.contains("`T`") && o.contains("`int`"),
        "cần nêu T/int: {o}"
    );
}

/// Annot chứa generic (`Hop[T]`) trong thân generic đọc trường được (không `VS0403`).
#[test]
fn let_annot_hopt_trong_than_generic() {
    let p = tam(
        "annot-hop",
        "type Hop[T]:\n    v: T\n\nfn idh[T](h: Hop[T]) -> T:\n    let hh: Hop[T] = h\n    return hh.v\n\nfn main():\n    print(idh(Hop(v: 5)))\n",
    );
    let path = p.to_str().unwrap();
    let (c, o, e) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    assert_eq!(c, 0, "phải chạy: {o} {e}");
    assert_eq!(o, "5\n");
}

/// Cùng quy tắc cho thân method của `impl Hop[T]`.
#[test]
fn let_annot_t_trong_method_generic() {
    let p = tam(
        "annot-method",
        "type Hop[T]:\n    v: T\n\nimpl Hop[T]:\n    fn lay(self) -> T:\n        let y: T = self.v\n        return y\n\nfn main():\n    print(Hop(v: 7).lay())\n",
    );
    let path = p.to_str().unwrap();
    let (c, o, e) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    assert_eq!(c, 0, "phải chạy: {o} {e}");
    assert_eq!(o, "7\n");
}
