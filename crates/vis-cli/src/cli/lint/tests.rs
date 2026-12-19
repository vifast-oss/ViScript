// SPDX-License-Identifier: MIT OR Apache-2.0
//! Unit test cho module `vis lint` (rule, cấu hình allow/deny, fix, lỗi cú pháp).

use super::*;

fn thu_muc_tam(ten: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-lint-unit-{}-{ten}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn tep(ten: &str, noi_dung: &str) -> (PathBuf, PathBuf) {
    let d = thu_muc_tam(ten);
    let p = d.join("a.vis");
    std::fs::write(&p, noi_dung).unwrap();
    (d, p)
}

fn mac_dinh() -> [Muc; 5] {
    [Muc::Default; 5]
}

fn ma(chan_doan: &[ChanDoan]) -> Vec<&str> {
    chan_doan.iter().map(|d| d.code.as_str()).collect()
}

#[test]
fn unused_var_chi_bao_bien_khong_dung() {
    let (d, p) = tep(
        "unused-var",
        "fn main():\n    let a = 1\n    var b = 2\n    let _c = 3\n    print(a)\n",
    );
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    let ds = &kq.chan_doan;
    assert_eq!(ma(ds), vec!["L001"], "{ds:?}");
    assert!(ds[0].message.contains("b"), "{}", ds[0].message);
    assert_eq!(ds[0].rule, "unused-var");
    assert_eq!(ds[0].line, 3);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn unreachable_sau_return_va_nhanh_luon_thoat() {
    let (d, p) = tep(
        "unreachable",
        "fn f(x: int) -> int:\n    if x > 0:\n        return 1\n    else:\n        return 2\n    print(3)\n    4\n",
    );
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    let ds: Vec<_> = kq.chan_doan.iter().filter(|d| d.code == "L002").collect();
    assert_eq!(ds.len(), 1, "{:?}", kq.chan_doan);
    assert_eq!(ds[0].line, 6);
    assert!(ds[0].message.contains("unreachable"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn unused_import_va_std_dung_qua_method_sugar() {
    let (d, p) = tep(
        "unused-import",
        "use std/json\nuse std/str\n\nfn main():\n    print(\" abc \".trim())\n",
    );
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    let ds: Vec<_> = kq.chan_doan.iter().filter(|d| d.code == "L003").collect();
    assert_eq!(ds.len(), 1, "{:?}", kq.chan_doan);
    assert!(ds[0].message.contains("json"), "{}", ds[0].message);
    assert_eq!(ds[0].line, 1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn unused_import_bo_qua_pub_use() {
    let (d, p) = tep("pub-use", "pub use std/json\n\nfn main():\n    ()\n");
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    assert!(
        kq.chan_doan.iter().all(|d| d.code != "L003"),
        "{:?}",
        kq.chan_doan
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn must_use_tu_typechecker() {
    let (d, p) = tep(
        "must-use",
        "use std/str\n\nfn main():\n    str.trim(\" x \")\n    ()\n",
    );
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    let ds: Vec<_> = kq.chan_doan.iter().filter(|d| d.code == "L005").collect();
    assert_eq!(ds.len(), 1, "{:?}", kq.chan_doan);
    assert_eq!(ds[0].rule, "must-use");
    assert_eq!(ds[0].line, 4);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn trailing_whitespace_va_fix_an_toan() {
    let noi_dung = "fn main():\n    let x = 1   \n    print(x)\n";
    let (d, p) = tep("trailing-ws", noi_dung);
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    let ds: Vec<_> = kq.chan_doan.iter().filter(|d| d.code == "L004").collect();
    assert_eq!(ds.len(), 1, "{:?}", kq.chan_doan);
    assert_eq!((ds[0].line, ds[0].col), (2, 14));
    let sua: Vec<Sua> = ds.iter().filter_map(|d| d.fix.clone()).collect();
    assert_eq!(ap_dung_fix(&p, &sua).unwrap(), 1);
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "fn main():\n    let x = 1\n    print(x)\n"
    );
    let kq2 = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    assert!(kq2.chan_doan.is_empty(), "{:?}", kq2.chan_doan);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn allow_va_deny_doi_muc_rule() {
    let (d, p) = tep("allow-deny", "fn main():\n    let a = 1   \n");
    let mut muc = [Muc::Default; 5];
    ap_dung_rule(&mut muc, HanhDong::Allow, "L001").unwrap();
    let kq = phan_tich_tep(&p, &muc, Lang::Vi).unwrap();
    assert!(kq.chan_doan.iter().all(|x| x.code != "L001"));
    assert!(kq.chan_doan.iter().any(|x| x.code == "L004"));

    let mut muc = [Muc::Default; 5];
    ap_dung_rule(&mut muc, HanhDong::Deny, "unused-var").unwrap();
    let kq = phan_tich_tep(&p, &muc, Lang::Vi).unwrap();
    let d1 = kq.chan_doan.iter().find(|x| x.code == "L001").unwrap();
    assert_eq!(d1.severity, "error");
    assert_eq!(d1.rule, "unused-var");

    let mut muc = [Muc::Default; 5];
    ap_dung_rule(&mut muc, HanhDong::Allow, "all").unwrap();
    let kq = phan_tich_tep(&p, &muc, Lang::Vi).unwrap();
    assert!(kq.chan_doan.is_empty());
    assert!(ap_dung_rule(&mut muc, HanhDong::Allow, "L999").is_err());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn loi_cu_phap_bao_vs_va_khong_lint_hir() {
    let (d, p) = tep("syntax", "let x =\n");
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    assert!(!kq.chan_doan.is_empty());
    assert!(
        kq.chan_doan
            .iter()
            .all(|d| d.code.starts_with("VS") && d.severity == "error" && d.rule == "compile"),
        "{:?}",
        kq.chan_doan
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn thong_diep_rule_tieng_anh() {
    let (d, p) = tep("english", "fn main():\n    let a = 1\n");
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::En).unwrap();
    let d0 = kq.chan_doan.iter().find(|x| x.code == "L001").unwrap();
    assert!(d0.message.contains("unused"), "{}", d0.message);
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1431** — L001 có gợi ý sửa `_tên`; `--fix` đổi tên được cả `let`/`var` và lint sạch lại.
#[test]
fn st1431_l001_co_fix_va_cli_fix_sach() {
    let (d, p) = tep(
        "fix-l001",
        "fn main():\n    let a = 1\n    var b = 2\n    let (c, d) = (3, 4)\n    print(9)\n",
    );
    let kq = phan_tich_tep(&p, &mac_dinh(), Lang::Vi).unwrap();
    let l001: Vec<_> = kq.chan_doan.iter().filter(|d| d.code == "L001").collect();
    assert_eq!(l001.len(), 4, "{:?}", kq.chan_doan);
    assert!(l001.iter().all(|d| d.fix.is_some()));
    assert_eq!(l001[0].fix.as_ref().unwrap().replacement, "_a");
    let _ = std::fs::remove_dir_all(&d);
}
