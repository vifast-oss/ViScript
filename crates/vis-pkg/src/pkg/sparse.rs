// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.4)** — Sparse Index `vispkg-sparse2` + `.tar.gz` HTTPS/cục bộ,
//! ETag 304 cache tại `$VIS_HOME/cache/index/`, chữ ký Ed25519 `vispkg-sig2`.

use std::collections::BTreeMap;
use std::path::Path;

use vis_core::json::decode;
use vis_core::value::Value;
use vis_loader::home;
use vis_loader::lock_meta::{chuoi, kiem_path, la_hex64, lay, lay_chuoi};

use super::archive;
use super::nguon::Catalog;
use super::resolver::{BanMeta, NguonChiDinh, YeuCauDep};
use super::semver::Version;
use super::store::GoiNoiDung;
use super::vis_toml::DepToml;

const TIMEOUT_MS: u64 = 30_000;
const DINH_DANG: &str = "vispkg-sparse2";

fn json_ok_str(kv: &[(Value, Value)], k: &str) -> Option<String> {
    lay_chuoi(kv, k)
}

fn lo_i(msg: impl Into<String>) -> String {
    vis_diag::code(706).to_string() + ": " + &msg.into()
}

fn doc_dep_json(alias: &str, v: &Value) -> Result<DepToml, String> {
    match v {
        Value::Str(s) => Ok(DepToml {
            version: Some(s.clone()),
            ..Default::default()
        }),
        Value::Map(kv) => {
            let d = DepToml {
                version: json_ok_str(kv, "version").or_else(|| json_ok_str(kv, "req")),
                package: json_ok_str(kv, "package"),
                registry: json_ok_str(kv, "registry"),
                path: json_ok_str(kv, "path"),
                url: json_ok_str(kv, "url"),
                ..Default::default()
            };
            if d.version.is_none() && d.path.is_none() && d.url.is_none() {
                return Err(format!("index: phụ thuộc `{alias}` thiếu version"));
            }
            Ok(d)
        }
        _ => Err(format!(
            "index: phụ thuộc `{alias}` phải là chuỗi hoặc object"
        )),
    }
}

/// Phân tích JSON Sparse Index `vispkg-sparse2` thành danh sách `BanMeta`.
pub(super) fn doc_index(
    cat: &Catalog<'_>,
    ten: &str,
    base: &str,
    body: &str,
) -> Result<Vec<BanMeta>, String> {
    let v = decode(body).map_err(|e| lo_i(format!("Sparse Index `{ten}` JSON hỏng: {e}")))?;
    let Value::Map(kv) = &v else {
        return Err(lo_i("Sparse Index phải là object JSON"));
    };
    let fmt = json_ok_str(kv.as_slice(), "format").unwrap_or_default();
    if fmt != DINH_DANG {
        return Err(lo_i(format!(
            "Sparse Index `{ten}` sai `format` `{fmt}` — cần `{DINH_DANG}`"
        )));
    }
    let ten_idx = json_ok_str(kv.as_slice(), "name").unwrap_or_default();
    if ten_idx != ten {
        return Err(lo_i(format!(
            "Sparse Index khai `{ten_idx}` nhưng đang tìm `{ten}`"
        )));
    }
    let Some(Value::List(versions)) = lay(kv.as_slice(), "versions") else {
        return Err(lo_i(format!("Sparse Index `{ten}` thiếu mảng `versions`")));
    };
    let mut out = Vec::new();
    for vv in versions.iter() {
        let Value::Map(mk) = vv else {
            return Err(lo_i(format!(
                "Sparse Index `{ten}`: mục versions phải là object"
            )));
        };
        let ver_s = json_ok_str(mk.as_slice(), "version")
            .ok_or_else(|| lo_i(format!("Sparse Index `{ten}`: thiếu version")))?;
        let version = Version::parse(&ver_s)
            .map_err(|e| lo_i(format!("Sparse Index `{ten}`: version `{ver_s}` hỏng: {e}")))?;
        let entry = json_ok_str(mk.as_slice(), "entry")
            .ok_or_else(|| lo_i(format!("Sparse Index `{ten}@{ver_s}` thiếu entry")))?;
        let archive_sha = json_ok_str(mk.as_slice(), "archive_sha256")
            .ok_or_else(|| lo_i(format!("Sparse Index `{ten}@{ver_s}` thiếu archive_sha256")))?;
        let tree_sha = json_ok_str(mk.as_slice(), "tree_sha256")
            .ok_or_else(|| lo_i(format!("Sparse Index `{ten}@{ver_s}` thiếu tree_sha256")))?;
        if !la_hex64(&archive_sha) || !la_hex64(&tree_sha) {
            return Err(lo_i(format!(
                "Sparse Index `{ten}@{ver_s}`: hash phải 64 hex"
            )));
        }
        let archive_rel = json_ok_str(mk.as_slice(), "archive")
            .unwrap_or_else(|| format!("{ten}/{ver_s}.tar.gz"));
        kiem_path(&archive_rel).map_err(|e| {
            lo_i(format!(
                "Sparse Index `{ten}@{ver_s}`: `archive` không an toàn: {e}"
            ))
        })?;
        if archive_rel.contains("://") || archive_rel.starts_with("//") {
            return Err(lo_i(format!(
                "Sparse Index `{ten}@{ver_s}`: `archive` không hợp lệ"
            )));
        }
        let sig = json_ok_str(mk.as_slice(), "signature_ed25519")
            .or_else(|| json_ok_str(mk.as_slice(), "sig"));
        let yanked = matches!(lay(mk.as_slice(), "yanked"), Some(Value::Bool(true)));
        let mut deps_toml: BTreeMap<String, DepToml> = BTreeMap::new();
        if let Some(dv) = lay(mk.as_slice(), "deps") {
            match dv {
                Value::Map(dkv) => {
                    for (k, v) in dkv.iter() {
                        let Some(alias) = chuoi(k) else {
                            return Err(lo_i(format!(
                                "Sparse Index `{ten}@{ver_s}`: tên dep không phải chuỗi"
                            )));
                        };
                        let d = doc_dep_json(alias, v)?;
                        deps_toml.insert(alias.to_string(), d);
                    }
                }
                Value::List(_) | Value::Unit => {}
                _ => {
                    return Err(lo_i(format!(
                        "Sparse Index `{ten}@{ver_s}`: `deps` phải là object"
                    )))
                }
            }
        }
        let deps: BTreeMap<String, YeuCauDep> = if deps_toml.is_empty() {
            BTreeMap::new()
        } else {
            cat.chuyen_deps(&deps_toml, &cat.goc_du_an, base)?
        };
        let source = format!("registry+{base}");
        out.push(BanMeta {
            name: ten.to_string(),
            version,
            entry,
            deps,
            yanked,
            source,
            archive_sha256: Some(archive_sha),
            tree_sha256: Some(tree_sha),
            sig,
            nguon: NguonChiDinh::Registry(base.to_string()),
            vi_tri: None,
            archive: Some(archive_rel),
        });
    }
    Ok(out)
}

/// Có phải host loopback của URL HTTPS không (`localhost`, `127.0.0.1`, `[::1]`).
pub(super) fn la_loopback(base: &str) -> bool {
    let Some((_, rest)) = base.split_once("://") else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(sau) = host_port.strip_prefix('[') {
        match sau.split_once(']') {
            Some((h, _)) => h,
            None => return false,
        }
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

fn kiem_ky(cat: &Catalog<'_>, base: &str, m: &BanMeta) -> Result<(), String> {
    let https = base.starts_with("https://");
    let duoc_mien = cat.allow_unsigned_local && (!https || la_loopback(base));
    let can_ky = https || cat.require_sig;
    super::kiem_chu_ky_goi(
        &m.name,
        &m.version.to_string(),
        (m.archive_sha256.as_deref(), m.tree_sha256.as_deref()),
        m.sig.as_deref(),
        &cat.trust_keys,
        can_ky,
        duoc_mien,
    )
}

fn cache_index_paths(url: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = home::vis_home().join("cache").join("index");
    let key = archive::sha256_hex(url.as_bytes());
    (
        dir.join(format!("{key}.json")),
        dir.join(format!("{key}.etag")),
    )
}

pub(super) fn liet_ke_https(
    cat: &mut Catalog<'_>,
    ten: &str,
    base: &str,
) -> Result<Vec<BanMeta>, String> {
    if base.starts_with("http://") {
        return Err(lo_i(format!(
            "registry `{base}` dùng HTTP không được phép — chỉ hỗ trợ HTTPS (không hạ cấp)"
        )));
    }
    if cat.offline {
        return Err(format!(
            "{}: --offline chặn tải Sparse Index HTTPS `{base}`",
            vis_diag::code(706)
        ));
    }
    let rel = archive::duong_index(ten);
    let url = format!("{}/{}", base.trim_end_matches('/'), rel);
    let (p_body, p_etag) = cache_index_paths(&url);
    let etag = std::fs::read_to_string(&p_etag)
        .ok()
        .map(|s| s.trim().to_string());
    let mut headers = Vec::new();
    if let Some(e) = etag.clone() {
        if !e.is_empty() {
            headers.push(("If-None-Match".to_string(), e));
        }
    }
    let resp = vis_http::http_get_bytes(cat.net, &url, &headers, TIMEOUT_MS)
        .map_err(|e| lo_i(format!("tải Sparse Index `{url}`: {e}")))?;
    let body = if resp.status == 304 {
        let cached = std::fs::read_to_string(&p_body)
            .map_err(|_| lo_i(format!("Sparse Index `{url}` trả 304 nhưng cache rỗng")))?;
        cached
    } else if (200..300).contains(&resp.status) {
        let s = String::from_utf8(resp.body.clone())
            .map_err(|_| lo_i(format!("Sparse Index `{url}` không phải UTF-8")))?;
        if let Some(d) = p_body.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&p_body, s.as_bytes());
        if let Some(e) = resp
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("etag"))
            .map(|(_, v)| v.clone())
        {
            let _ = std::fs::write(&p_etag, e);
        } else {
            let _ = std::fs::remove_file(&p_etag);
        }
        s
    } else {
        return Err(lo_i(format!(
            "tải Sparse Index `{url}`: HTTP {}",
            resp.status
        )));
    };
    let ds = doc_index(cat, ten, base, &body)?;
    for m in &ds {
        kiem_ky(cat, base, m)?;
    }
    Ok(ds)
}

pub(super) fn liet_ke_cuc_bo(
    cat: &Catalog<'_>,
    ten: &str,
    base: &str,
) -> Result<Vec<BanMeta>, String> {
    let p = Path::new(base).join(archive::duong_index(ten));
    if !p.is_file() {
        return Ok(Vec::new());
    }
    let body = std::fs::read_to_string(&p).map_err(|e| {
        lo_i(format!(
            "không đọc được Sparse Index `{}`: {e}",
            p.display()
        ))
    })?;
    let ds = doc_index(cat, ten, base, &body)?;
    for m in &ds {
        kiem_ky(cat, base, m)?;
    }
    Ok(ds)
}

fn doc_archive(
    cat: &Catalog<'_>,
    m: &BanMeta,
    base: &str,
    bytes: &[u8],
) -> Result<GoiNoiDung, String> {
    if let Some(a) = &m.archive_sha256 {
        let thuc = archive::sha256_hex(bytes);
        if &thuc != a {
            return Err(format!(
                "{}: `{}@{}` archive_sha256 lệch (`{thuc}` vs `{a}`)",
                vis_diag::code(707),
                m.name,
                m.version
            ));
        }
    }
    let map = archive::giai_tar_gz(bytes)?;
    let map = archive::boc_thu_muc_goc(map);
    let g = GoiNoiDung::tu_tar(&map, &m.name, &m.version.to_string(), Some(&m.entry))?;
    if let Some(t) = &m.tree_sha256 {
        if t != &g.tree_sha256 {
            return Err(format!(
                "{}: `{}@{}` tree_sha256 lệch (`{}` vs `{t}`)",
                vis_diag::code(707),
                m.name,
                m.version,
                g.tree_sha256
            ));
        }
    }
    let _ = (cat, base);
    Ok(g)
}

pub(super) fn tai_noi_dung(
    cat: &mut Catalog<'_>,
    m: &BanMeta,
    base: &str,
) -> Result<GoiNoiDung, String> {
    let archive_rel = m
        .archive
        .clone()
        .unwrap_or_else(|| format!("{}/{}.tar.gz", m.name, m.version));
    if base.starts_with("http://") {
        return Err(lo_i(format!(
            "registry `{base}` dùng HTTP không được phép — chỉ hỗ trợ HTTPS (không hạ cấp)"
        )));
    }
    if base.starts_with("https://") {
        if cat.offline {
            return Err(format!(
                "{}: --offline chặn tải archive `{}`",
                vis_diag::code(706),
                m.name
            ));
        }
        let cache_dir = home::vis_home().join("cache").join("downloads");
        let key = m
            .archive_sha256
            .clone()
            .unwrap_or_else(|| archive::sha256_hex(format!("{}@{}", m.name, m.version).as_bytes()));
        let cache_p = cache_dir.join(format!("{key}.tar.gz"));
        let bytes = if let Ok(b) = std::fs::read(&cache_p) {
            b
        } else {
            let url = format!(
                "{}/{}",
                base.trim_end_matches('/'),
                archive_rel.trim_start_matches('/')
            );
            let resp = vis_http::http_get_bytes(cat.net, &url, &[], TIMEOUT_MS)
                .map_err(|e| lo_i(format!("tải archive `{url}`: {e}")))?;
            if !(200..300).contains(&resp.status) {
                return Err(lo_i(format!("tải archive `{url}`: HTTP {}", resp.status)));
            }
            if let Some(a) = &m.archive_sha256 {
                let thuc = archive::sha256_hex(&resp.body);
                if &thuc != a {
                    return Err(format!(
                        "{}: `{}@{}` archive_sha256 lệch (`{thuc}` vs `{a}`)",
                        vis_diag::code(707),
                        m.name,
                        m.version
                    ));
                }
            }
            let _ = std::fs::create_dir_all(&cache_dir);
            let _ = std::fs::write(&cache_p, &resp.body);
            resp.body
        };
        return doc_archive(cat, m, base, &bytes);
    }
    let dir = Path::new(base).join(&archive_rel);
    let bytes = std::fs::read(&dir)
        .map_err(|e| format!("không đọc được archive `{}`: {e}", dir.display()))?;
    doc_archive(cat, m, base, &bytes)
}

#[cfg(test)]
mod tests {
    use super::la_loopback;

    #[test]
    fn loopback_chi_nhan_host_cuc_bo() {
        assert!(la_loopback("https://localhost:8443/reg"));
        assert!(la_loopback("https://127.0.0.1:8443"));
        assert!(la_loopback("https://[::1]:8443/reg"));
        assert!(!la_loopback("https://pkg.vifast.org"));
        assert!(!la_loopback("https://127.0.0.1.evil.example"));
        assert!(!la_loopback("/tmp/registry"));
    }
}
