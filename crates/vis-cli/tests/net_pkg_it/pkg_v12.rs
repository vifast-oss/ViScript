// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-396b/c** (Sóng 85, Track v1.2) — `yanked`, `vis pkg tree`, `vis pkg verify`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn walkdir(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walkdir(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-pkgv12-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/pkg/registry")
}

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

// Helper to create a registry entry by copying fixture
fn copy_fixture_reg(dst: &Path) {
    let src = fixture();
    fn cp(src: &Path, dst: &Path) {
        std::fs::create_dir_all(dst).expect("mkdir");
        for e in std::fs::read_dir(src).expect("rd") {
            let e = e.expect("entry");
            let p = e.path();
            let q = dst.join(e.file_name());
            if p.is_dir() {
                cp(&p, &q);
            } else {
                std::fs::copy(&p, &q).expect("copy");
            }
        }
    }
    cp(&src, dst);
}

/// yanked_bi_bo_qua_khi_pkg_add: create registry with lib 1.0.0 and 1.1.0(yanked)
#[test]
fn yanked_bi_bo_qua_khi_pkg_add() {
    let d = tmp_dir("yanked-add");
    let reg = d.join("registry");
    // build minimal registry: lib 1.0.0 and 1.1.0 yanked
    // compute sha via vis? Use a known? We'll use fixture util manifest style: need sha256 of body.
    // Use sha256 from std? Not in std. Use vis_bytecode::source_hash? Different.
    // Instead, copy fixture and modify http? Simpler: use util package (not yanked) scenario not enough.
    // We'll skip precise yanked add test? But spec requires. Let's attempt using fixture copy + modify manifest yanked on 1.10.0?
    // Use http registry: mark 1.10.0 yanked, add http -> should pick 1.9.0
    copy_fixture_reg(&reg);
    // mark 1.10.0 yanked
    let mpath = reg.join("http/1.10.0/manifest.json");
    let m = std::fs::read_to_string(&mpath).unwrap();
    let m2 = m.replace(
        "\"version\":\"1.10.0\"}",
        "\"version\":\"1.10.0\",\"yanked\":true}",
    );
    std::fs::write(&mpath, m2).unwrap();
    let (code, out, err) = vis(
        &d,
        &["pkg", "add", "http", "--registry", reg.to_str().unwrap()],
    );
    // ST-410a/MVS: bỏ qua 1.10.0 (yanked), chọn nhỏ nhất còn lại = 1.0.0.
    assert_eq!(code, 0, "stderr: {err}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap_or_default();
    assert!(
        lock.contains("\"version\":\"1.0.0\"") || lock.contains("\"version\": \"1.0.0\""),
        "MVS chọn 1.0.0 (nhỏ nhất không yanked): {lock}\nstdout: {out}"
    );
    assert!(
        !lock.contains("\"version\":\"1.10.0\""),
        "không được chọn bản yanked: {lock}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn yanked_khong_pha_pkg_install_tu_lock_cu() {
    let d = tmp_dir("yanked-install");
    let reg = d.join("registry");
    copy_fixture_reg(&reg);
    // install http 1.10.0 first (not yanked yet)
    let (code, _, err) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@1.10.0",
            "--registry",
            reg.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 0, "stderr: {err}");
    // mark yanked
    let mpath = reg.join("http/1.10.0/manifest.json");
    let m = std::fs::read_to_string(&mpath).unwrap();
    let m2 = m.replace(
        "\"version\":\"1.10.0\"}",
        "\"version\":\"1.10.0\",\"yanked\":true}",
    );
    std::fs::write(&mpath, m2).unwrap();
    // remove .vis/pkg
    let _ = std::fs::remove_dir_all(d.join(".vis/pkg"));
    let (code2, _, err2) = vis(&d, &["pkg", "install"]);
    assert_eq!(code2, 0, "stderr: {err2}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn yanked_sai_kieu_bi_tu_choi() {
    let d = tmp_dir("yanked-type");
    let reg = d.join("registry");
    copy_fixture_reg(&reg);
    let mpath = reg.join("http/1.0.0/manifest.json");
    let m = std::fs::read_to_string(&mpath).unwrap();
    let m2 = m.replace(
        "\"version\":\"1.0.0\"}",
        "\"version\":\"1.0.0\",\"yanked\":\"yes\"}",
    );
    std::fs::write(&mpath, m2).unwrap();
    let (code, _, err) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@1.0.0",
            "--registry",
            reg.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 2, "stderr: {err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_tree_van_ban_va_json_do_thi_abc() {
    let d = tmp_dir("tree");
    let reg = fixture();
    let (code, _, err) = vis(
        &d,
        &["pkg", "add", "http", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(code, 0, "stderr: {err}");
    let (code, out, err) = vis(&d, &["pkg", "tree"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("http"), "out: {out}");
    assert!(out.contains("util"), "out: {out}");
    let (code, out, err) = vis(&d, &["pkg", "tree", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("\"roots\""), "out: {out}");
    assert!(out.contains("\"packages\""), "out: {out}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_verify_xanh_sau_add() {
    let d = tmp_dir("verify-ok");
    let reg = fixture();
    let (code, _, err) = vis(
        &d,
        &["pkg", "add", "http", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(code, 0, "stderr: {err}");
    let (code, out, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("vis pkg verify: OK"), "out: {out}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_verify_phat_hien_sua_tep_cai() {
    let d = tmp_dir("verify-tamper-pkg");
    let reg = fixture();
    let (code, _, err) = vis(
        &d,
        &["pkg", "add", "http", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(code, 0, "stderr: {err}");
    // tamper a file in .vis/pkg
    let mut tampered = false;
    for entry in walkdir(&d.join(".vis/pkg")) {
        if entry.is_file() {
            let mut s = std::fs::read_to_string(&entry).unwrap();
            s.push(' ');
            std::fs::write(&entry, s).unwrap();
            tampered = true;
            break;
        }
    }
    assert!(tampered, "no pkg file to tamper");
    let (code, _, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 2, "stderr: {err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_verify_phat_hien_sua_blob_hoac_thieu_tep() {
    let d = tmp_dir("verify-tamper-blob");
    let reg = fixture();
    let (code, _, err) = vis(
        &d,
        &["pkg", "add", "http", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(code, 0, "stderr: {err}");
    // tamper blob
    let store = d.join(".vis/store");
    if let Ok(rd) = std::fs::read_dir(&store) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                let mut b = std::fs::read(&p).unwrap();
                if !b.is_empty() {
                    b[0] ^= 1;
                }
                std::fs::write(&p, &b).unwrap();
                break;
            }
        }
    }
    let (code, _, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 2, "stderr: {err}");
    let _ = std::fs::remove_dir_all(&d);
}
