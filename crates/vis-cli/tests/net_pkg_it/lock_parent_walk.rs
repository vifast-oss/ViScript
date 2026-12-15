// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-391b (VD-447 §2 / ADR-001)** — `vis.lock` parent-walk an toàn có biên.
//!
//! Năm ca biên bắt buộc: (a) lock tại `main_dir` giữ nguyên byte; (b) `use pkg.*` nạp được từ
//! lock ở cha 2–3 bậc; (c) symlink thoát biên bị từ chối; (d) dừng tại `.git`; (e) trần 8 bậc
//! + `$HOME`. Mỗi ca một thư mục tạm duy nhất (hermetic, chạy song song được).

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lockwalk-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

/// Registry mẫu trong repo (chỉ **đọc**).
fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/pkg/registry")
}

/// Chạy `vis` với các biến môi trường tuỳ chọn (dùng để đổi `HOME` cho ca ranh giới).
fn vis_env(cwd: &Path, args: &[&str], env: &[(&str, PathBuf)]) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.current_dir(cwd).args(args);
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

/// Cài `http@1.0.0` từ fixture vào `d` — tạo `d/vis.lock` + `d/.vis/pkg/**` thật.
fn cai_http(d: &Path, ver: &str) {
    let (code, _o, err) = vis(
        d,
        &[
            "pkg",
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

/// Nội dung chương trình mẫu: in `http_version()` của gói `http@1.0.0` ⇒ `100`.
const APP: &str = "from pkg/http use http_version\n\nprint(http_version())\n";

/// (a) Lock ngay tại `main_dir` — hành vi **đồng nhất từng byte** với v1.0.0 (interp + VM).
#[test]
fn khoa_tai_main_dir_dong_nhat_voi_v10() {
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
        // **ST-409e (`ADR-014` #33)**: dùng gói + cờ thoát hiểm ⇒ **đúng một** dòng cảnh báo,
        // không có chẩn đoán lỗi nào khác.
        let dong: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
        assert_eq!(dong.len(), 1, "{args:?} stderr: {err}");
        assert!(dong[0].contains("cảnh báo"), "{args:?} stderr: {err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// (b) `src/app/main.vis` nạp `use pkg/http` từ `vis.lock` ở cha 3 bậc; `rel` trong `--dump-deps`
/// vẫn là `pkg/http/1.0.0/src/main.vis` (không bị rớt về `main.vis`).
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
        err.contains("pkg/http/1.0.0/src/main.vis"),
        "dump-deps thiếu rel gói từ cha: {err}"
    );
    let _ = std::fs::remove_dir_all(&goc);
}

/// (c) `vis.lock` là symlink trỏ ra ngoài thư mục chứa ⇒ bị từ chối, dù đích là lock hợp lệ.
#[test]
fn symlink_thoat_bien_bi_tu_choi() {
    let ngoai = tmp_dir("c-dich");
    cai_http(&ngoai, "1.0.0");
    let repo = tmp_dir("c-repo");
    std::fs::create_dir_all(repo.join(".git")).expect("mkdir .git"); // chặn leo tiếp
    let app = repo.join("app");
    ghi(&app.join("main.vis"), APP);
    symlink(&ngoai.join("vis.lock"), &app.join("vis.lock"));

    let (code, out, err) = vis(&app, &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 2, "stdout: {out} stderr: {err}");
    assert!(err.contains("VS0706"), "stderr: {err}");
    assert!(err.contains("chưa cài gói `http`"), "stderr: {err}");
    assert_eq!(out, "", "không được in kết quả");
    let _ = std::fs::remove_dir_all(&ngoai);
    let _ = std::fs::remove_dir_all(&repo);
}

/// (d) Dừng đúng tại gốc repo (`.git`): có `vis.lock` hợp lệ ở cha ngoài repo nhưng **không**
/// được leo qua.
#[test]
fn dung_tai_git_khong_leo_qua_repo() {
    let ngoai = tmp_dir("d-ngoai-repo");
    cai_http(&ngoai, "1.0.0"); // bẫy: lock + gói hợp lệ ngoài repo
    let repo = ngoai.join("repo");
    std::fs::create_dir_all(repo.join(".git")).expect("mkdir .git");
    let app = repo.join("src").join("app");
    ghi(&app.join("main.vis"), APP);

    let (code, out, err) = vis(&app, &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 2, "stdout: {out} stderr: {err}");
    assert!(err.contains("VS0706"), "stderr: {err}");
    assert!(err.contains("chưa cài gói `http`"), "stderr: {err}");
    assert_eq!(out, "");
    let _ = std::fs::remove_dir_all(&ngoai);
}

/// (e1) Trần **8 bậc cha**: bậc 8 vẫn được kiểm, bậc 9 thì dừng.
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
    // d9: goc cách 9 bậc ⇒ vượt trần ⇒ không thấy lock.
    ghi(&cap[8].join("main.vis"), APP);
    let (code, out, err) = vis(&cap[8], &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 2, "bậc 9 phải bị chặn; stdout: {out} stderr: {err}");
    assert!(err.contains("chưa cài gói `http`"), "stderr: {err}");

    // d8: goc cách đúng 8 bậc ⇒ vẫn thấy lock.
    ghi(&cap[7].join("main.vis"), APP);
    let (code, out, err) = vis(&cap[7], &["run", "--no-strict-caps", "main.vis"]);
    assert_eq!(code, 0, "bậc 8 phải được phép; stderr: {err}");
    assert_eq!(out, "100\n");
    let _ = std::fs::remove_dir_all(&goc);
}

/// (e2) `$HOME` là biên: có lock ở cha của `$HOME` ⇒ **không** leo qua; đặt lock ngay tại
/// `$HOME` ⇒ được phép dùng.
#[test]
fn bien_home_khong_leo_qua_nhung_duoc_kiem() {
    let base = tmp_dir("e-home");
    let home = base.join("home");
    let cache = base.join("cache");
    std::fs::create_dir_all(&home).expect("mkdir home");
    let env = [("HOME", home.clone()), ("XDG_CACHE_HOME", cache.clone())];

    // Bẫy ở cha của HOME — nếu leo qua sẽ nạp được `http`.
    cai_http(&base, "1.0.0");
    let app = home.join("app");
    ghi(&app.join("main.vis"), APP);
    let (code, out, err) = vis_env(&app, &["run", "--no-strict-caps", "main.vis"], &env);
    assert_eq!(code, 2, "không leo qua HOME; stdout: {out} stderr: {err}");
    assert!(err.contains("chưa cài gói `http`"), "stderr: {err}");
    assert_eq!(out, "");

    // Lock ngay tại HOME ⇒ được kiểm và dùng.
    cai_http(&home, "1.0.0");
    let (code, out, err) = vis_env(&app, &["run", "--no-strict-caps", "main.vis"], &env);
    assert_eq!(code, 0, "được phép kiểm tại HOME; stderr: {err}");
    assert_eq!(out, "100\n");
    let _ = std::fs::remove_dir_all(&base);
}
