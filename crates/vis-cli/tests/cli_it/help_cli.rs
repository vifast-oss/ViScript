// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 179 (VD-576)** — `--help`/`-h`/`help` ra **stdout**, exit **0** mọi lệnh;
//! help `vis run` nêu đúng mặc định bật siết; đối số chương trình sau `--` không bị nuốt.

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
fn help_run_doc_test_bundle_co_du_co_moi() {
    let (_, o_run, _) = chay(&["run", "--help"]);
    assert!(o_run.contains("-e <mã>"), "run --help thiếu -e: {o_run}");
    assert!(
        o_run.contains("--no-extern"),
        "run --help thiếu --no-extern: {o_run}"
    );
    let (_, o_doc, _) = chay(&["doc", "--help"]);
    assert!(
        o_doc.contains("--module <tên>"),
        "doc --help thiếu --module: {o_doc}"
    );
    let (_, o_test, _) = chay(&["test", "--help"]);
    assert!(
        o_test.contains("--cap <spec>"),
        "test --help thiếu --cap: {o_test}"
    );
    let (_, o_fmt, _) = chay(&["fmt", "--help"]);
    assert!(
        !o_fmt.contains("vis pkg add|install"),
        "fmt --help còn đuôi lạc: {o_fmt}"
    );
    let (_, o_bun, _) = chay(&["bundle", "--help"]);
    assert!(
        o_bun.contains("-o|--out"),
        "bundle --help thiếu --out: {o_bun}"
    );
    let (_, o_all, _) = chay(&["--help"]);
    assert!(
        o_all.contains("-p/--package <tên>") && o_all.contains("--offline"),
        "help tổng thiếu cờ workspace: {o_all}"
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
        o.contains("vis check [--syntax] [--no-extern] [--json [--with-help]]"),
        "help tổng check thiếu --with-help: {o}"
    );
    assert!(
        o.contains("vis check --stdin [--syntax] [--no-extern] [--json [--with-help]]"),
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
        o2.contains("vis pkg pack [-o|--out <tệp>] [--dry-run] [--sign-key <tệp>]"),
        "help pkg thiếu pack --dry-run/--out/--sign-key: {o2}"
    );
    assert!(
        o2.contains("vis pkg verify [--require-sig|--allow-unsigned-local] [--registry-key <tệp>]"),
        "help pkg thiếu verify flags: {o2}"
    );
    assert!(
        o2.contains("vis pkg outdated [--json]"),
        "help pkg thiếu outdated --json: {o2}"
    );
    assert!(
        o2.contains("vis pkg lock [--dry-run] [--registry <dir|url>]"),
        "help pkg thiếu lock --dry-run/--registry: {o2}"
    );
    assert!(
        o2.contains("vis sync [--locked|--frozen|--offline] [--verify-store|--dry-run]"),
        "help thiếu sync flags: {o2}"
    );
    assert!(
        !o2.contains("vis pkg sync"),
        "vis pkg sync đã gỡ ở 0.8, không được quảng bá: {o2}"
    );
    assert!(
        o2.contains("vis pkg gc [--dry-run] [--root <dir>]"),
        "help pkg thiếu gc --dry-run/--root: {o2}"
    );
}

#[test]
fn help_moi_lenh_con_in_help_rieng_stdout_rc0() {
    for cmd in [
        "doc",
        "watch",
        "cache",
        "repl",
        "plugin",
        "lsp",
        "doctor",
        "version",
        "new",
        "init",
        "completion",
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

#[test]
fn completion_ba_shell_va_loi_dung() {
    for (shell, marker) in [
        ("bash", "_vis_completion"),
        ("zsh", "#compdef vis"),
        ("fish", "complete -c vis"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let (c, o, e) = chay(&["completion", shell]);
        assert_eq!(c, 0, "{shell}: {e}");
        assert!(o.contains(marker), "thiếu marker {marker}: {o}");
        assert!(o.contains("pkg"), "thiếu lệnh pkg: {o}");
        assert!(o.contains("reporter"), "thiếu test --reporter: {o}");
        assert!(o.contains("dry-run"), "thiếu add/remove --dry-run: {o}");
        if shell == "powershell" {
            // **ST-1252**: không lặp lệnh cấp 1, phân biệt `vis <TAB>` với `vis run <TAB>`,
            // và lọc tiền tố không diễn giải ký tự wildcard.
            assert!(
                o.contains("$wordToComplete = [string]$wordToComplete"),
                "powershell thiếu chuẩn hoá wordToComplete: {o}"
            );
            assert!(
                o.contains("$first = $words.Count -le 1 -or ($words.Count -eq 2 -and $wordToComplete -ne '')"),
                "powershell thiếu điều kiện first: {o}"
            );
            assert!(
                o.contains(
                    "StartsWith($wordToComplete, [System.StringComparison]::OrdinalIgnoreCase)"
                ),
                "powershell lọc wildcard: {o}"
            );
            assert!(
                !o.contains("+ $commands"),
                "powershell còn lặp danh sách lệnh: {o}"
            );
            assert!(
                o.contains(
                    "$words.Count -le 2 -or ($words.Count -eq 3 -and $wordToComplete -ne '')"
                ),
                "powershell thiếu điều kiện pkg: {o}"
            );
            assert!(
                o.contains("$afterDashDash") && o.contains("if ($afterDashDash) { @() }"),
                "powershell thiếu chặn sau --: {o}"
            );
        }
    }
    for args in [
        vec!["completion"],
        vec!["completion", "cmd"],
        vec!["completion", "bash", "extra"],
        vec!["completion", "--bad"],
    ] {
        let (c, o, e) = chay(&args);
        assert_eq!(c, 2, "{args:?}: stdout={o} stderr={e}");
        assert!(o.is_empty(), "lỗi dùng không in stdout: {args:?}: {o}");
        assert!(!e.is_empty(), "thiếu thông điệp lỗi: {args:?}");
    }
    let (_, o_all, _) = chay(&["--help"]);
    assert!(
        o_all.contains("vis completion <bash|zsh|fish|powershell>"),
        "help tổng thiếu completion: {o_all}"
    );
}

/// **ST-1186** — `vis fix [--dry-run] <tệp>` = alias `vis check --fix`; help riêng, usage tổng,
/// dry-run rồi áp sửa thật.
#[test]
fn fix_alias_check_fix_va_help() {
    let (c, o, e) = chay(&["fix", "--help"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("dùng: vis fix"), "{o}");
    let (_, o_all, _) = chay(&["--help"]);
    assert!(o_all.contains("vis fix [--dry-run]"), "{o_all}");
    let d = std::env::temp_dir().join(format!("vis-fix-alias-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.vis");
    std::fs::write(
        &f,
        "fn main():\n    let s = [1, 2, 3].to_set()\n    print(s.contains(1))\n",
    )
    .unwrap();
    let fp = f.to_string_lossy().to_string();
    let (c, o, e) = chay(&["fix", "--dry-run", &fp]);
    assert_eq!(c, 1, "dry-run còn gợi ý ⇒ exit 1: {o}{e}");
    assert!(e.contains("1 gợi ý sẽ sửa"), "{e}");
    assert!(std::fs::read_to_string(&f).unwrap().contains("contains"));
    let (c, o, e) = chay(&["fix", &fp]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("ok 1"), "{o}");
    assert!(std::fs::read_to_string(&f).unwrap().contains("s.has(1)"));
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1188 (VD-927 0.8-E #8)** — gỡ entry-point trùng: `vis install` và
/// `vis pkg add/remove/install/sync/update` phải báo lỗi rõ exit 2, không thực thi.
#[test]
fn entry_point_trung_da_go_o_08() {
    for args in [
        vec!["install"],
        vec!["pkg", "add", "x"],
        vec!["pkg", "remove", "x"],
        vec!["pkg", "sync"],
        vec!["pkg", "update"],
        vec!["pkg", "install"],
    ] {
        let (c, _o, e) = chay(&args);
        assert_eq!(c, 2, "{args:?}: {e}");
        assert!(!e.is_empty(), "{args:?}: cần thông điệp lỗi");
        if args[0] == "pkg" {
            assert!(e.contains("đã gỡ") || e.contains("cờ lạ"), "{args:?}: {e}");
            if args.get(1) == Some(&"install") {
                assert!(e.contains("dùng `vis sync`"), "{args:?}: {e}");
            }
        } else {
            assert!(e.contains("dùng `vis sync`"), "{args:?}: {e}");
        }
    }
    let (c, o, e) = chay(&["pkg", "lock", "--help"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("vis pkg lock"), "{o}");
}

/// **ST-1245** — `vis plugin --lang`: lỗi nạp dịch qua câu sổ mã; Vi mặc định nguyên văn.
#[test]
fn st1245_plugin_lang_dich_loi() {
    let (c, _o, e) = chay(&["plugin", "check", "/nonexistent/khong-co.wasm"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("không đọc được plugin"), "Vi mặc định: {e}");
    let (c, _o, e) = chay(&[
        "plugin",
        "check",
        "--lang",
        "en",
        "/nonexistent/khong-co.wasm",
    ]);
    assert_eq!(c, 2, "{e}");
    assert!(!e.contains("không đọc được"), "en còn Việt: {e}");
    assert!(e.contains("VS0501"), "{e}");
    let (c, _o, e) = chay(&[
        "plugin",
        "check",
        "--lang",
        "xx",
        "/nonexistent/khong-co.wasm",
    ]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("--lang"), "{e}");
}
