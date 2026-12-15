// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — `vis pkg gc`: dọn gói không còn `vis.lock` nào tham chiếu trong
//! `$VIS_HOME/store/pkg` + `store/tmp`; `--dry-run`, idempotent; thiếu lock thì từ chối.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-gc-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(d.join(".vis_home_root"), "").expect("marker");
    d
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/pkg/registry")
}

fn vis_home(cwd: &Path) -> PathBuf {
    let c = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    for a in c.ancestors() {
        if a.join(".vis_home_root").is_file() {
            return a.join(".vis-home");
        }
    }
    c.join(".vis-home")
}

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .env("VIS_HOME", vis_home(cwd))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn doc(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn du_an(d: &Path) {
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
}

fn them_util(d: &Path) {
    let fx = fixture();
    let (c, _o, e) = vis(d, &["add", "util", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
}

fn so_muc(dir: &Path) -> usize {
    std::fs::read_dir(dir).map(|r| r.count()).unwrap_or(0)
}

#[test]
fn gc_don_goi_mo_coi_giu_goi_dang_dung() {
    let d = tmp_dir("gc");
    du_an(&d);
    them_util(&d);
    let store = vis_home(&d).join("store/pkg");
    assert_eq!(so_muc(&store), 1, "phải có 1 gói util");
    let util_dir = std::fs::read_dir(&store)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    // gói mồ côi + tmp rác
    std::fs::create_dir_all(store.join("rac@9.9.9-0000000000000000")).unwrap();
    let tmp = vis_home(&d).join("store/tmp");
    std::fs::create_dir_all(tmp.join("rac-tmp")).unwrap();
    let lock = doc(&d.join("vis.lock"));
    let (c, o, e) = vis(&d, &["pkg", "gc", "--dry-run"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("sẽ xoá rac@9.9.9-0000000000000000"), "{o}");
    assert!(
        store.join("rac@9.9.9-0000000000000000").is_dir(),
        "dry-run không xoá"
    );
    assert!(tmp.join("rac-tmp").is_dir(), "dry-run không xoá tmp");
    let (c, o, e) = vis(&d, &["pkg", "gc"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã xoá rac@9.9.9-0000000000000000"), "{o}");
    assert!(!store.join("rac@9.9.9-0000000000000000").exists());
    assert!(!tmp.join("rac-tmp").exists());
    assert!(util_dir.is_dir(), "giữ gói đang dùng");
    assert_eq!(doc(&d.join("vis.lock")), lock, "gc không sửa lock");
    assert!(!d.join(".vis").exists(), "không tạo .vis trong dự án");
    let (c, o, e) = vis(&d, &["pkg", "gc"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("0 gói"), "idempotent: {o}");
    let (c, o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("OK"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn gc_thieu_lock_tu_choi_khong_xoa_mu() {
    let d = tmp_dir("gc-khong-lock");
    let store = vis_home(&d).join("store/pkg");
    std::fs::create_dir_all(store.join("giu@0.1.0-0000000000000000")).unwrap();
    let (c, _o, e) = vis(&d, &["pkg", "gc"]);
    assert_eq!(c, 2, "stderr: {e}");
    assert!(e.contains("vis.lock"), "{e}");
    assert!(
        store.join("giu@0.1.0-0000000000000000").is_dir(),
        "không được xoá"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn migrate_da_go_va_lock_giu_nguyen() {
    let d = tmp_dir("migrate");
    du_an(&d);
    them_util(&d);
    let lock = doc(&d.join("vis.lock"));
    let (c, _o, e) = vis(&d, &["pkg", "migrate"]);
    assert_eq!(c, 2, "stderr: {e}");
    assert!(e.contains("đã gỡ"), "{e}");
    assert_eq!(doc(&d.join("vis.lock")), lock);
    let _ = std::fs::remove_dir_all(&d);
}

#[cfg(unix)]
#[test]
fn st1119_gc_tu_choi_lock_khong_phai_tep_thuong_thay_vi_bo_qua() {
    let d = tmp_dir("gc-fifo-lock");
    let r1 = d.join("r1");
    let r2 = d.join("r2");
    std::fs::create_dir_all(&r1).unwrap();
    du_an(&r1);
    them_util(&r1);
    std::fs::create_dir_all(&r2).unwrap();
    du_an(&r2);
    let fifo = r2.join("vis.lock");
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("mkfifo")
        .success());
    let store = vis_home(&d).join("store/pkg");
    let rac = store.join("mo-coi@1.0.0-0000000000000000");
    std::fs::create_dir_all(&rac).unwrap();
    let (c, o, e) = vis(
        &r1,
        &[
            "pkg",
            "gc",
            "--dry-run",
            "--root",
            r1.to_str().unwrap(),
            "--root",
            r2.to_str().unwrap(),
        ],
    );
    assert_eq!(
        c, 2,
        "FIFO vis.lock phải làm gc fail-closed: out={o} err={e}"
    );
    assert!(e.contains("tệp thường"), "phải nêu lý do tệp thường: {e}");
    assert!(!o.contains("sẽ xoá mo-coi@"), "không được dọn mù: {o}");
    assert!(rac.is_dir());
    let _ = std::fs::remove_dir_all(&d);
}
