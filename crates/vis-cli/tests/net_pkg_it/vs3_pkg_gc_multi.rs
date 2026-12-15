// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — `vis pkg gc --root` nhiều dự án dùng chung Global Store:
//! hợp tham chiếu mọi lock, giữ gói chia sẻ, không theo symlink, từ chối khi không có lock.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-gc-multi-{tag}-{}-{}", std::process::id(), n));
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

fn them_util(ws: &Path) {
    du_an(ws);
    let fx = fixture();
    let (c, _o, e) = vis(ws, &["add", "util", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "add util tại {}: {e}", ws.display());
}

#[test]
fn gc_nhieu_root_giu_goi_chia_se_va_don_mo_coi() {
    let root = tmp_dir("root");
    let a = root.join("a");
    let b = root.join("b");
    them_util(&a);
    them_util(&b);
    let store = vis_home(&root).join("store/pkg");
    let util: Vec<PathBuf> = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    assert_eq!(
        util.len(),
        1,
        "hai dự án chia sẻ đúng 1 thư mục kho: {util:?}"
    );
    std::fs::create_dir_all(store.join("mo-coi@0.1.0-0000000000000000")).unwrap();
    let lock_a = std::fs::read_to_string(a.join("vis.lock")).unwrap();
    let lock_b = std::fs::read_to_string(b.join("vis.lock")).unwrap();
    let (c, o, e) = vis(
        &root,
        &["pkg", "gc", "--root", "a", "--root", "b", "--dry-run"],
    );
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("sẽ xoá mo-coi@"), "{o}");
    assert!(store.join("mo-coi@0.1.0-0000000000000000").is_dir());
    let (c, o, e) = vis(&root, &["pkg", "gc", "--root", "a", "--root", "b"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã xoá mo-coi@"), "{o}");
    assert!(!store.join("mo-coi@0.1.0-0000000000000000").exists());
    assert!(util[0].is_dir(), "gói chia sẻ phải còn");
    assert_eq!(std::fs::read_to_string(a.join("vis.lock")).unwrap(), lock_a);
    assert_eq!(std::fs::read_to_string(b.join("vis.lock")).unwrap(), lock_b);
    let (c, o, e) = vis(&root, &["pkg", "gc", "--root", "a", "--root", "b"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("0 gói"), "{o}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gc_lap_root_long_nhau_va_khong_tao_vis() {
    let root = tmp_dir("lap");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    std::fs::create_dir_all(store.join("rac@0.1.0-0000000000000000")).unwrap();
    let (c, o, e) = vis(
        &root,
        &["pkg", "gc", "--root", ".", "--root", "a", "--root", "a"],
    );
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã xoá rac@"), "{o}");
    assert!(!store.join("rac@0.1.0-0000000000000000").exists());
    assert!(!a.join(".vis").exists(), "không tạo .vis trong dự án");
    assert!(!root.join(".vis").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gc_nhieu_root_tu_choi_khi_khong_root_nao_co_lock() {
    let root = tmp_dir("khong-lock");
    let a = root.join("a");
    std::fs::create_dir_all(&a).unwrap();
    let store = vis_home(&root).join("store/pkg");
    std::fs::create_dir_all(store.join("giu@0.1.0-0000000000000000")).unwrap();
    let (c, _o, e) = vis(&root, &["pkg", "gc", "--root", "a", "--root", "."]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("vis.lock"), "{e}");
    assert!(store.join("giu@0.1.0-0000000000000000").is_dir());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn gc_khong_theo_symlink_va_khong_xoa_ngoai_store() {
    let root = tmp_dir("symlink");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    let ngoai = root.join("ngoai");
    std::fs::create_dir_all(&ngoai).unwrap();
    std::fs::write(ngoai.join("giu.txt"), "khong-xoa").unwrap();
    let link = store.join("link@0.1.0-0000000000000000");
    std::os::unix::fs::symlink(&ngoai, &link).unwrap();
    let (c, _o, e) = vis(&root, &["pkg", "gc", "--root", "a"]);
    assert_eq!(c, 0, "{e}");
    assert!(!link
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false));
    assert!(
        ngoai.join("giu.txt").is_file(),
        "không được xoá nội dung ngoài store"
    );
    let _ = std::fs::remove_dir_all(&root);
}
