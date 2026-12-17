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
    let mut cmd = Command::new(visup_bin());
    cmd.env("VIS_HOME", home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .env_remove("VISUP_ALLOW_UNSIGNED")
        .args(args);
    let out = crate::run_cmd(&mut cmd).expect("chạy visup");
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
    assert!(o.contains("VIS_HOME="), "show thiếu VIS_HOME: {o}");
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

#[test]
fn a1_force_install_nguon_hong_giu_nguyen_toolchain_cu() {
    let home = tmp("a1-rollback");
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

    // Nguồn hỏng: không có binary vis
    let bad = home.join("src-bad");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("LICENSE-APACHE"), "a\n").unwrap();
    let (c, _o, _e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            bad.to_str().unwrap(),
            "--force",
        ],
    );
    assert_ne!(c, 0, "nguồn hỏng phải thất bại");

    // Toolchain cũ phải còn nguyên và verify pass
    let (c, o, e) = run_visup(&home, &["verify", "1.3.0"]);
    assert_eq!(c, 0, "toolchain cũ phải còn nguyên sau rollback: {e}\n{o}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn a3_sha256sums_chan_colon_va_phai_phu_vis_binary() {
    let home = tmp("a3-sha");
    let src = home.join("src-1.3.0");
    write_fake_release(&src, "1.3.0");
    let vis_name = if cfg!(windows) { "vis.exe" } else { "vis" };

    // SHA256SUMS có tên tệp chứa ':' => bị chặn
    let bad = home.join("src-colon");
    std::fs::create_dir_all(&bad).unwrap();
    crate::copy_exec(&src.join(vis_name), &bad.join(vis_name)).unwrap();
    std::fs::write(bad.join("SHA256SUMS"), "0".repeat(64) + "  C:foo\n").unwrap();
    let (c, _o, _e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.9",
            "--from-dir",
            bad.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "SHA256SUMS chứa ':' phải bị từ chối");

    // SHA256SUMS hợp lệ nhưng không phủ vis binary => từ chối
    let bad2 = home.join("src-nocover");
    std::fs::create_dir_all(&bad2).unwrap();
    crate::copy_exec(&src.join(vis_name), &bad2.join(vis_name)).unwrap();
    std::fs::write(bad2.join("LICENSE-MIT"), "mit\n").unwrap();
    let h = {
        use sha2::{Digest, Sha256};
        let b = std::fs::read(bad2.join("LICENSE-MIT")).unwrap();
        let mut hasher = Sha256::new();
        hasher.update(&b);
        let d = hasher.finalize();
        let mut s = String::new();
        for x in d {
            use std::fmt::Write;
            let _ = write!(s, "{x:02x}");
        }
        s
    };
    std::fs::write(bad2.join("SHA256SUMS"), format!("{h}  LICENSE-MIT\n")).unwrap();
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.8",
            "--from-dir",
            bad2.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "SHA256SUMS không phủ vis phải bị từ chối: {e}");

    // **ST-1264**: SHA256SUMS chỉ phủ bin/vis nhưng root vis được chọn => phải từ chối.
    let decoy = home.join("src-decoy");
    std::fs::create_dir_all(decoy.join("bin")).unwrap();
    std::fs::write(decoy.join(vis_name), b"fake-root-vis\n").unwrap();
    std::fs::write(decoy.join("bin").join(vis_name), b"fake-bin-vis\n").unwrap();
    let rel = format!("bin/{vis_name}");
    std::fs::write(decoy.join("SHA256SUMS"), make_sums(&decoy, &[&rel])).unwrap();
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.7",
            "--from-dir",
            decoy.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "decoy root vis phải bị từ chối: {e}");
    assert!(e.contains("không phủ binary vis"), "{e}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn st406c_list_json_parse_duoc_va_giu_text_mac_dinh() {
    let home = tmp("json-list");
    let src1 = home.join("src-1.3.0");
    let src2 = home.join("src-1.4.0");
    write_fake_release(&src1, "1.3.0");
    write_fake_release(&src2, "1.4.0");
    let (c, _, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src1.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install 1.3.0: {e}");
    let (c, _, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-dir",
            src2.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install 1.4.0: {e}");
    let (c, _, e) = run_visup(&home, &["default", "1.4.0"]);
    assert_eq!(c, 0, "default: {e}");

    // text mặc định giữ nguyên
    let (c, o, e) = run_visup(&home, &["list"]);
    assert_eq!(c, 0, "list text: {e}");
    assert!(o.contains("1.3.0") && o.contains("1.4.0"), "text list: {o}");
    assert!(o.contains("default"), "text list default: {o}");

    // --json parse được
    let (c, o, e) = run_visup(&home, &["list", "--json"]);
    assert_eq!(c, 0, "list json: {e}\n{o}");
    let j = vis_up::net::parse_json(o.trim()).expect("parse list json");
    let obj = j.as_obj().expect("list json obj");
    assert_eq!(obj.get("default").and_then(|v| v.as_str()), Some("1.4.0"));
    let tcs = obj.get("toolchains").expect("toolchains");
    let arr = match tcs {
        vis_up::net::JVal::Arr(a) => a,
        _ => panic!("toolchains not array"),
    };
    assert_eq!(arr.len(), 2);
    let has_130 = arr.iter().any(|it| {
        it.as_obj()
            .and_then(|o| o.get("spec"))
            .and_then(|v| v.as_str())
            == Some("1.3.0")
    });
    let has_140 = arr.iter().any(|it| {
        it.as_obj()
            .and_then(|o| o.get("spec"))
            .and_then(|v| v.as_str())
            == Some("1.4.0")
    });
    assert!(has_130 && has_140, "thiếu spec: {o}");

    // toolchain list --json cũng hoạt động
    let (c, o2, e) = run_visup(&home, &["toolchain", "list", "--json"]);
    assert_eq!(c, 0, "toolchain list json: {e}");
    let j2 = vis_up::net::parse_json(o2.trim()).expect("parse toolchain list json");
    assert!(j2.as_obj().is_some());
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn st406c_show_json_parse_duoc_va_giu_text_mac_dinh() {
    let home = tmp("json-show");
    let src = home.join("src-1.4.0");
    write_fake_release(&src, "1.4.0");
    let (c, _, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install: {e}");
    let (c, _, e) = run_visup(&home, &["default", "1.4.0"]);
    assert_eq!(c, 0, "default: {e}");

    let (c, o, e) = run_visup(&home, &["show"]);
    assert_eq!(c, 0, "show text: {e}");
    assert!(o.contains("VIS_HOME="), "show text home: {o}");
    assert!(
        o.contains("default_toolchain=1.4.0"),
        "show text default: {o}"
    );

    let (c, o, e) = run_visup(&home, &["show", "--json"]);
    assert_eq!(c, 0, "show json: {e}\n{o}");
    let j = vis_up::net::parse_json(o.trim()).expect("parse show json");
    let obj = j.as_obj().expect("show json obj");
    assert_eq!(
        obj.get("default_toolchain").and_then(|v| v.as_str()),
        Some("1.4.0")
    );
    assert!(obj.get("vis_home").and_then(|v| v.as_str()).is_some());
    let inst = obj
        .get("installed_toolchains")
        .expect("installed_toolchains");
    let arr = match inst {
        vis_up::net::JVal::Arr(a) => a,
        _ => panic!("installed_toolchains not array"),
    };
    assert!(!arr.is_empty());
    let active = obj.get("active").expect("active");
    let aobj = active.as_obj().expect("active obj");
    assert_eq!(aobj.get("spec").and_then(|v| v.as_str()), Some("1.4.0"));
    assert!(aobj.get("vis_bin").and_then(|v| v.as_str()).is_some());
    let _ = std::fs::remove_dir_all(&home);
}

#[cfg(unix)]
#[test]
fn st1085_show_cat_dong_version_qua_tran() {
    use std::os::unix::fs::PermissionsExt;
    let home = tmp("show-big-version");
    let src = home.join("src-1.4.0");
    write_fake_release(&src, "1.4.0");
    let (c, _, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install: {e}");
    let (c, _, e) = run_visup(&home, &["default", "1.4.0"]);
    assert_eq!(c, 0, "default: {e}");
    let (_, o0, e0) = run_visup(&home, &["show"]);
    assert!(
        e0.is_empty() || o0.contains("active_vis="),
        "{o0}
{e0}"
    );
    let vis = o0
        .lines()
        .find_map(|l| l.strip_prefix("active_vis="))
        .expect("show phải in active_vis")
        .to_string();
    let script = "#!/bin/sh\ni=0\nwhile [ $i -lt 1024 ]; do printf '%01024d' 0; i=$((i+1)); done\n";
    std::fs::write(&vis, script).unwrap();
    std::fs::set_permissions(&vis, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (c, o, e) = run_visup(&home, &["show"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("active_vis_version="), "còn in version: {o}");
    assert!(
        o.len() < 64 * 1024,
        "show không được xả output khổng lồ: {}",
        o.len()
    );
    let _ = std::fs::remove_dir_all(&home);
}
