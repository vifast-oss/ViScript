// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 179 (VD-576)** — `--help`/`-h`/`help` ra **stdout**, exit **0** mọi lệnh;
//! help `vis run` nêu đúng mặc định bật siết; đối số chương trình sau `--` không bị nuốt.

use std::process::Command;

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn help_cap_ra_stdout_exit_0() {
    for args in [
        &["--help"][..],
        &["-h"][..],
        &["help"][..],
        &["fmt", "--help"][..],
        &["check", "-h"][..],
        &["test", "--help"][..],
        &["explain", "--help"][..],
    ] {
        let (c, o, _e) = chay(args);
        assert_eq!(c, 0, "{args:?} phải exit 0");
        assert!(!o.is_empty(), "{args:?} phải in trợ giúp ra stdout");
    }
    let (_c, o, _e) = chay(&["--help"]);
    assert!(o.contains("dùng: vis"), "usage tổng: {o}");
    let (_c, o, _e) = chay(&["fmt", "--help"]);
    assert!(o.contains("vis fmt"), "usage fmt: {o}");
}

#[test]
fn help_run_noi_dung_mac_dinh_bat_siet() {
    let (c, o, _e) = chay(&["run", "--help"]);
    assert_eq!(c, 0);
    assert!(
        o.contains("mặc định: bật siết"),
        "phải nêu mặc định thật: {o}"
    );
    assert!(
        !o.contains("mặc định: không siết"),
        "không được giữ văn bản cũ sai lệch: {o}"
    );
}

#[test]
fn doi_so_chuong_trinh_sau_gach_gach_khong_bi_nuot() {
    // `-- --help` sau tên tệp là đối số của chương trình, không phải trợ giúp của vis:
    // vis phải báo thiếu tệp/không đọc được như cũ, không in usage tổng exit 0.
    let (c, o, _e) = chay(&["run", "khong-ton-tai.vis", "--", "--help"]);
    assert_ne!(c, 0, "vẫn lỗi tệp như cũ");
    assert!(
        !o.contains("dùng: vis --version"),
        "không được nuốt thành trợ giúp tổng: {o}"
    );
}

#[test]
fn help_pkg_subcmd_ra_stdout_rc0() {
    for args in [
        &["pkg", "--help"][..],
        &["pkg", "list", "--help"][..],
        &["pkg", "lock", "--help"][..],
        &["pkg", "pack", "-h"][..],
        &["add", "x", "--help"][..],
        &["sync", "--help"][..],
        &["--help", "pkg"][..],
        &["help", "sync"][..],
    ] {
        let (c, o, _e) = chay(args);
        assert_eq!(c, 0, "{args:?} phải exit 0");
        assert!(
            o.contains("vis pkg") && o.contains("publish"),
            "{args:?} phải in text pkg đầy đủ: {o}"
        );
    }
}

#[test]
fn help_pkg_sau_dash_dash_khong_bi_nuot() {
    let (c, o, _e) = chay(&["pkg", "list", "--", "--help"]);
    assert_eq!(c, 2, "qua `--` phải rơi xuống parser pkg như cũ: {o}");
    assert!(!o.contains("vis pkg"), "không được in trợ giúp: {o}");
}

#[test]
fn help_tong_va_pkg_du_option_thuc() {
    let (c, o, _e) = chay(&["--help"]);
    assert_eq!(c, 0);
    assert!(
        o.contains("vis add|remove|sync|update"),
        "help tổng phải nêu lệnh cấp 1 add/remove/sync/update: {o}"
    );
    assert!(
        o.contains("vis check [--syntax] [--no-extern] [--json] [--with-help]"),
        "help tổng check thiếu --with-help: {o}"
    );
    assert!(
        o.contains("vis check --stdin [--syntax] [--no-extern] [--json] [--with-help]"),
        "help tổng check --stdin thiếu --with-help: {o}"
    );
    let (c2, o2, _e2) = chay(&["pkg", "--help"]);
    assert_eq!(c2, 0);
    assert_eq!(
        o2.matches("vis pkg list|tree").count(),
        1,
        "help pkg không được lặp list/tree: {o2}"
    );
    assert!(
        o2.contains("vis pkg pack [-o <tệp>] [--dry-run]"),
        "help pkg thiếu pack --dry-run: {o2}"
    );
    assert!(
        o2.contains("vis pkg gc [--dry-run] [--root <dir>]"),
        "help pkg thiếu gc --dry-run/--root: {o2}"
    );
}

#[test]
fn help_moi_lenh_con_in_help_rieng_stdout_rc0() {
    for cmd in [
        "doc", "watch", "cache", "repl", "plugin", "lsp", "doctor", "version", "new", "init",
    ] {
        let canh = format!("dùng: vis {cmd}");
        for args in [vec![cmd, "--help"], vec!["--help", cmd], vec!["help", cmd]] {
            let (c, o, e) = chay(&args);
            assert_eq!(c, 0, "{args:?}: stderr={e}");
            assert!(
                o.contains(&canh),
                "{args:?} phải in help riêng `{canh}`: {o}"
            );
            assert!(
                !e.contains("dùng: vis"),
                "{args:?}: help phải ra stdout không phải stderr: {e}"
            );
        }
    }
}
