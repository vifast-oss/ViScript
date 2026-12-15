// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.4)** — nguồn registry HTTPS/Sparse Index chưa bật ở lát ST-880:
//! lệnh trả lỗi rõ `ST-880b`, không ghi lock, không tạo store. Bộ kiểm TLS/ETag/`.tar.gz` thật
//! được dựng ở ST-880b.

#![cfg(all(feature = "pkg-sig", not(target_arch = "wasm32")))]

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-https-pend-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(crate::common::vis_bin())
        .current_dir(cwd)
        .args(args)
        .env("VIS_HOME", cwd.join(".vis-home"))
        .env_remove("VIS_REGISTRY")
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn du_an(d: &Path) {
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::write(d.join("src/main.vis"), "fn main():\n    pass\n").unwrap();
}

#[test]
fn https_sparse_chua_bat_bao_st880b_khong_ghi_lock() {
    let d = tmp_dir("sparse");
    du_an(&d);
    let (c, o, e) = vis(
        &d,
        &[
            "add",
            "util",
            "--registry",
            "https://example.invalid",
            "--allow-unsigned-local",
        ],
    );
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("ST-880b"), "{all}");
    assert!(!d.join("vis.lock").exists(), "không được ghi lock");
    assert!(
        !d.join(".vis-home/store/pkg").exists(),
        "không được tạo store"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn http_bi_tu_choi_khong_ha_cap() {
    let d = tmp_dir("scheme");
    du_an(&d);
    let (c, o, e) = vis(
        &d,
        &["add", "u", "--url", "http://example.invalid/u.tar.gz"],
    );
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("HTTPS"), "{all}");
    let _ = std::fs::remove_dir_all(&d);
}
