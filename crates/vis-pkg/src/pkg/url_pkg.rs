// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.4)** — nguồn `url` `.tar.gz` / `github:owner/repo@tag` (0 `git`).

use vis_loader::home;
use vis_loader::lock_meta::la_hex64;

use super::archive;
use super::nguon::Catalog;
use super::resolver::{BanMeta, NguonChiDinh};
use super::semver::Version;
use super::store::GoiNoiDung;
use super::vis_toml::parse_vis_toml;

const TIMEOUT_MS: u64 = 30_000;

fn cache_path(hash: &str) -> std::path::PathBuf {
    home::vis_home()
        .join("cache")
        .join("downloads")
        .join(format!("{hash}.tar.gz"))
}

fn tai_bytes(cat: &mut Catalog<'_>, url: &str) -> Result<Vec<u8>, String> {
    if cat.offline {
        return Err(format!(
            "{}: --offline chặn tải URL `{url}`",
            vis_diag::code(706)
        ));
    }
    let resp = vis_http::http_get_bytes(cat.net, url, &[], TIMEOUT_MS)
        .map_err(|e| format!("không tải được `{url}`: {e}"))?;
    if !(200..300).contains(&resp.status) {
        return Err(format!("tải `{url}`: HTTP {}", resp.status));
    }
    if resp.body.len() > archive::MAX_TAR {
        return Err(format!(
            "nguồn URL `{url}` vượt giới hạn {} byte",
            archive::MAX_TAR
        ));
    }
    Ok(resp.body)
}

fn luu_cache(bytes: &[u8], hash: &str) -> Option<std::path::PathBuf> {
    let p = cache_path(hash);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut os = p.as_os_str().to_os_string();
    os.push(format!(".tmp-{}-{stamp}", std::process::id()));
    let tmp = std::path::PathBuf::from(os);
    if std::fs::write(&tmp, bytes).is_err() || std::fs::rename(&tmp, &p).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    Some(p)
}

fn doc_tu_bytes(bytes: &[u8], ten: &str) -> Result<(GoiNoiDung, String, String), String> {
    let archive_sha = archive::sha256_hex(bytes);
    let map = archive::giai_tar_gz(bytes)?;
    let map = archive::boc_thu_muc_goc(map);
    let Some(tb) = map.get("vis.toml") else {
        return Err("archive nguồn URL thiếu `vis.toml`".to_string());
    };
    let src = std::str::from_utf8(tb)
        .map_err(|e| format!("vis.toml trong archive không phải UTF-8: {e}"))?;
    let t = parse_vis_toml(src)?;
    if t.name != ten {
        return Err(format!("archive khai gói `{}`, đang tìm `{ten}`", t.name));
    }
    let g = GoiNoiDung::tu_tar(&map, &t.name, &t.version, None)?;
    let tree = g.tree_sha256.clone();
    Ok((g, archive_sha, tree))
}

pub(super) fn liet_ke_url(
    cat: &mut Catalog<'_>,
    ten: &str,
    url: &str,
    nguon: &NguonChiDinh,
) -> Result<Vec<BanMeta>, String> {
    let bytes = tai_bytes(cat, url)?;
    let (g, archive_sha, tree_sha) = doc_tu_bytes(&bytes, ten)?;
    let version = Version::parse(&g.version)
        .map_err(|e| format!("phiên bản `{}` trong archive không hợp lệ: {e}", g.version))?;
    let deps = cat.chuyen_deps(&g.deps, &cat.goc_du_an, &cat.default_registry)?;
    let cache = luu_cache(&bytes, &archive_sha);
    Ok(vec![BanMeta {
        name: g.name,
        version,
        entry: g.entry,
        deps,
        yanked: false,
        source: format!("url+{url}"),
        archive_sha256: Some(archive_sha),
        tree_sha256: Some(tree_sha),
        sig: None,
        nguon: nguon.clone(),
        vi_tri: cache,
        archive: None,
    }])
}

pub(super) fn tai_noi_dung_url(
    cat: &mut Catalog<'_>,
    m: &BanMeta,
    url: &str,
) -> Result<GoiNoiDung, String> {
    let bytes = if let Some(h) = &m.archive_sha256 {
        if !la_hex64(h) {
            return Err(format!(
                "{}: `archive_sha256` hỏng trong vis.lock",
                vis_diag::code(706)
            ));
        }
        let p = cache_path(h);
        if let Ok(b) = std::fs::read(&p) {
            if archive::sha256_hex(&b) == *h {
                b
            } else {
                let b = tai_bytes(cat, url)?;
                if archive::sha256_hex(&b) != *h {
                    return Err(format!(
                        "{}: `archive_sha256` lệch vis.lock cho `{}@{}`",
                        vis_diag::code(707),
                        m.name,
                        m.version
                    ));
                }
                luu_cache(&b, h);
                b
            }
        } else {
            let b = tai_bytes(cat, url)?;
            if archive::sha256_hex(&b) != *h {
                return Err(format!(
                    "{}: `archive_sha256` lệch vis.lock cho `{}@{}`",
                    vis_diag::code(707),
                    m.name,
                    m.version
                ));
            }
            luu_cache(&b, h);
            b
        }
    } else {
        tai_bytes(cat, url)?
    };
    let (g, archive_sha, tree) = doc_tu_bytes(&bytes, &m.name)?;
    if let Some(t) = &m.tree_sha256 {
        if t != &tree {
            return Err(format!(
                "{}: `tree_sha256` lệch vis.lock cho `{}@{}` (`{tree}` vs `{t}`)",
                vis_diag::code(707),
                m.name,
                m.version
            ));
        }
    }
    if let Some(a) = &m.archive_sha256 {
        if a != &archive_sha {
            return Err(format!(
                "{}: `archive_sha256` lệch vis.lock cho `{}@{}`",
                vis_diag::code(707),
                m.name,
                m.version
            ));
        }
    }
    if g.version != m.version.to_string() {
        return Err(format!(
            "archive `{}@{}` khai phiên bản `{}`",
            m.name, m.version, g.version
        ));
    }
    if g.entry != m.entry {
        return Err(format!(
            "{}: `{}@{}` entry `{}` lệch vis.toml trong archive (`{}`)",
            vis_diag::code(707),
            m.name,
            m.version,
            m.entry,
            g.entry
        ));
    }
    super::kiem_chu_ky_url(
        &m.name,
        &m.version.to_string(),
        (Some(&archive_sha), Some(&tree)),
        m.sig.as_deref(),
        &cat.trust_keys,
        cat.require_sig,
        cat.allow_unsigned_local,
        url,
    )?;
    Ok(g)
}
