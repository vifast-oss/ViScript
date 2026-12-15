// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.4)** — registry thư mục cục bộ (`<base>/<name>/<ver>/vis.toml`), lỗi
//! metadata rõ ràng, `sync --offline` từ Global Store, `update` chọn bản mới khi bản cũ biến
//! mất. Sparse Index HTTPS/cục bộ + `.tar.gz` được triển khai ở ST-880b.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-vs3-reg-{tag}-{}-{}", std::process::id(), n));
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

fn doc(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

fn sao_chep(src: &Path, dst: &Path) {
    fn di(s: &Path, d: &Path) {
        std::fs::create_dir_all(d).expect("mkdir");
        for e in std::fs::read_dir(s).expect("rd") {
            let e = e.expect("entry");
            let p = e.path();
            let q = d.join(e.file_name());
            if p.is_dir() {
                di(&p, &q);
            } else {
                std::fs::copy(&p, &q).expect("copy");
            }
        }
    }
    di(src, dst);
}

fn du_an(d: &Path) {
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
}

fn ghi_goi(reg: &Path, ten: &str, ver: &str, than: &str) {
    let dir = reg.join(ten).join(ver);
    ghi(&dir.join("src/main.vis"), than);
    ghi(
        &dir.join("vis.toml"),
        &format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n[package]\nname = \"{ten}\"\nversion = \"{ver}\"\nentry = \"src/main.vis\"\n"),
    );
}

#[test]
fn add_registry_thu_muc_roi_sync_offline_khong_can_registry() {
    let d = tmp_dir("add-local");
    let reg = d.join("registry");
    sao_chep(&fixture(), &reg);
    du_an(&d);
    let (c, _o, e) = vis(
        &d,
        &["add", "http@1.0.0", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let lock = doc(&d.join("vis.lock"));
    assert!(lock.contains("source = \"registry+"), "{lock}");
    assert!(
        lock.contains("version = \"1.0.0\"") && lock.contains("name = \"util\""),
        "{lock}"
    );
    std::fs::remove_dir_all(&reg).unwrap();
    let (c, _o, e) = vis(&d, &["sync", "--offline"]);
    assert_eq!(c, 0, "sync offline không cần registry: {e}");
    let (c, o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("OK"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn registry_ten_goi_lech_bao_loi() {
    let d = tmp_dir("name-mismatch");
    let reg = d.join("reg");
    ghi(
        &reg.join("bad/1.0.0/vis.toml"),
        "[package]\nname = \"khac\"\nversion = \"1.0.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &reg.join("bad/1.0.0/src/main.vis"),
        "pub fn x() -> int:\n    1\n",
    );
    du_an(&d);
    let (c, _o, e) = vis(&d, &["add", "bad", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("khai tên `khac`") || e.contains("khac"), "{e}");
    assert!(!d.join("vis.lock").exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn registry_goi_hong_khong_chan_goi_khac() {
    let d = tmp_dir("bad-other");
    let reg = d.join("reg");
    ghi_goi(&reg, "util", "0.1.0", "pub fn u() -> int:\n    1\n");
    ghi(
        &reg.join("bad/1.0.0/vis.toml"),
        "[package]\nname = \"bad\"\nversion = \"1.0.0\"\nentry = \"src/khong.vis\"\n",
    );
    du_an(&d);
    let (c, _o, e) = vis(&d, &["add", "util", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "gói lành phải add được: {e}");
    let (c, _o, e) = vis(&d, &["add", "bad", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 2, "gói hỏng entry phải lỗi: {e}");
    assert!(e.contains("entry"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn registry_thieu_entry_va_version_sai_bi_tu_choi() {
    let d = tmp_dir("missing-entry");
    let reg = d.join("reg");
    ghi(
        &reg.join("noent/1.0.0/vis.toml"),
        "[package]\nname = \"noent\"\nversion = \"1.0.0\"\n",
    );
    ghi(
        &reg.join("badver/1.0.0/vis.toml"),
        "[package]\nname = \"badver\"\nversion = \"1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &reg.join("badver/1.0.0/src/main.vis"),
        "pub fn b() -> int:\n    1\n",
    );
    du_an(&d);
    let (c, _o, e) = vis(&d, &["add", "noent", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("entry"), "{e}");
    let (c, _o, e) = vis(&d, &["add", "badver", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("phiên bản") || e.contains("version"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn update_chon_ban_moi_khi_ban_cu_bi_go_khoi_registry() {
    let d = tmp_dir("update");
    let reg = d.join("reg");
    ghi_goi(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1\n");
    du_an(&d);
    let (c, _o, e) = vis(&d, &["add", "foo", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert!(doc(&d.join("vis.lock")).contains("version = \"1.0.0\""));
    ghi_goi(&reg, "foo", "1.2.0", "pub fn f() -> int:\n    2\n");
    std::fs::remove_dir_all(reg.join("foo/1.0.0")).unwrap();
    let (c, _o, e) = vis(&d, &["update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock = doc(&d.join("vis.lock"));
    assert!(lock.contains("version = \"1.2.0\""), "{lock}");
    let (c, o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("OK"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn sparse_https_va_url_bao_st880b() {
    let d = tmp_dir("st880b");
    du_an(&d);
    let (c, _o, e) = vis(
        &d,
        &[
            "add",
            "x",
            "--url",
            "https://example.invalid/x-1.0.0.tar.gz",
        ],
    );
    assert_eq!(c, 2, "nguồn url chưa bật ở ST-880: {e}");
    assert!(e.contains("ST-880b"), "{e}");
    let (c, _o, e) = vis(&d, &["add", "x", "--registry", "https://example.invalid"]);
    assert_eq!(c, 2, "sparse HTTPS chưa bật ở ST-880: {e}");
    assert!(e.contains("ST-880b"), "{e}");
    assert!(!d.join("vis.lock").exists());
    let _ = std::fs::remove_dir_all(&d);
}
