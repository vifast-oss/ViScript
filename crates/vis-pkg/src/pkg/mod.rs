// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026)** — `vis.toml` duy nhất, `vis.lock` v4 TOML, Global Store bất biến
//! `$VIS_HOME/store/pkg/<name>@<ver>-<tree16>` (Merkle `vispkg2`), resolver MVS đa major và
//! các lệnh `vis add/remove/sync/update` + `vis pkg …`.

mod gc;
mod lenh;
mod nguon;
pub mod resolver;
mod sparse;
mod store;
mod sua_toml;
mod url_pkg;
pub use vis_loader::semver;
pub mod vis_toml;

pub(crate) use vis_loader::lock_meta;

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
pub use lenh::{chay_cap1, run_cap1};
