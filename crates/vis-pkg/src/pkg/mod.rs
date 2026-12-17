// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026)** — `vis.toml` duy nhất, `vis.lock` v4 TOML, Global Store bất biến
//! `$VIS_HOME/store/pkg/<name>@<ver>-<tree16>` (Merkle `vispkg2`), resolver MVS đa major và
//! các lệnh `vis add/remove/sync/update` + `vis pkg …`.

mod archive;
mod dong_goi;
mod gc;
mod lenh;
mod lenh_kho;
mod lenh_phat_hanh;
mod lenh_them;
mod nguon;
pub mod resolver;
mod sparse;
mod store;
mod store_lock;
mod sua_toml;
mod url_pkg;
pub use vis_loader::semver;
pub mod vis_toml;

pub(crate) use vis_loader::lock_meta;

/// **ST-880b (ADR-026 §2.4)** — kiểm chữ ký Ed25519 của một bản gói với danh sách khoá tin cậy.
/// `can_ky`: nguồn HTTPS hoặc `--require-sig`; `duoc_mien`: registry cục bộ/loopback có
/// `--allow-unsigned-local`. Trả lỗi mã `VS0708`.
pub(crate) fn kiem_chu_ky_goi(
    name: &str,
    version: &str,
    hashes: (Option<&str>, Option<&str>),
    sig: Option<&str>,
    keys: &[[u8; 32]],
    can_ky: bool,
    duoc_mien: bool,
) -> Result<(), String> {
    if keys.is_empty() {
        if can_ky && !duoc_mien {
            return Err(format!(
                "{}: nguồn HTTPS/--require-sig yêu cầu khoá công khai Ed25519 (`--registry-key`/`VIS_PKG_KEYS`/`[trust].keys` hoặc `--allow-unsigned-local` cho nguồn cục bộ/loopback)",
                vis_diag::code(708)
            ));
        }
        return Ok(());
    }
    let Some(sig) = sig else {
        if duoc_mien {
            return Ok(());
        }
        return Err(format!(
            "{}: gói `{name}@{version}` thiếu chữ ký Ed25519",
            vis_diag::code(708)
        ));
    };
    let (Some(a), Some(t)) = hashes else {
        return Err(format!(
            "{}: gói `{name}@{version}` có chữ ký nhưng thiếu hash",
            vis_diag::code(708)
        ));
    };
    let msg = crate::pkg_sig::thong_diep_ky2(name, version, a, t);
    let sb =
        crate::pkg_sig::hex_giai(sig, 64).map_err(|e| format!("{}: {e}", vis_diag::code(708)))?;
    crate::pkg_sig::xac_minh_nhieu(keys, &msg, &sb)
        .map_err(|e| format!("{}: {e}", vis_diag::code(708)))
}

/// **ST-922 (A2/U1′ của ST-914)** — chính sách chữ ký cho nguồn `url+`/`github:`: chỉ
/// `--require-sig` tường minh mới ép buộc; có khoá tin cậy một mình không ép (khoá `[trust]`
/// là khoá của registry — ADR-026 §2.2; URL tin bằng hash ghim trong lock — ADR-026 §2.4).
/// Loopback + `--allow-unsigned-local` ⇒ được miễn. Có `sig` + có khoá ⇒ vẫn xác minh thật.
#[allow(clippy::too_many_arguments)]
pub(crate) fn kiem_chu_ky_url(
    name: &str,
    version: &str,
    hashes: (Option<&str>, Option<&str>),
    sig: Option<&str>,
    keys: &[[u8; 32]],
    require_sig: bool,
    allow_unsigned: bool,
    url: &str,
) -> Result<(), String> {
    let duoc_mien = !require_sig || (allow_unsigned && sparse::la_loopback(url));
    kiem_chu_ky_goi(name, version, hashes, sig, keys, require_sig, duoc_mien)
}

/// Gộp khoá công khai Ed25519 từ `[trust].keys` + CLI + ENV; lỗi mã `VS0708`.
pub(crate) fn gop_trust_keys(
    tom: &vis_toml::VisToml,
    cli: &[String],
) -> Result<Vec<[u8; 32]>, String> {
    let mut raws: Vec<String> = Vec::new();
    raws.extend(tom.trust_keys.iter().cloned());
    raws.extend(cli.iter().cloned());
    if let Ok(s) = std::env::var("VIS_REGISTRY_KEY") {
        raws.push(s);
    }
    if let Ok(s) = std::env::var("VIS_PKG_KEYS") {
        raws.push(s);
    }
    let mut out: Vec<[u8; 32]> = Vec::new();
    for raw in raws {
        for phan in raw
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
        {
            let b = crate::pkg_sig::hex_giai(phan, 32)
                .map_err(|e| format!("{}: khoá công khai Ed25519: {e}", vis_diag::code(708)))?;
            let mut k = [0u8; 32];
            k.copy_from_slice(&b);
            if !out.contains(&k) {
                out.push(k);
            }
        }
    }
    Ok(out)
}

/// Chạy `vis pkg …`; lỗi ⇒ exit 2 (mẫu cũ).
pub use lenh::run;
/// Chuyển tiếp lệnh cấp 1 `vis add/remove/sync/update`.
pub use lenh::{chay_cap1, dong_bo_tu_dong, run_cap1};
/// **ST-922** — text trợ giúp pkg/cap1 cho `vis --help` ở CLI.
pub fn dung_text() -> &'static str {
    lenh::dung()
}

/// **ST-1002/ST-1234** — fsync thư mục cha best-effort qua `vis-core::host::fsio`.
pub(crate) fn dong_bo_cha(p: &std::path::Path) {
    vis_core::host::fsio::dong_bo_cha(p);
}

/// **ST-994/ST-1234** — ghi đè tệp nguyên tử qua `vis_core::host::fsio::ghi_tep_atomic`
/// (tmp `create_new` + retry 8 tên + `sync_all` + `rename` + fsync cha), tạo thư mục cha nếu vắng.
pub(crate) fn ghi_tmp_create_new(p: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = p.parent().filter(|x| !x.as_os_str().is_empty()) {
        std::fs::create_dir_all(d)?;
    }
    vis_core::host::fsio::ghi_tep_atomic(p, bytes, true)
}

#[cfg(test)]
mod tests_ghi_tmp {
    use super::*;

    #[test]
    fn ghi_tmp_create_new_khong_cham_symlink_cu_va_tao_cha() {
        let d = std::env::temp_dir().join(format!("vis-st994-tmp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let victim = d.join("victim");
        std::fs::write(&victim, b"nguyen").unwrap();
        let out = d.join("out.tar.gz");
        let tmp0 = d.join(format!("out.tar.gz.tmp-{}", std::process::id()));
        #[cfg(unix)]
        std::os::unix::fs::symlink(&victim, &tmp0).unwrap();
        #[cfg(not(unix))]
        std::fs::write(&tmp0, b"giu cho").unwrap();
        ghi_tmp_create_new(&out, b"moi").unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"moi");
        assert_eq!(std::fs::read(&victim).unwrap(), b"nguyen");
        let out2 = d.join("sub").join("out2.bin");
        ghi_tmp_create_new(&out2, b"hai").unwrap();
        assert_eq!(std::fs::read(&out2).unwrap(), b"hai");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-1002/ST-1234**: rename vào thư mục không rỗng lỗi và dọn tmp của chính lần ghi này.
    #[test]
    fn ghi_tmp_create_new_rename_loi_don_tmp() {
        let d = std::env::temp_dir().join(format!("vis-st1002-tmp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let dest_dir = d.join("dir");
        std::fs::create_dir_all(&dest_dir).unwrap();
        std::fs::write(dest_dir.join("giu.txt"), b"x").unwrap();
        assert!(ghi_tmp_create_new(&dest_dir, b"moi").is_err());
        assert_eq!(std::fs::read(dest_dir.join("giu.txt")).unwrap(), b"x");
        let con_tmp: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|t| t.contains(".tmp-"))
            .collect();
        assert!(con_tmp.is_empty(), "còn tmp mồ côi: {con_tmp:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
