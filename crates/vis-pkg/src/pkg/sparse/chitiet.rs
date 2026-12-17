// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — helper metadata sparse tách cơ cấu từ `sparse.rs`.
use super::*;
pub fn doc_dep_json(alias: &str, v: &Value) -> Result<DepToml, String> {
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
            // **ST-1013**: Sparse Index chuẩn hoá chỉ nhận version/package/registry;
            // `path`/`url` ở index sẽ khiến resolver đọc/tải trước khi kiểm chéo archive
            // (publish chuẩn không bao giờ sinh hai trường này).
            if d.path.is_some() || d.url.is_some() {
                return Err(lo_i(format!(
                    "Sparse Index: phụ thuộc `{alias}` khai `path`/`url` — index chuẩn hoá chỉ nhận `version`/`package`/`registry`"
                )));
            }
            if d.version.is_none() {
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
pub fn doc_index(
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
        kiem_path(&entry).map_err(|e| {
            lo_i(format!(
                "Sparse Index `{ten}@{ver_s}`: `entry` không an toàn: {e}"
            ))
        })?;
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
        // **ST-1126**: fail-closed kiểu trường bảo mật: `yanked` chỉ bool/null (không nhận
        // chuỗi "true" thành false), `deps` chỉ object/null (không nuốt mảng im lặng).
        let yanked = match lay(mk.as_slice(), "yanked") {
            None => false,
            Some(v) if v.is_none() || matches!(v, Value::Unit) => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => {
                return Err(lo_i(format!(
                    "Sparse Index `{ten}@{ver_s}`: `yanked` phải là bool"
                )))
            }
        };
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
                v if v.is_none() || matches!(v, Value::Unit) => {}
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

/// Có phải host loopback của URL HTTPS không (`localhost`, `127.0.0.0/8`, `[::1]`).
/// **ST-1168**: host không phân biệt hoa/thường; tách authority tại `/`, `?`, `#`.
pub fn la_loopback(base: &str) -> bool {
    let Some((_, rest)) = base.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    // **ST-1263**: authority dạng `[ipv6]` chỉ được có đuôi rỗng hoặc `:port` hợp lệ;
    // không nuốt hậu tố lạ (`[::1].evil`, `[::1]garbage`). Port ngoài ngoặc cũng phải số.
    let host = if let Some(sau) = host_port.strip_prefix('[') {
        match sau.split_once(']') {
            Some((h, duoi)) => {
                if !duoi.is_empty() {
                    let Some(port) = duoi.strip_prefix(':') else {
                        return false;
                    };
                    if vis_core::parse::so::parse_u16(port).is_none() {
                        return false;
                    }
                }
                h
            }
            None => return false,
        }
    } else if let Some((h, port)) = host_port.split_once(':') {
        if vis_core::parse::so::parse_u16(port).is_none() {
            return false;
        }
        h
    } else {
        host_port
    };
    if host.eq_ignore_ascii_case("localhost") || host.eq_ignore_ascii_case("::1") {
        return true;
    }
    let mut phan = host.split('.');
    matches!(
        (
            phan.next(),
            phan.next(),
            phan.next(),
            phan.next(),
            phan.next(),
        ),
        (Some(a), Some(b), Some(c), Some(d), None)
            if a == "127"
                && [a, b, c, d].iter().all(|x| {
                    !x.is_empty()
                        && x.bytes().all(|b| b.is_ascii_digit())
                        && x.parse::<u8>().is_ok()
                })
    )
}

pub fn kiem_ky(cat: &Catalog<'_>, base: &str, m: &BanMeta) -> Result<(), String> {
    let https = base.starts_with("https://");
    let duoc_mien = cat.allow_unsigned_local && (!https || la_loopback(base));
    let can_ky = https || cat.require_sig;
    super::super::kiem_chu_ky_goi(
        &m.name,
        &m.version.to_string(),
        (m.archive_sha256.as_deref(), m.tree_sha256.as_deref()),
        m.sig.as_deref(),
        &cat.trust_keys,
        can_ky,
        duoc_mien,
    )
}

pub fn cache_index_paths(url: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = home::vis_home().join("cache").join("index");
    let key = archive::sha256_hex(url.as_bytes());
    (
        dir.join(format!("{key}.json")),
        dir.join(format!("{key}.etag")),
    )
}

/// **ST-898/ST-994** — ghi cache nguyên tử (tmp duy nhất `create_new` + rename) để tiến trình
/// khác không đọc dở và không ghi xuyên symlink tên trồng sẵn.
/// **ST-1005**: trước khi ghi, quét tmp mồ côi trong thư mục cache cha (khuôn ST-949);
/// tmp của tiến trình còn sống được giữ (Linux `/proc/<pid>`, non-Linux mtime < 24h)
/// nên không đua được với tiến trình ghi song song.
pub fn ghi_cache_atomic(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        super::super::lenh_phat_hanh::don_tmp_publish(d);
    }
    super::super::ghi_tmp_create_new(p, bytes)
}

pub fn liet_ke_https(cat: &mut Catalog<'_>, ten: &str, base: &str) -> Result<Vec<BanMeta>, String> {
    if base.starts_with("http://") {
        return Err(lo_i(format!(
            "registry `{base}` dùng HTTP không được phép — chỉ hỗ trợ HTTPS (không hạ cấp)"
        )));
    }
    let rel = archive::duong_index(ten);
    let url = format!("{}/{}", base.trim_end_matches('/'), rel);
    let (p_body, p_etag) = cache_index_paths(&url);
    if cat.offline {
        let cached = doc_chuoi_gioi_han(&p_body, MAX_INDEX).map_err(|e| {
            if e.contains("vượt giới hạn") {
                lo_i(format!(
                    "Sparse Index cache `{url}` vượt giới hạn {MAX_INDEX} byte"
                ))
            } else {
                format!(
                    "{}: --offline và không có cache Sparse Index cho `{url}` (`{}`) — chạy `vis sync` khi có mạng trước",
                    vis_diag::code(706),
                    p_body.display()
                )
            }
        })?;
        let ds = doc_index(cat, ten, base, &cached)?;
        for m in &ds {
            kiem_ky(cat, base, m)?;
        }
        return Ok(ds);
    }
    // **ST-1014**: ETag đọc từ cache không được chứa ký tự điều khiển (chặn header
    // injection cục bộ vào `If-None-Match`) và có trần độ dài.
    let etag = doc_chuoi_gioi_han(&p_etag, 1024)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| etag_hop_le(s));
    let mut headers = Vec::new();
    if let Some(e) = etag.clone() {
        if !e.is_empty() {
            headers.push(("If-None-Match".to_string(), e));
        }
    }
    let resp = vis_http::http_get_bytes(cat.net, &url, &headers, TIMEOUT_MS)
        .map_err(|e| lo_i(format!("tải Sparse Index `{url}`: {e}")))?;
    if resp.body.len() > MAX_INDEX {
        return Err(lo_i(format!(
            "Sparse Index `{url}` vượt giới hạn {MAX_INDEX} byte"
        )));
    }
    let mut can_ghi_cache: Option<(String, Option<String>)> = None;
    let body = if resp.status == 304 {
        let cached = doc_chuoi_gioi_han(&p_body, MAX_INDEX).map_err(|e| {
            if e.contains("vượt giới hạn") {
                lo_i(format!(
                    "Sparse Index cache `{url}` vượt giới hạn {MAX_INDEX} byte"
                ))
            } else {
                lo_i(format!("Sparse Index `{url}` trả 304 nhưng cache rỗng"))
            }
        })?;
        cached
    } else if (200..300).contains(&resp.status) {
        let s = String::from_utf8(resp.body.clone())
            .map_err(|_| lo_i(format!("Sparse Index `{url}` không phải UTF-8")))?;
        let etag = resp
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("etag"))
            .map(|(_, v)| v.clone())
            .filter(|v| etag_hop_le(v));
        can_ghi_cache = Some((s.clone(), etag));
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
    // Chỉ ghi cache sau khi JSON + chữ ký hợp lệ (không lưu body hỏng/chưa xác thực).
    if let Some((s, etag)) = can_ghi_cache {
        let _ = ghi_cache_atomic(&p_body, s.as_bytes());
        match etag {
            Some(e) => {
                let _ = ghi_cache_atomic(&p_etag, e.as_bytes());
            }
            None => {
                let _ = std::fs::remove_file(&p_etag);
            }
        }
    }
    Ok(ds)
}

pub fn liet_ke_cuc_bo(cat: &Catalog<'_>, ten: &str, base: &str) -> Result<Vec<BanMeta>, String> {
    let p = Path::new(base).join(archive::duong_index(ten));
    if !p.is_file() {
        return Ok(Vec::new());
    }
    let body = doc_chuoi_gioi_han(&p, MAX_INDEX).map_err(|e| {
        if e.contains("vượt giới hạn") {
            lo_i(format!(
                "Sparse Index `{}` vượt giới hạn {MAX_INDEX} byte",
                p.display()
            ))
        } else {
            lo_i(format!(
                "không đọc được Sparse Index `{}`: {e}",
                p.display()
            ))
        }
    })?;
    let ds = doc_index(cat, ten, base, &body)?;
    for m in &ds {
        kiem_ky(cat, base, m)?;
    }
    Ok(ds)
}
