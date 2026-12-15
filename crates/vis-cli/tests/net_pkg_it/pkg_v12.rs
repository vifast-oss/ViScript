// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026)** — `vis pkg tree`/`verify` + `.yanked` trên registry thư mục và bất biến
//! Global Store (sửa tệp/marker ⇒ `VS0707`, exit 2).

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-pkgv12-{tag}-{}-{}", std::process::id(), n));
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

fn store_pkg_dir(d: &Path, ten: &str) -> PathBuf {
    let store = vis_home(d).join("store/pkg");
    std::fs::read_dir(&store)
        .expect("store")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .map(|s| s.to_string_lossy().starts_with(&format!("{ten}@")))
                .unwrap_or(false)
        })
        .unwrap_or_else(|| panic!("không thấy {ten} trong {}", store.display()))
}

fn mo_quyen(p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if p.is_dir() {
            let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755));
            if let Ok(rd) = std::fs::read_dir(p) {
                for e in rd.flatten() {
                    mo_quyen(&e.path());
                }
            }
        } else {
            let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o644));
        }
    }
    #[cfg(not(unix))]
    {
        let _ = p;
    }
}

#[test]
fn yanked_marker_bi_bo_qua_khi_add() {
    let d = tmp_dir("yanked-add");
    let reg = d.join("registry");
    sao_chep(&fixture(), &reg);
    std::fs::write(reg.join("http/1.0.0/.yanked"), "").unwrap();
    du_an(&d);
    let (code, out, err) = vis(&d, &["add", "http", "--registry", reg.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    let lock = doc(&d.join("vis.lock"));
    assert!(
        lock.contains("version = \"1.9.0\""),
        "MVS bỏ 1.0.0 yanked ⇒ 1.9.0: {lock}\n{out}"
    );
    assert!(!lock.contains("1.10.0"), "không chọn bản cao: {lock}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn yanked_khong_pha_sync_tu_lock_da_ghim() {
    let d = tmp_dir("yanked-install");
    let reg = d.join("registry");
    sao_chep(&fixture(), &reg);
    du_an(&d);
    let (code, _o, err) = vis(
        &d,
        &["add", "http@1.10.0", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(code, 0, "stderr: {err}");
    std::fs::write(reg.join("http/1.10.0/.yanked"), "").unwrap();
    let (code, _o, err) = vis(&d, &["sync", "--offline"]);
    assert_eq!(code, 0, "sync từ lock đã ghim phải xanh: {err}");
    let (code, out, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("OK"), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn thu_muc_phien_ban_sai_semver_bi_bo_qua() {
    let d = tmp_dir("bad-ver-dir");
    let reg = d.join("registry");
    sao_chep(&fixture(), &reg);
    std::fs::create_dir_all(reg.join("http/khong-phai-version/src")).unwrap();
    std::fs::write(
        reg.join("http/khong-phai-version/vis.toml"),
        "[package]\nname = \"http\"\nversion = \"9.9.9\"\nentry = \"src/main.vis\"\n",
    )
    .unwrap();
    du_an(&d);
    let (code, _o, err) = vis(&d, &["add", "http", "--registry", reg.to_str().unwrap()]);
    assert_eq!(code, 0, "phải bỏ qua thư mục sai semver: {err}");
    assert!(doc(&d.join("vis.lock")).contains("version = \"1.0.0\""));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_tree_van_ban_va_json_do_thi() {
    let d = tmp_dir("tree");
    du_an(&d);
    let fx = fixture();
    let (code, _o, err) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    let (code, out, err) = vis(&d, &["pkg", "tree"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains("http 1.0.0") && out.contains("util 0.1.0"),
        "out: {out}"
    );
    let (code, out, err) = vis(&d, &["pkg", "tree", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains("\"roots\"") && out.contains("\"packages\""),
        "out: {out}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_verify_xanh_va_phat_hien_sua_tep_kho() {
    let d = tmp_dir("verify-tamper");
    du_an(&d);
    let fx = fixture();
    let (code, _o, err) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    let (code, out, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("vis pkg verify: OK"), "out: {out}");
    let http = store_pkg_dir(&d, "http");
    let tep = http.join("src/main.vis");
    mo_quyen(&http);
    let mut s = doc(&tep);
    s.push_str("# sửa\n");
    std::fs::write(&tep, s).unwrap();
    let (code, _o, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 2, "phải phát hiện sửa tệp: {err}");
    assert!(
        err.contains("VS0707") || err.contains("tree_sha256"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_verify_phat_hien_marker_sai_va_thieu_tep() {
    let d = tmp_dir("verify-blob");
    du_an(&d);
    let fx = fixture();
    let (code, _o, err) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    let http = store_pkg_dir(&d, "http");
    mo_quyen(&http);
    // marker sai
    let marker = http.join(".vis-tree.sha256");
    let goc = doc(&marker);
    std::fs::write(&marker, format!("{}\n", "0".repeat(64))).unwrap();
    let (code, _o, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 2, "marker sai phải lỗi: {err}");
    assert!(err.contains(".vis-tree.sha256"), "{err}");
    std::fs::write(&marker, goc).unwrap();
    // xoá tệp nguồn
    std::fs::remove_file(http.join("src/main.vis")).unwrap();
    let (code, _o, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 2, "thiếu tệp phải lỗi: {err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st887_store_thieu_marker_sync_tu_lanh() {
    let d = tmp_dir("store-heal");
    du_an(&d);
    let fx = fixture();
    let (code, _o, err) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    let http = store_pkg_dir(&d, "http");
    mo_quyen(&http);
    std::fs::remove_file(http.join(".vis-tree.sha256")).unwrap();
    let (code, _o, err) = vis(&d, &["sync"]);
    assert_eq!(code, 0, "sync phải tự lành thư mục thiếu marker: {err}");
    let (code, out, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(code, 0, "verify sau tự lành: {err}");
    assert!(out.contains("OK"), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st887_store_marker_dung_sua_noi_dung_sync_giu_vs0707() {
    let d = tmp_dir("store-tamper");
    du_an(&d);
    let fx = fixture();
    let (code, _o, err) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    let http = store_pkg_dir(&d, "http");
    let tep = http.join("src/main.vis");
    mo_quyen(&http);
    let mut s = doc(&tep);
    s.push_str("# sửa tay\n");
    std::fs::write(&tep, &s).unwrap();
    let (code, _o, err) = vis(&d, &["sync"]);
    assert_eq!(
        code, 2,
        "marker khớp + nội dung lệch phải lỗi VS0707: {err}"
    );
    assert!(err.contains("VS0707"), "{err}");
    assert_eq!(doc(&tep), s, "không được tự lành gói bị sửa tay");
    let _ = std::fs::remove_dir_all(&d);
}

#[cfg(unix)]
#[test]
fn st890_store_khoi_phuc_readonly_tren_duong_hit() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp_dir("store-ro");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    let http = store_pkg_dir(&d, "http");
    mo_quyen(&http);
    let (c, _o, e) = vis(&d, &["sync"]);
    assert_eq!(c, 0, "{e}");
    let mode = std::fs::metadata(&http).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o555, "đường hit phải áp lại read-only");
    let f = http.join("src/main.vis");
    let fm = std::fs::metadata(&f).unwrap().permissions().mode() & 0o777;
    assert_eq!(fm, 0o444, "tệp store phải read-only");
    let _ = std::fs::remove_dir_all(&d);
}

#[cfg(unix)]
#[test]
fn st887_store_dich_symlink_hoac_file_bi_tu_choi() {
    use std::os::unix::fs::symlink;
    let d = tmp_dir("store-symlink");
    du_an(&d);
    let fx = fixture();
    let (code, _o, err) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    let http = store_pkg_dir(&d, "http");
    mo_quyen(&http);
    let bak = http.with_file_name("http@backup");
    std::fs::rename(&http, &bak).unwrap();
    symlink(&bak, &http).unwrap();
    let (code, _o, err) = vis(&d, &["sync"]);
    assert_eq!(code, 2, "đích symlink phải bị từ chối: {err}");
    assert!(err.to_lowercase().contains("symlink"), "{err}");
    assert!(
        bak.join("src/main.vis").is_file(),
        "đích bị trỏ không được sửa"
    );
    std::fs::remove_file(&http).unwrap();
    std::fs::write(&http, b"not a dir").unwrap();
    let (code, _o, err) = vis(&d, &["sync"]);
    assert_eq!(code, 2, "đích là tệp thường phải bị từ chối: {err}");
    let _ = std::fs::remove_dir_all(&d);
}
