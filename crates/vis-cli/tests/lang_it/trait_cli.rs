// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-29 — **trait + derives qua binary**: dispatch **tĩnh** (cùng HIR) ⇒ interp và VM **khớp nhau**;
//! `derives Eq/Show/Json` chạy bằng ngữ nghĩa có sẵn; lỗi phương thức dùng `VS0403` (nghĩa mở rộng).

use std::process::Command;

const S: &str = "# SPDX-License-Identifier: MIT OR Apache-2.0\n";

fn tam(ten: &str, body: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("vis-trait-{}-{}", ten, std::process::id()));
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

// **VD-222**: `Show` là trait dựng sẵn (`fn show(self) -> str`) — không khai lại (`VS0302`);
// chỉ cần `impl Show for Hop:` với đúng chữ ký builtin.
const TRAIT_SHOW: &str = "type Hop:\n    gia_tri: int\n\nimpl Show for Hop:\n    fn show(self) -> str:\n        \"hop\"\n\nfn main() -> ():\n    let h: Hop = {gia_tri: 1}\n    print(h.show())\n";

/// **Ca dispatch thật** (yêu cầu Agent 0): chạy **cả** interp và VM, in đúng, khớp nhau.
#[test]
fn dispatch_impl_show_chay_ca_hai_duong() {
    let p = tam("show", TRAIT_SHOW);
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
    assert_eq!(oi, "hop\n");
    assert_eq!(ov, oi, "hai đường phải khớp: {ev}");
}

#[test]
fn dispatch_inherent_hai_duong() {
    let p = tam(
        "inherent",
        "type Hop:\n    gia_tri: int\n\nimpl Hop:\n    fn gap(self) -> int:\n        self.gia_tri\n\nfn main() -> ():\n    let h: Hop = {gia_tri: 7}\n    print(h.gap())\n",
    );
    let (_, oi, _) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (_, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(oi, "7\n");
    assert_eq!(ov, oi, "vm: {ev}");
}

#[test]
fn derives_eq_show_json_chay_that() {
    let p = tam(
        "derives",
        "type Hop derives Eq, Show, Json:\n    gia_tri: int\n\nfn main() -> ():\n    let a: Hop = {gia_tri: 1}\n    let b: Hop = {gia_tri: 1}\n    print(a == b)\n    print(a)\n",
    );
    let (c, o, e) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "true\nHop(gia_tri: 1)\n");
    let (c2, o2, _) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(c2, 0);
    assert_eq!(o2, o);
}

#[test]
fn thieu_phuong_thuc_la_vs0403_va_noi_phuong_thuc() {
    let p = tam(
        "thieu",
        "type Hop:\n    gia_tri: int\n\nlet h: Hop = {gia_tri: 1}\nprint(h.khong_co())\n",
    );
    let (c, _, e) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c, 0);
    assert!(e.contains("VS0403"), "stderr: {e}");
    assert!(
        e.contains("phương thức"),
        "thông điệp phải nói **phương thức** (nghĩa mở rộng ST-29): {e}"
    );
}

#[test]
fn impl_thieu_phuong_thuc_trait_la_vs0403() {
    let p = tam(
        "implthieu",
        "trait Show:\n    fn show(self) -> str\n\ntype Hop:\n    gia_tri: int\n\nimpl Show for Hop:\n    fn khac(self) -> str:\n        \"x\"\n",
    );
    let (c, _, e) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c, 0);
    assert!(e.contains("VS0403"), "stderr: {e}");
    assert!(e.contains("show"), "phải nêu tên phương thức thiếu: {e}");
}

#[test]
fn derives_la_bao_vs0403() {
    let p = tam("derive-la", "type Hop derives La:\n    gia_tri: int\n");
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    let tap = format!("{o}{e}");
    assert_ne!(c, 0);
    assert!(tap.contains("VS0403"), "TAP: {tap}");
}

#[test]
fn check_va_run_cung_ket_luan_phuong_thuc() {
    let p = tam(
        "cungketluan",
        "type Hop:\n    gia_tri: int\n\nlet h: Hop = {gia_tri: 1}\nprint(h.khong_co())\n",
    );
    let (c1, o1, _) = chay(&["check", p.to_str().unwrap()]);
    let (c2, _, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c1, 0, "check phải bắt: {o1}");
    assert_ne!(c2, 0, "run phải bắt: {e2}");
    assert!(o1.contains("VS0403"), "check: {o1}");
    assert!(e2.contains("VS0403"), "run: {e2}");
}

/// **Sóng 161 (VD-559)** — `async` trên `type`/`enum`/`trait`/`const` phải là `VS0415` (SPEC
/// §"async sai chỗ"); trước vá parser nhận modifier rồi lowering bỏ qua ⇒ exit 0 im lặng.
#[test]
fn async_sai_cho_tren_khai_bao_la_vs0415() {
    let ca = [
        ("type", "async type A:\n    x: int\n"),
        ("enum", "async enum E:\n    A\n"),
        ("trait", "async trait T:\n    fn m(self) -> int\n"),
        ("const", "async const X: int = 1\n"),
        ("use", "async use std.fs\n"),
        ("impl", "async impl P:\n    fn f(self) -> int:\n        1\n"),
    ];
    for (ten, body) in ca {
        let p = tam(ten, body);
        let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
        let tap = format!("{o}{e}");
        assert_ne!(c, 0, "[{ten}] phải exit ≠ 0; TAP: {tap}");
        assert!(tap.contains("VS0415"), "[{ten}] thiếu VS0415: TAP: {tap}");
    }
    // `async fn` cấp tệp vẫn hợp lệ — không hồi quy.
    let p = tam(
        "asyncfn",
        "async fn f() -> int:\n    1\n\nfn main() -> ():\n    print(f())\n",
    );
    let (c, o, e) = chay(&["check", p.to_str().unwrap()]);
    assert_eq!(c, 0, "async fn cấp tệp không được báo: {o}{e}");
}

/// **ST-516 S5 (#231)** — thân mặc định gọi `self.b()` của trait `B` mà kiểu
/// chưa cài `B` (không khai siêu trait) ⇒ `VS0403` *tĩnh tại `impl`*, không
/// còn xanh ở `check` rồi trap `VS0501` lúc chạy.
#[test]
fn than_mac_dinh_goi_trait_khac_thieu_impl_la_vs0403() {
    let p = tam(
        "s5thieu",
        "trait B:\n    fn b(self) -> str\ntrait A:\n    fn x(self) -> int\n    fn a(self) -> str:\n        self.b()\ntype T:\n    n: int\nimpl A for T:\n    fn x(self) -> int:\n        self.n\nfn main():\n    let t: T = T(n: 1)\n    print(t.a())\n",
    );
    let (c, o, _) = chay(&["check", p.to_str().unwrap()]);
    assert_ne!(c, 0, "check phải bắt tĩnh: {o}");
    assert!(o.contains("VS0403"), "thiếu VS0403: {o}");
    assert!(
        o.contains("thân mặc định"),
        "thông điệp phải nêu thân mặc định: {o}"
    );
    assert!(o.contains("self.b"), "thông điệp phải nêu lời gọi: {o}");
    assert!(o.contains("`B`"), "thông điệp phải nêu trait thiếu: {o}");
    let (c2, _, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c2, 0);
    assert!(e2.contains("VS0403"), "run phải dừng ở lỗi tĩnh: {e2}");
    assert!(
        !e2.contains("VS0501"),
        "không được còn trap runtime VS0501: {e2}"
    );
}

/// **ST-516 S5 (#231)**: có cài `B` thì thân mặc định gọi qua vẫn chạy đúng.
#[test]
fn than_mac_dinh_goi_trait_khac_co_impl_van_chay() {
    let p = tam(
        "s5dub",
        "trait B:\n    fn b(self) -> str\ntrait A:\n    fn x(self) -> int\n    fn a(self) -> str:\n        self.b()\ntype T:\n    n: int\nimpl B for T:\n    fn b(self) -> str:\n        \"B!\"\nimpl A for T:\n    fn x(self) -> int:\n        self.n\nfn main():\n    let t: T = T(n: 1)\n    print(t.a())\n",
    );
    for extra in [&[][..], &["--vm"][..]] {
        let mut args = vec!["run", "--no-strict-caps", "--no-cache"];
        args.extend(extra);
        args.push(p.to_str().unwrap());
        let (c, o, e) = chay(&args);
        assert_eq!(c, 0, "phải chạy: {e}");
        assert_eq!(o, "B!\n");
    }
}
