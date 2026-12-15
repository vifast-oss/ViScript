// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-391b + ST-880 (ADR-026 §2.2)** — `vis.lock` v4 parent-walk an toàn có biên:
//! (a) lock tại `main_dir`; (b) lock ở cha 2–3 bậc; (c) symlink thoát biên bị từ chối;
//! (d) dừng tại `.git`; (e) trần 8 bậc + `$HOME`. Hermetic, `VIS_HOME` riêng mỗi ca.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lockwalk-{tag}-{}-{}", std::process::id(), n));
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

fn vis_env(cwd: &Path, args: &[&str], env: &[(&str, PathBuf)]) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.current_dir(cwd)
        .env("VIS_HOME", vis_home(cwd))
        .args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let o = cmd.output().expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    vis_env(cwd, args, &[])
}

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi tệp");
}

/// Tạo `vis.toml` + `vis.lock` v4 + gói http trong `$VIS_HOME` cho thư mục `d`.
fn cai_http(d: &Path, ver: &str) {
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"app.vis\"\n",
    );
    let (code, _o, err) = vis(
        d,
        &[
            "add",
            &format!("http@{ver}"),
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(code, 0, "cài http@{ver}: {err}");
}

fn symlink(tu: &Path, den: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(tu, den).expect("symlink");
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(tu, den).expect("symlink");
}

const APP: &str = "from pkg/http use http_version\n\nprint(http_version())\n";

#[test]
fn khoa_tai_main_dir_dong_nhat() {
    let d = tmp_dir("a-main");
    cai_http(&d, "1.0.0");
    ghi(&d.join("app.vis"), APP);
    for args in [
        vec!["run", "--no-strict-caps", "app.vis"],
        vec!["run", "--no-strict-caps", "--vm", "--no-cache", "app.vis"],
    ] {
        let (code, out, err) = vis(&d, &args);
        assert_eq!(code, 0, "{args:?} stderr: {err}");
        assert_eq!(out, "100\n", "{args:?} stdout");
        let dong: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
        assert_eq!(dong.len(), 1, "{args:?} stderr: {err}");
        assert!(dong[0].contains("cảnh báo"), "{args:?} stderr: {err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn khoa_cha_2_3_bac_nap_duoc() {
    let goc = tmp_dir("b-cha");
    cai_http(&goc, "1.0.0");
    let app = goc.join("src").join("app");
    ghi(&app.join("main.vis"), APP);
    for args in [
        vec!["run", "--no-strict-caps", "main.vis"],
        vec!["run", "--no-strict-caps", "--vm", "--no-cache", "main.vis"],
    ] {
        let (code, out, err) = vis(&app, &args);
        assert_eq!(code, 0, "{args:?} stderr: {err}");
        assert_eq!(out, "100\n", "{args:?} stdout");
    }
    let (code, out, err) = vis(
        &app,
        &["run", "--no-strict-caps", "--dump-deps", "main.vis"],
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "100\n");
    assert!(
        err.contains("pkg/http@1.0.0/src/main.vis"),
        "dump-deps thiếu rel gói từ cha: {err}"
    );
    let _ = std::fs::remove_dir_all(&goc);
}

#[test]
fn symlink_thoat_bien_bi_tu_choi() {
    let ngoai = tmp_dir("c-dich");
    cai_http(&ngoai, "1.0.0");
    let repo = tmp_dir("c-repo");
    std::fs::create_dir_all(repo.join(".git")).expect("mkdir .git");
    let app = repo.join("app");
    ghi(&app.join("main.vis"), APP);
    symlink(&ngoai.join("vis.lock"), &app.join("vis.lock"));

    let (code, out, err) = vis(&app, &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 2, "stdout: {out} stderr: {err}");
    assert!(err.contains("VS0706"), "stderr: {err}");
    assert!(err.contains("http"), "stderr: {err}");
    assert_eq!(out, "", "không được in kết quả");
    let _ = std::fs::remove_dir_all(&ngoai);
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn dung_tai_git_khong_leo_qua_repo() {
    let ngoai = tmp_dir("d-ngoai-repo");
    cai_http(&ngoai, "1.0.0");
    let repo = ngoai.join("repo");
    std::fs::create_dir_all(repo.join(".git")).expect("mkdir .git");
    let app = repo.join("src").join("app");
    ghi(&app.join("main.vis"), APP);

    let (code, out, err) = vis(&app, &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 2, "stdout: {out} stderr: {err}");
    assert!(err.contains("VS0706"), "stderr: {err}");
    assert!(err.contains("http"), "stderr: {err}");
    assert_eq!(out, "");
    let _ = std::fs::remove_dir_all(&ngoai);
}

#[test]
fn tran_8_bac_cha() {
    let goc = tmp_dir("e-tran-8");
    cai_http(&goc, "1.0.0");
    let mut p = goc.clone();
    let mut cap: Vec<PathBuf> = Vec::new();
    for i in 1..=9 {
        p = p.join(format!("d{i}"));
        cap.push(p.clone());
    }
    // d9 cách gốc 9 bậc ⇒ vượt trần.
    ghi(&cap[8].join("main.vis"), APP);
    let (code, out, err) = vis(&cap[8], &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 2, "bậc 9 phải bị chặn; stdout: {out} stderr: {err}");
    assert!(err.contains("VS0706"), "stderr: {err}");
    // d8 cách đúng 8 bậc ⇒ thấy lock.
    ghi(&cap[7].join("main.vis"), APP);
    let (code, out, err) = vis(&cap[7], &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 0, "bậc 8 phải được phép; stderr: {err}");
    assert_eq!(out, "100\n");
    let _ = std::fs::remove_dir_all(&goc);
}

#[test]
fn bien_home_khong_leo_qua_nhung_duoc_kiem() {
    let base = tmp_dir("e-home");
    let home = base.join("home");
    let cache = base.join("cache");
    std::fs::create_dir_all(&home).expect("mkdir home");
    let env = [("HOME", home.clone()), ("XDG_CACHE_HOME", cache.clone())];

    cai_http(&base, "1.0.0");
    let app = home.join("app");
    ghi(&app.join("main.vis"), APP);
    let (code, out, err) = vis_env(&app, &["run", "--no-strict-caps", "main.vis"], &env);
    assert_eq!(code, 2, "không leo qua HOME; stdout: {out} stderr: {err}");
    assert!(err.contains("VS0706"), "stderr: {err}");
    assert_eq!(out, "");

    // Lock ngay tại HOME ⇒ được kiểm và dùng.
    cai_http(&home, "1.0.0");
    let (code, out, err) = vis_env(&app, &["run", "--no-strict-caps", "main.vis"], &env);
    assert_eq!(code, 0, "được phép kiểm tại HOME; stderr: {err}");
    assert_eq!(out, "100\n");
    let _ = std::fs::remove_dir_all(&base);
}
