// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1371** — test tích hợp CLI cho `vis lint`: help/completion, text/json/sarif, allow/deny,
//! fix, vis.toml `[lint]`, exit code 0/1/2.

use std::path::PathBuf;
use std::process::Command;

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .env_remove("VIS_LANG")
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn chay_trong(dir: &std::path::Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(dir)
        .env_remove("VIS_LANG")
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn thu_muc(ten: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-lint-it-{}-{ten}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn lint_help_va_completion() {
    for args in [
        &["lint", "--help"][..],
        &["--help", "lint"][..],
        &["help", "lint"][..],
    ] {
        let (c, o, e) = chay(args);
        assert_eq!(c, 0, "{args:?}: {e}");
        assert!(o.contains("dùng: vis lint"), "{args:?}: {o}");
        for manh in [
            "L001", "L002", "L003", "L004", "L005", "--format", "--allow", "--deny", "--fix",
            "vis.toml",
        ] {
            assert!(o.contains(manh), "{args:?} thiếu {manh}: {o}");
        }
        assert!(!e.contains("dùng: vis"), "help phải ra stdout: {e}");
    }
    let (c, o, _) = chay(&["--help"]);
    assert_eq!(c, 0);
    assert!(o.contains("vis lint"), "help tổng thiếu lint: {o}");
    let (c, o, _) = chay(&["completion", "bash"]);
    assert_eq!(c, 0);
    assert!(o.contains("lint"), "completion thiếu lint: {o}");
}

#[test]
fn lint_text_json_sarif_allow_deny() {
    let d = thu_muc("formats");
    let p = d.join("a.vis");
    std::fs::write(&p, "fn main():\n    let a = 1\n").unwrap();
    let fp = p.to_string_lossy().to_string();

    let (c, o, _) = chay(&["lint", &fp]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("L001"), "{o}");
    assert!(o.contains("unused-var"), "{o}");
    assert!(o.contains("warning[L001 unused-var]"), "{o}");
    assert!(o.contains(":2:9:"), "{o}");

    let (c, o, _) = chay(&["lint", "--json", &fp]);
    assert_eq!(c, 1, "{o}");
    assert!(o.starts_with('{') && o.ends_with("\n"), "{o}");
    for manh in [
        "\"schema_version\":1",
        "\"ok\":false",
        "\"code\":\"L001\"",
        "\"rule\":\"unused-var\"",
        "\"severity\":\"warning\"",
        "\"line\":2",
        "\"col\":9",
    ] {
        assert!(o.contains(manh), "JSON thiếu {manh}: {o}");
    }

    let (c, o, _) = chay(&["lint", "--format", "sarif", &fp]);
    assert_eq!(c, 1, "{o}");
    for manh in [
        "\"version\":\"2.1.0\"",
        "\"ruleId\":\"L001\"",
        "\"level\":\"warning\"",
        "\"startLine\":2",
        "\"startColumn\":9",
    ] {
        assert!(o.contains(manh), "SARIF thiếu {manh}: {o}");
    }

    let (c, o, _) = chay(&["lint", "--allow", "L001", &fp]);
    assert_eq!(c, 0, "{o}");
    assert!(o.is_empty(), "sạch không in stdout: {o}");

    let (c, o, _) = chay(&["lint", "--deny", "unused-var", &fp]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("error[L001 unused-var]"), "{o}");

    let (c, o, _) = chay(&["lint", "--lang", "en", &fp]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("unused `let a` binding"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn lint_sach_va_loi_doc_dung_sai() {
    let d = thu_muc("clean-errors");
    let clean = d.join("ok.vis");
    std::fs::write(&clean, "fn main():\n    print(1)\n").unwrap();
    let fc = clean.to_string_lossy().to_string();

    let (c, o, e) = chay(&["lint", &fc]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.is_empty(), "{o}");

    let missing = d.join("khong-ton-tai.vis");
    let fm = missing.to_string_lossy().to_string();
    let (c, o, e) = chay(&["lint", &fm]);
    assert_eq!(c, 2, "{o}{e}");
    assert!(o.is_empty(), "lỗi đọc không in stdout: {o}");
    assert!(!e.is_empty());

    for args in [
        vec!["lint"],
        vec!["lint", "--co-la", &fc],
        vec!["lint", "--format", "xml", &fc],
        vec!["lint", "--allow", "L999", &fc],
        vec!["lint", "--deny", "khong-co", &fc],
        vec!["lint", "--lang", "xx", &fc],
    ] {
        let (c, o, e) = chay(&args);
        assert_eq!(c, 2, "{args:?}: stdout={o} stderr={e}");
        assert!(o.is_empty(), "{args:?} không in stdout: {o}");
        assert!(!e.is_empty(), "{args:?} thiếu thông điệp lỗi");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn lint_fix_trailing_whitespace() {
    let d = thu_muc("fix");
    let p = d.join("a.vis");
    std::fs::write(&p, "fn main():\n    let x = 1   \n    print(x)\n").unwrap();
    let fp = p.to_string_lossy().to_string();
    let (c, o, _) = chay(&["lint", &fp]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("trailing-whitespace"), "{o}");

    let (c, o, _) = chay(&["lint", "--fix", "--json", &fp]);
    assert_eq!(c, 2, "fix không đi với json: {o}");

    let (c, o, e) = chay(&["lint", "--fix", &fp]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.is_empty(), "sau fix sạch stdout: {o}");
    assert!(e.contains("đã sửa 1"), "{e}");
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "fn main():\n    let x = 1\n    print(x)\n"
    );
    let (c, o, _) = chay(&["lint", &fp]);
    assert_eq!(c, 0, "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn lint_doc_vis_toml_allow_deny_va_lang() {
    let d = thu_muc("config-allow");
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[lint]\nallow = [\"L004\"]\n",
    )
    .unwrap();
    std::fs::write(d.join("a.vis"), "fn main():\n    print(1)   \n").unwrap();
    let (c, o, e) = chay_trong(&d, &["lint", "a.vis"]);
    assert_eq!(c, 0, "{o}{e}");
    // CLI --deny thắng allow trong vis.toml.
    let (c, o, _) = chay_trong(&d, &["lint", "--deny", "L004", "a.vis"]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("error[L004 trailing-whitespace]"), "{o}");
    let _ = std::fs::remove_dir_all(&d);

    let d = thu_muc("config-deny");
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[lint]\ndeny = [\"L001\"]\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .unwrap();
    std::fs::write(d.join("a.vis"), "fn main():\n    let a = 1\n").unwrap();
    let (c, o, _) = chay_trong(&d, &["lint", "a.vis"]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("error[L001 unused-var]"), "{o}");
    assert!(o.contains("unused `let a` binding"), "{o}");
    // `--lang vi` thắng `[diagnostics].lang`.
    let (c, o, _) = chay_trong(&d, &["lint", "--lang", "vi", "a.vis"]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("không được dùng"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn lint_loi_cu_phap_exit_1_va_thu_muc_de_quy() {
    let d = thu_muc("syntax-dir");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("sub").join("ok.vis"), "fn main():\n    print(1)\n").unwrap();
    let (c, o, e) = chay(&["lint", &d.to_string_lossy()]);
    assert_eq!(c, 0, "{o}{e}");

    std::fs::write(d.join("bad.vis"), "let x =\n").unwrap();
    let (c, o, _) = chay(&["lint", &d.to_string_lossy()]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("bad.vis"), "{o}");
    assert!(o.contains("VS"), "{o}");
    assert!(o.contains("compile"), "{o}");
    let (c, o, _) = chay(&["lint", "--json", &d.to_string_lossy()]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("\"ok\":false"), "{o}");
    assert!(o.contains("\"code\":\"VS"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1431** — `vis lint --fix` sửa L001 unused-var thành `_tên` (cả `let`/`var`/destructuring)
/// rồi lint lại sạch; exit 0, stderr đếm số đã sửa.
#[test]
fn st1431_lint_fix_unused_var() {
    let d = thu_muc("fix-l001");
    let p = d.join("a.vis");
    std::fs::write(
        &p,
        "fn main():\n    let x = 1\n    var y = 2\n    let (u, v) = (3, 4)\n    print(9)\n",
    )
    .unwrap();
    let fp = p.to_string_lossy().to_string();
    let (c, o, _) = chay(&["lint", &fp]);
    assert_eq!(c, 1, "{o}");
    assert!(o.contains("unused-var"), "{o}");
    let (c, o, e) = chay(&["lint", "--fix", &fp]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.is_empty(), "sau fix phải sạch: {o}");
    assert!(e.contains("đã sửa 4"), "{e}");
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "fn main():\n    let _x = 1\n    var _y = 2\n    let (_u, _v) = (3, 4)\n    print(9)\n"
    );
    let (c, o, _) = chay(&["lint", &fp]);
    assert_eq!(c, 0, "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1455 (0.16-4B/VD-1048)** — `vis lint --fix` xoá dòng `use`/`from ... use` không dùng khi
/// câu đó là mục duy nhất và chiếm trọn một dòng; import nhiều mục/dùng chung dòng giữ nguyên.
#[test]
fn st1455_lint_fix_unused_import_don_dong() {
    let d = thu_muc("fix-l003");
    let p = d.join("a.vis");
    let src = "use std/io\n\nfn main():\n    print(\"ok\")\n";
    std::fs::write(&p, src).unwrap();
    let fp = p.to_string_lossy().to_string();
    let (c, o, e) = chay(&["lint", "--fix", &fp]);
    assert_eq!(c, 0, "fix phải sạch: out={o} err={e}");
    assert!(o.is_empty(), "stdout sạch: {o}");
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "\nfn main():\n    print(\"ok\")\n",
        "dòng use đơn bị xoá, giữ dòng trống"
    );

    // Nhiều mục trên cùng câu + import dùng chung dòng với mã: KHÔNG tự xoá.
    let p2 = d.join("b.vis");
    let src2 = "from std/str use upper, lower\nfn main():\n    print(str.lower(\"A\"))\n";
    std::fs::write(&p2, src2).unwrap();
    let fp2 = p2.to_string_lossy().to_string();
    let (c, o, e) = chay(&["lint", "--fix", &fp2]);
    assert_eq!(c, 1, "còn L003 nhiều mục: out={o} err={e}");
    assert!(o.contains("L003"), "{o}");
    assert_eq!(std::fs::read_to_string(&p2).unwrap(), src2);

    let p3 = d.join("c.vis");
    let src3 = "use std/io  # giữ chú thích\n\nfn main():\n    print(1)\n";
    std::fs::write(&p3, src3).unwrap();
    let fp3 = p3.to_string_lossy().to_string();
    let (c, o, _e) = chay(&["lint", "--fix", &fp3]);
    assert_eq!(c, 1, "còn chú thích trên dòng thì không xoá: {o}");
    assert!(o.contains("L003"), "{o}");
    assert_eq!(std::fs::read_to_string(&p3).unwrap(), src3);
    let _ = std::fs::remove_dir_all(&d);
}
