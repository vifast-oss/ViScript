// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.4)** — nền chữ ký Ed25519 `vispkg-sig2`:
//! `vispkg-sig2:<name>@<version>:<archive_sha256>:<tree_sha256>`, xác minh nhiều khoá (xoay
//! khoá), từ chối chữ ký lỗi/thiếu; lỗi cấu hình khoá ⇒ `VS0708`. (Sparse Index ký đầy đủ ở
//! ST-880b.)

#![cfg(all(feature = "pkg-sig", not(target_arch = "wasm32")))]

use std::path::{Path, PathBuf};
use std::process::Command;

use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};

use vis_pkg::pkg_sig::{hex_giai, hex_ma, thong_diep_ky2, xac_minh_nhieu};

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-sig2-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn cap_khoa() -> (Ed25519KeyPair, [u8; 32]) {
    let rng = SystemRandom::new();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).expect("sinh khoá");
    let kp = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).expect("đọc khoá");
    let khoa: [u8; 32] = kp.public_key().as_ref().try_into().expect("32 byte");
    (kp, khoa)
}

fn vis(cwd: &Path, args: &[&str], envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut c = Command::new(crate::common::vis_bin());
    c.current_dir(cwd)
        .args(args)
        .env("VIS_HOME", cwd.join(".vis-home"));
    for (k, v) in envs {
        c.env(k, v);
    }
    let o = c.output().expect("chạy vis");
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
fn thong_diep_ky2_pin_tung_byte() {
    let a = "a".repeat(64);
    let t = "b".repeat(64);
    let msg = thong_diep_ky2("web", "1.2.3", &a, &t);
    assert_eq!(
        String::from_utf8(msg).unwrap(),
        format!("vispkg-sig2:web@1.2.3:{a}:{t}")
    );
}

#[test]
fn ky_va_xac_minh_sig2_that_va_xoay_khoa() {
    let (kp1, k1) = cap_khoa();
    let (kp2, k2) = cap_khoa();
    let a = "1".repeat(64);
    let t = "2".repeat(64);
    let msg = thong_diep_ky2("util", "0.1.0", &a, &t);
    let s1 = kp1.sign(&msg);
    let s2 = kp2.sign(&msg);
    assert_eq!(xac_minh_nhieu(&[k1, k2], &msg, s1.as_ref()), Ok(()));
    assert_eq!(xac_minh_nhieu(&[k1, k2], &msg, s2.as_ref()), Ok(()));
    assert!(xac_minh_nhieu(&[k2], &msg, s1.as_ref()).is_err());
    let mut hong = s1.as_ref().to_vec();
    hong[0] ^= 1;
    assert!(xac_minh_nhieu(&[k1], &msg, &hong).is_err());
    let msg_khac = thong_diep_ky2("util", "0.1.0", &a, &"3".repeat(64));
    assert!(xac_minh_nhieu(&[k1], &msg_khac, s1.as_ref()).is_err());
    assert!(xac_minh_nhieu(&[k1], &msg, &s1.as_ref()[..63]).is_err());
    assert!(xac_minh_nhieu(&[], &msg, s1.as_ref()).is_err());
}

#[test]
fn hex_khoa_dung_va_sai() {
    let (_, k) = cap_khoa();
    let h = hex_ma(&k);
    assert_eq!(hex_giai(&h, 32).unwrap(), k.to_vec());
    assert!(hex_giai(&h[..62], 32).is_err());
    assert!(hex_giai("zz", 1).is_err());
}

#[test]
fn khoa_cli_hoac_env_sai_hex_la_vs0708() {
    let d = tmp_dir("bad-key");
    du_an(&d);
    let reg = d.join("reg");
    std::fs::create_dir_all(reg.join("u/0.1.0/src")).unwrap();
    std::fs::write(
        reg.join("u/0.1.0/vis.toml"),
        "[package]\nname = \"u\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    )
    .unwrap();
    std::fs::write(
        reg.join("u/0.1.0/src/main.vis"),
        "pub fn u() -> int:\n    1\n",
    )
    .unwrap();
    let (c, o, e) = vis(
        &d,
        &[
            "add",
            "u",
            "--registry",
            reg.to_str().unwrap(),
            "--registry-key",
            "1234",
        ],
        &[],
    );
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("VS0708"), "{all}");
    assert!(!d.join("vis.lock").exists(), "không được ghi lock");
    let (c, o, e) = vis(
        &d,
        &["add", "u", "--registry", reg.to_str().unwrap()],
        &[("VIS_REGISTRY_KEY", "khong-phai-hex")],
    );
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("VS0708"), "{all}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn registry_thu_muc_khong_yeu_cau_chu_ky() {
    let d = tmp_dir("local");
    du_an(&d);
    let reg = d.join("reg");
    std::fs::create_dir_all(reg.join("u/0.1.0/src")).unwrap();
    std::fs::write(
        reg.join("u/0.1.0/vis.toml"),
        "[package]\nname = \"u\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    )
    .unwrap();
    std::fs::write(
        reg.join("u/0.1.0/src/main.vis"),
        "pub fn u() -> int:\n    1\n",
    )
    .unwrap();
    let (c, o, e) = vis(&d, &["add", "u", "--registry", reg.to_str().unwrap()], &[]);
    assert_eq!(c, 0, "{o}{e}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(lock.contains("name = \"u\""), "{lock}");
    assert!(lock.contains("checksum_db = \"offline\""), "{lock}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1243** — xoay khoá `active` → `next`: pha 1 tin cả hai (bản cũ active + bản mới next),
/// pha 2 chỉ tin `next` thì bản cũ ký `active` bị từ chối, bản mới ký `next` vẫn qua.
#[test]
fn st1243_xoay_khoa_active_sang_next() {
    let (kp_active, active) = cap_khoa();
    let (kp_next, next) = cap_khoa();
    let a = "1".repeat(64);
    let t = "2".repeat(64);
    let msg_cu = thong_diep_ky2("util", "1.0.0", &a, &t);
    let msg_moi = thong_diep_ky2("util", "1.0.1", &a, &t);
    let sig_cu = kp_active.sign(&msg_cu);
    let sig_moi = kp_next.sign(&msg_moi);
    // Pha 1: active + next cùng trong danh sách tin cậy.
    assert_eq!(
        xac_minh_nhieu(&[active, next], &msg_cu, sig_cu.as_ref()),
        Ok(())
    );
    assert_eq!(
        xac_minh_nhieu(&[active, next], &msg_moi, sig_moi.as_ref()),
        Ok(())
    );
    // Pha 2: đã thu hồi active, chỉ còn next.
    assert!(xac_minh_nhieu(&[next], &msg_cu, sig_cu.as_ref()).is_err());
    assert_eq!(xac_minh_nhieu(&[next], &msg_moi, sig_moi.as_ref()), Ok(()));
    assert!(xac_minh_nhieu(&[next], &msg_cu, sig_moi.as_ref()).is_err());
}

/// **ST-1263** — registry thư mục cũ không được bỏ qua `--require-sig`/khoá tin cậy.
#[test]
fn st1263_registry_thu_muc_ton_trong_require_sig() {
    let d = tmp_dir("local-sig");
    du_an(&d);
    let reg = d.join("reg");
    std::fs::create_dir_all(reg.join("u/0.1.0/src")).unwrap();
    std::fs::write(
        reg.join("u/0.1.0/vis.toml"),
        "[package]\nname = \"u\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    )
    .unwrap();
    std::fs::write(
        reg.join("u/0.1.0/src/main.vis"),
        "pub fn u() -> int:\n    1\n",
    )
    .unwrap();
    let reg_s = reg.to_str().unwrap();
    let (c, o, e) = vis(&d, &["add", "u", "--registry", reg_s, "--require-sig"], &[]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("VS0708"), "{all}");
    assert!(!d.join("vis.lock").exists(), "không được ghi lock chưa ký");
    let key = "11".repeat(32);
    let (c, o, e) = vis(
        &d,
        &["add", "u", "--registry", reg_s, "--registry-key", &key],
        &[],
    );
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("VS0708"), "{all}");
    assert!(!d.join("vis.lock").exists(), "không được ghi lock chưa ký");
    let _ = std::fs::remove_dir_all(&d);
}
