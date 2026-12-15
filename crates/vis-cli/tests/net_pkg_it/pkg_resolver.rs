// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.3)** — bộ giải MVS đa major qua CLI: chọn bản nhỏ nhất thoả ràng buộc,
//! exact pin, trần, VS0704 nêu chuỗi ràng buộc + bản có, tất định byte lock, đa major song song.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-pkgres-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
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
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
}

fn tao_goi(reg: &Path, ten: &str, ver: &str, deps: &[(&str, &str)]) {
    let dir = reg.join(ten).join(ver);
    ghi(
        &dir.join("src/main.vis"),
        &format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n\npub fn {ten}() -> int:\n    1\n"),
    );
    let mut toml =
        format!("[package]\nname = \"{ten}\"\nversion = \"{ver}\"\nentry = \"src/main.vis\"\n");
    if !deps.is_empty() {
        toml.push_str("\n[dependencies]\n");
        for (n, r) in deps {
            toml.push_str(&format!("{n} = \"{r}\"\n"));
        }
    }
    ghi(&dir.join("vis.toml"), &toml);
}

fn lock_cua(d: &Path) -> String {
    doc(&d.join("vis.lock"))
}

#[test]
fn chon_nho_nhat_theo_rang_buoc_va_keo_dep() {
    let d = tmp_dir("mvs");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@^1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let lock = lock_cua(&d);
    assert!(
        lock.contains("version = \"1.0.0\""),
        "^1.0 ⇒ 1.0.0 (nhỏ nhất): {lock}"
    );
    assert!(
        lock.contains("name = \"util\"") && lock.contains("version = \"0.1.0\""),
        "{lock}"
    );
    let store = vis_home(&d).join("store/pkg");
    let ds: Vec<String> = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(ds.iter().any(|s| s.starts_with("http@1.0.0-")), "{ds:?}");
    assert!(ds.iter().any(|s| s.starts_with("util@0.1.0-")), "{ds:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn ba_thanh_phan_van_la_ghim_dung() {
    let d = tmp_dir("ghim");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let lock = lock_cua(&d);
    assert!(lock.contains("version = \"1.0.0\""), "{lock}");
    assert!(!lock.contains("1.10.0"), "không được nâng: {lock}");
    assert!(doc(&d.join("vis.toml")).contains("http = { version = \"=1.0.0\", registry = "));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn khoang_chon_dung_tran() {
    let d = tmp_dir("khoang");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@<1.9.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let lock = lock_cua(&d);
    assert!(lock.contains("version = \"1.0.0\""), "{lock}");
    assert!(!lock.contains("1.9.0"), "{lock}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn khong_thoa_bao_vs0704_exit_2_va_rollback_toml() {
    let d = tmp_dir("vs0704");
    du_an(&d);
    let truoc = doc(&d.join("vis.toml"));
    let fx = fixture();
    let (c, out, err) = vis(
        &d,
        &["add", "http@^2.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 2, "stdout: {out} stderr: {err}");
    assert!(err.contains("VS0704"), "phải có mã: {err}");
    assert!(err.contains("http") && err.contains("^2.0.0"), "{err}");
    assert!(
        err.contains("1.0.0") && err.contains("1.10.0"),
        "phải liệt kê bản có: {err}"
    );
    assert!(!d.join("vis.lock").exists(), "KHÔNG được ghi lock");
    assert_eq!(doc(&d.join("vis.toml")), truoc, "vis.toml phải rollback");
    assert!(!d.join(".vis").exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn xung_dot_qua_dep_neu_nguon_va_ban_co() {
    let d = tmp_dir("chuoi");
    du_an(&d);
    let reg = d.join("registry");
    tao_goi(&reg, "a", "1.0.0", &[("b", "^2.0.0")]);
    tao_goi(&reg, "b", "1.0.0", &[]);
    tao_goi(&reg, "b", "1.4.0", &[]);
    let (c, _o, err) = vis(&d, &["add", "a", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 2, "stderr: {err}");
    assert!(err.contains("VS0704"), "{err}");
    assert!(err.contains("^2.0.0"), "{err}");
    assert!(err.contains("a@1.0.0"), "phải nêu nguồn ràng buộc: {err}");
    assert!(err.contains("1.4.0"), "phải nêu bản có: {err}");
    assert!(!d.join("vis.lock").exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn hai_lan_chay_cung_byte_lock_va_add_lai_idempotent() {
    let d1 = tmp_dir("tat-dinh-1");
    let d2 = tmp_dir("tat-dinh-2");
    du_an(&d1);
    du_an(&d2);
    let fx = fixture();
    for d in [&d1, &d2] {
        let (c, _o, e) = vis(
            d,
            &["add", "http@^1.0.0", "--registry", fx.to_str().unwrap()],
        );
        assert_eq!(c, 0, "stderr: {e}");
    }
    let l1 = lock_cua(&d1);
    let l2 = lock_cua(&d2);
    assert_eq!(l1, l2, "hai thư mục ⇒ cùng byte lock");
    let (c, _o, e) = vis(
        &d1,
        &["add", "http@^1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    assert_eq!(lock_cua(&d1), l1, "add lại cùng ràng buộc không đổi lock");
    let _ = std::fs::remove_dir_all(&d1);
    let _ = std::fs::remove_dir_all(&d2);
}

#[test]
fn rang_buoc_sai_cu_phap_exit_2_va_khong_sua_toml() {
    let d = tmp_dir("sai-cu-phap");
    du_an(&d);
    let truoc = doc(&d.join("vis.toml"));
    let fx = fixture();
    for spec in ["http@^", "http@1.x", "http@>=1.0.0||<2.0.0"] {
        let (c, _o, e) = vis(&d, &["add", spec, "--registry", fx.to_str().unwrap()]);
        assert_eq!(c, 2, "{spec}: {e}");
        assert_eq!(
            doc(&d.join("vis.toml")),
            truoc,
            "{spec}: vis.toml không đổi"
        );
        assert!(!d.join("vis.lock").exists(), "{spec}: không ghi lock");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn da_major_cung_ton_tai_trong_lock_va_store() {
    let d = tmp_dir("da-major");
    let reg = d.join("registry");
    tao_goi(&reg, "web", "1.0.0", &[]);
    tao_goi(&reg, "web", "2.0.0", &[]);
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nweb1 = { package = \"web\", version = \"^1.0.0\" }\nweb2 = { package = \"web\", version = \"^2.0.0\" }\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(&d, &["sync", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock = lock_cua(&d);
    assert!(
        lock.contains("deps = [\"web1 = web@1.0.0\", \"web2 = web@2.0.0\"]"),
        "{lock}"
    );
    assert_eq!(lock.matches("name = \"web\"").count(), 2, "{lock}");
    assert!(lock.contains("version = \"1.0.0\""), "{lock}");
    assert!(lock.contains("version = \"2.0.0\""), "{lock}");
    let store = vis_home(&d).join("store/pkg");
    let ds: Vec<String> = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(ds.iter().any(|s| s.starts_with("web@1.0.0-")), "{ds:?}");
    assert!(ds.iter().any(|s| s.starts_with("web@2.0.0-")), "{ds:?}");
    let (c, o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("2 gói"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn compat_major_0_x_tach_theo_minor() {
    let d = tmp_dir("zero");
    let reg = d.join("registry");
    tao_goi(&reg, "lib", "0.1.0", &[]);
    tao_goi(&reg, "lib", "0.2.0", &[]);
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nlib1 = { package = \"lib\", version = \"^0.1.0\" }\nlib2 = { package = \"lib\", version = \"^0.2.0\" }\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(&d, &["sync", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock = lock_cua(&d);
    assert!(lock.contains("lib1 = lib@0.1.0"), "{lock}");
    assert!(lock.contains("lib2 = lib@0.2.0"), "{lock}");
    let _ = std::fs::remove_dir_all(&d);
}
