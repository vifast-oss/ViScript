// SPDX-License-Identifier: MIT OR Apache-2.0
//! E2E store + CLI cho `visup` (Pha 1).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn visup_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_visup"))
}

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("visup-it-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmpdir");
    d
}

fn run_visup(home: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(visup_bin())
        .env("VISUP_HOME", home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .args(args)
        .output()
        .expect("chạy visup");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn write_fake_release(dir: &Path, ver: &str) {
    std::fs::create_dir_all(dir).expect("mkdir");
    let vis_name = if cfg!(windows) { "vis.exe" } else { "vis" };
    // Binary giả (không cần chạy) — đủ cho install/verify/list
    let content = format!("fake-vis-{ver}\n");
    std::fs::write(dir.join(vis_name), content.as_bytes()).expect("write vis");
    std::fs::write(dir.join("LICENSE-APACHE"), "apache\n").expect("lic a");
    std::fs::write(dir.join("LICENSE-MIT"), "mit\n").expect("lic m");
    // SHA256SUMS
    let sums = make_sums(dir, &[vis_name, "LICENSE-APACHE", "LICENSE-MIT"]);
    std::fs::write(dir.join("SHA256SUMS"), sums).expect("sums");
}

fn sha256_hex(p: &Path) -> String {
    use sha2::{Digest, Sha256};
    let b = std::fs::read(p).expect("read");
    let mut h = Sha256::new();
    h.update(&b);
    let d = h.finalize();
    let mut s = String::new();
    for x in d {
        use std::fmt::Write;
        let _ = write!(s, "{x:02x}");
    }
    s
}

fn make_sums(dir: &Path, names: &[&str]) -> String {
    let mut out = String::new();
    for n in names {
        let h = sha256_hex(&dir.join(n));
        out.push_str(&format!("{h}  {n}\n"));
    }
    out
}

#[test]
fn cai_hai_ban_list_default_show_which_verify() {
    let home = tmp("store1");
    let src1 = home.join("src-1.3.0");
    let src2 = home.join("src-1.4.0");
    write_fake_release(&src1, "1.3.0");
    write_fake_release(&src2, "1.4.0");

    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src1.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install 1.3.0: {e}\n{o}");
    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-dir",
            src2.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install 1.4.0: {e}\n{o}");

    let (c, o, e) = run_visup(&home, &["list"]);
    assert_eq!(c, 0, "list: {e}");
    assert!(o.contains("1.3.0"), "list thiếu 1.3.0: {o}");
    assert!(o.contains("1.4.0"), "list thiếu 1.4.0: {o}");
    assert!(o.contains("default"), "list thiếu default: {o}");

    let (c, o, e) = run_visup(&home, &["default", "1.4.0"]);
    assert_eq!(c, 0, "default: {e}\n{o}");

    let (c, o, e) = run_visup(&home, &["show"]);
    assert_eq!(c, 0, "show: {e}");
    assert!(o.contains("VISUP_HOME="), "show thiếu VISUP_HOME: {o}");
    assert!(o.contains("default_toolchain=1.4.0"), "show default: {o}");

    let (c, o, e) = run_visup(&home, &["which", "vis"]);
    assert_eq!(c, 0, "which: {e}\n{o}");
    assert!(o.contains("1.4.0"), "which phải trỏ 1.4.0: {o}");

    let (c, o, e) = run_visup(&home, &["verify"]);
    assert_eq!(c, 0, "verify all: {e}\n{o}");
    assert!(o.contains("ok - 1.3.0"), "verify 1.3.0: {o}");
    assert!(o.contains("ok - 1.4.0"), "verify 1.4.0: {o}");

    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn verify_bat_loi_khi_tamper_va_install_tu_choi_nguon_hong() {
    let home = tmp("store2");
    let src = home.join("src-1.3.0");
    write_fake_release(&src, "1.3.0");
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install: {e}");

    // Tamper binary đã cài
    let target = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "x86_64-unknown-linux-gnu"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "aarch64-unknown-linux-gnu"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "aarch64-apple-darwin"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "x86_64-apple-darwin"
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        "aarch64-pc-windows-msvc"
    } else {
        "unknown-unknown-unknown"
    };
    let vis_name = if cfg!(windows) { "vis.exe" } else { "vis" };
    let vis_installed = home
        .join("toolchains")
        .join(format!("1.3.0-{target}"))
        .join("bin")
        .join(vis_name);
    let mut b = std::fs::read(&vis_installed).expect("read installed");
    b[0] ^= 0x01;
    std::fs::write(&vis_installed, &b).expect("tamper");

    let (c, _o, e) = run_visup(&home, &["verify", "1.3.0"]);
    assert_ne!(c, 0, "verify phải bắt lỗi tamper: {e}");

    // Tamper nguồn có SHA256SUMS => install từ chối, không để lại rác
    let src_bad = home.join("src-bad");
    write_fake_release(&src_bad, "9.9.9");
    let vis_src = src_bad.join(vis_name);
    let mut sb = std::fs::read(&vis_src).unwrap();
    sb[0] ^= 0x02;
    std::fs::write(&vis_src, &sb).unwrap();
    let tc_before: Vec<_> = std::fs::read_dir(home.join("toolchains"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.9",
            "--from-dir",
            src_bad.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "install nguồn hỏng phải từ chối: {e}");
    let tc_after: Vec<_> = std::fs::read_dir(home.join("toolchains"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(
        tc_before, tc_after,
        "không được để lại rác trong toolchains"
    );

    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn uninstall_chan_default_khong_force_va_force_go_sach() {
    let home = tmp("store3");
    let src = home.join("src-1.3.0");
    write_fake_release(&src, "1.3.0");
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install: {e}");

    // 1.3.0 là default (tự đặt khi chưa có)
    let (c, _o, e) = run_visup(&home, &["toolchain", "uninstall", "1.3.0"]);
    assert_ne!(c, 0, "gỡ default không force phải bị chặn: {e}");
    assert!(e.contains("default"), "thông báo phải nhắc default: {e}");

    let (c, o, e) = run_visup(&home, &["toolchain", "uninstall", "1.3.0", "--force"]);
    assert_eq!(c, 0, "gỡ force: {e}\n{o}");
    let (c, o, _e) = run_visup(&home, &["list"]);
    assert_eq!(c, 0);
    assert!(!o.contains("1.3.0"), "phải gỡ sạch: {o}");

    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn chan_spec_doc_hai() {
    let home = tmp("store4");
    for bad in ["../evil", "a/b", "a\\b", "", ".."] {
        let (c, _o, _e) = run_visup(
            &home,
            &["toolchain", "install", bad, "--from-dir", "/tmp/no"],
        );
        assert_eq!(c, 2, "spec `{bad}` phải bị chặn với exit 2");
    }
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn install_force_cai_lai() {
    let home = tmp("store5");
    let src = home.join("src-1.3.0");
    write_fake_release(&src, "1.3.0");
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install: {e}");
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "cài lại không force phải lỗi: {e}");
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src.to_str().unwrap(),
            "--force",
        ],
    );
    assert_eq!(c, 0, "cài lại force: {e}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn shim_sync_va_version_help() {
    let home = tmp("store6");
    let (c, o, _e) = run_visup(&home, &["--version"]);
    assert_eq!(c, 0);
    assert!(o.contains("visup"), "version: {o}");
    let (c, _o, e) = run_visup(&home, &["--help"]);
    assert_eq!(c, 0);
    assert!(
        e.contains("toolchain install") || e.contains("visup"),
        "help: {e}"
    );
    let (c, o, e) = run_visup(&home, &["shim", "sync"]);
    assert_eq!(c, 0, "shim sync: {e}\n{o}");
    let vis_name = if cfg!(windows) { "vis.exe" } else { "vis" };
    assert!(
        home.join("bin").join(vis_name).exists(),
        "shim phải tồn tại"
    );
    let _ = std::fs::remove_dir_all(&home);
}
