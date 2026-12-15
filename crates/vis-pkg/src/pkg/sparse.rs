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
use vis_loader::semver::VersionReq;

const TIMEOUT_MS: u64 = 30_000;
const DINH_DANG: &str = "vispkg-sparse2";
/// **ST-890** — trần thân Sparse Index JSON (2 MiB) và kiểm `entry` tại biên tin cậy.
pub(super) const MAX_INDEX: usize = 2 * 1024 * 1024;

fn json_ok_str(kv: &[(Value, Value)], k: &str) -> Option<String> {
    lay_chuoi(kv, k)
}

fn lo_i(msg: impl Into<String>) -> String {
    vis_diag::code(706).to_string() + ": " + &msg.into()
}

/// **ST-1013**: đọc tệp tối đa `gioi_han` byte (không nạp cả tệp quá trần vào RAM);
/// trả `Err` chứa "vượt giới hạn" khi vượt trần.
pub(super) fn doc_chuoi_gioi_han(p: &Path, gioi_han: usize) -> Result<String, String> {
    use std::io::Read;
    // **ST-1052**: kiểm tệp thường trước khi mở để FIFO/thiết bị không làm treo; kiểm lại
    // trên handle đã mở để đóng khe đổi tệp giữa metadata và open.
    let md = std::fs::metadata(p).map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    if !md.is_file() {
        return Err(format!("`{}` không phải tệp thường", p.display()));
    }
    let f = std::fs::File::open(p).map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    if !f.metadata().map(|m| m.is_file()).unwrap_or(false) {
        return Err(format!("`{}` không phải tệp thường", p.display()));
    }
    let mut b = Vec::new();
    f.take((gioi_han as u64) + 1)
        .read_to_end(&mut b)
        .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    if b.len() > gioi_han {
        return Err(format!("`{}` vượt giới hạn {gioi_han} byte", p.display()));
    }
    String::from_utf8(b).map_err(|_| format!("`{}` không phải UTF-8", p.display()))
}

fn etag_hop_le(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty() && s.len() <= 256 && !s.bytes().any(|b| b.is_ascii_control() || b == 0x7f)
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
pub(super) fn la_loopback(base: &str) -> bool {
    let Some((_, rest)) = base.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(sau) = host_port.strip_prefix('[') {
        match sau.split_once(']') {
            Some((h, _)) => h,
            None => return false,
        }
    } else {
        host_port.split(':').next().unwrap_or("")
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

/// **ST-898/ST-994** — ghi cache nguyên tử (tmp duy nhất `create_new` + rename) để tiến trình
/// khác không đọc dở và không ghi xuyên symlink tên trồng sẵn.
/// **ST-1005**: trước khi ghi, quét tmp mồ côi trong thư mục cache cha (khuôn ST-949);
/// tmp của tiến trình còn sống được giữ (Linux `/proc/<pid>`, non-Linux mtime < 24h)
/// nên không đua được với tiến trình ghi song song.
fn ghi_cache_atomic(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        super::lenh_phat_hanh::don_tmp_publish(d);
    }
    super::ghi_tmp_create_new(p, bytes)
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

pub(super) fn liet_ke_cuc_bo(
    cat: &Catalog<'_>,
    ten: &str,
    base: &str,
) -> Result<Vec<BanMeta>, String> {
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

/// **ST-896** — đối chiếu `deps` index với `vis.toml` trong archive đúng phép chuẩn hoá lúc
/// publish (`deps_value` bỏ `path`/`url`/`source`, giữ `version`/`package`/`registry`), tránh
/// false-positive với gói có phụ thuộc path/url.
fn kiem_deps_khop_archive(
    cat: &Catalog<'_>,
    m: &BanMeta,
    base: &str,
    g: &GoiNoiDung,
) -> Result<(), String> {
    let loi = |msg: String| {
        format!(
            "{}: `{}@{}` deps trong Sparse Index lệch `vis.toml` của archive ({msg})",
            vis_diag::code(707),
            m.name,
            m.version
        )
    };
    if g.deps.len() != m.deps.len() {
        return Err(loi(format!(
            "số phụ thuộc {} vs {}",
            m.deps.len(),
            g.deps.len()
        )));
    }
    for (alias, d) in &g.deps {
        let Some(idx) = m.deps.get(alias) else {
            return Err(loi(format!("index thiếu `{alias}`")));
        };
        let target = d.package.clone().unwrap_or_else(|| alias.clone());
        if idx.target != target {
            return Err(loi(format!(
                "`{alias}` target `{}` vs `{target}`",
                idx.target
            )));
        }
        let req = match &d.version {
            Some(r) => VersionReq::parse(r).map_err(|e| loi(format!("`{alias}`: {e}")))?,
            None => VersionReq::parse(">=0.0.0").map_err(|e| loi(e.to_string()))?,
        };
        if idx.req != req {
            return Err(loi(format!("`{alias}` ràng buộc `{}` vs `{req}`", idx.req)));
        }
        let mong = if let Some(r) = &d.registry {
            NguonChiDinh::Registry(
                super::nguon::chuan_hoa_registry(r, &cat.goc_du_an)
                    .map_err(|e| loi(format!("`{alias}` registry: {e}")))?,
            )
        } else {
            NguonChiDinh::Registry(
                super::nguon::chuan_hoa_registry(base, &cat.goc_du_an)
                    .map_err(|e| loi(format!("`{alias}` base: {e}")))?,
            )
        };
        if idx.nguon != mong {
            return Err(loi(format!("`{alias}` nguồn lệch")));
        }
    }
    Ok(())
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
    // **ST-896** — `tu_tar` kiểm `entry` khớp `vis.toml`; dưới đây kiểm chéo `deps` của index
    // với `vis.toml` trong archive (vì `vispkg-sig2` chỉ ký name/version/archive_sha/tree_sha).
    let g = GoiNoiDung::tu_tar(&map, &m.name, &m.version.to_string(), Some(&m.entry))?;
    kiem_deps_khop_archive(cat, m, base, &g)?;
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
        let cache_dir = home::vis_home().join("cache").join("downloads");
        let key = m
            .archive_sha256
            .clone()
            .unwrap_or_else(|| archive::sha256_hex(format!("{}@{}", m.name, m.version).as_bytes()));
        let cache_p = cache_dir.join(format!("{key}.tar.gz"));
        let bytes = if let Some(b) = doc_cache(&cache_p, m.archive_sha256.as_deref()) {
            b
        } else {
            let url = format!(
                "{}/{}",
                base.trim_end_matches('/'),
                archive_rel.trim_start_matches('/')
            );
            if cat.offline {
                return Err(format!(
                    "{}: --offline và không có cache archive cho `{}@{}` (`{url}`) — chạy `vis sync` khi có mạng trước",
                    vis_diag::code(706),
                    m.name,
                    m.version
                ));
            }
            let resp = vis_http::http_get_bytes(cat.net, &url, &[], TIMEOUT_MS)
                .map_err(|e| lo_i(format!("tải archive `{url}`: {e}")))?;
            if !(200..300).contains(&resp.status) {
                return Err(lo_i(format!("tải archive `{url}`: HTTP {}", resp.status)));
            }
            if resp.body.len() > archive::MAX_TAR {
                return Err(lo_i(format!(
                    "archive `{url}` vượt giới hạn {} byte",
                    archive::MAX_TAR
                )));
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
            let _ = ghi_cache_atomic(&cache_p, &resp.body);
            resp.body
        };
        return doc_archive(cat, m, base, &bytes);
    }
    let dir = Path::new(base).join(&archive_rel);
    let bytes = match doc_bytes_gioi_han(&dir, archive::MAX_TAR) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            return Err(lo_i(format!(
                "archive `{}` vượt giới hạn {} byte",
                dir.display(),
                archive::MAX_TAR
            )))
        }
        Err(e) => return Err(format!("không đọc được archive `{}`: {e}", dir.display())),
    };
    doc_archive(cat, m, base, &bytes)
}

/// **ST-1034** — đọc tệp có trần bằng `take(max+1)` (không tin metadata đơn thuần,
/// đóng khe TOCTOU giữa kiểm cỡ và đọc).
/// **ST-1072** — kiểm tệp thường trước khi mở và trên handle (FIFO/thư mục/tệp không
/// thường ⇒ `InvalidInput`, không treo); vẫn trả `InvalidData` khi vượt trần.
pub(super) fn doc_bytes_gioi_han(p: &Path, max: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let md = std::fs::metadata(p)?;
    if !md.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "không phải tệp thường",
        ));
    }
    let f = std::fs::File::open(p)?;
    if !f.metadata().map(|m| m.is_file()).unwrap_or(false) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "không phải tệp thường",
        ));
    }
    let mut b = Vec::new();
    f.take((max as u64) + 1).read_to_end(&mut b)?;
    if b.len() > max {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "vượt trần kích thước",
        ));
    }
    Ok(b)
}

/// **ST-890** — đọc cache tải; có `mong` mà lệch hash ⇒ xoá tệp hỏng, trả `None` để tải lại.
fn doc_cache(p: &Path, mong: Option<&str>) -> Option<Vec<u8>> {
    // **ST-1034**: đọc có trần thống nhất (metadata chỉ là gợi ý).
    let b = match doc_bytes_gioi_han(p, archive::MAX_TAR) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            let _ = std::fs::remove_file(p);
            return None;
        }
        Err(_) => return None,
    };
    if let Some(a) = mong {
        if archive::sha256_hex(&b) != a {
            let _ = std::fs::remove_file(p);
            return None;
        }
    }
    Some(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use vis_core::host::NetHost;

    struct KhongMang;
    impl NetHost for KhongMang {
        fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("không mạng".into())
        }
        fn listen(&mut self, _: &str) -> Result<String, String> {
            Err("không mạng".into())
        }
        fn local_addr(&mut self, _: &str) -> Result<String, String> {
            Err("không mạng".into())
        }
        fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
            Err("không mạng".into())
        }
        fn read(&mut self, _: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
            Err("không mạng".into())
        }
        fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
            Err("không mạng".into())
        }
        fn close(&mut self, _: &str) -> Result<(), String> {
            Err("không mạng".into())
        }
    }

    fn index_json(entry: &str) -> String {
        format!(
            "{{\"format\":\"{DINH_DANG}\",\"name\":\"aa\",\"versions\":[{{\"version\":\"1.0.0\",\"entry\":\"{entry}\",\"archive_sha256\":\"{}\",\"tree_sha256\":\"{}\",\"archive\":\"aa/1.0.0.tar.gz\",\"deps\":{{}}}}]}}",
            "a".repeat(64),
            "b".repeat(64)
        )
    }

    #[test]
    fn loopback_chi_nhan_host_cuc_bo() {
        assert!(la_loopback("https://localhost:8443/reg"));
        assert!(la_loopback("https://127.0.0.1:8443"));
        assert!(la_loopback("https://[::1]:8443/reg"));
        assert!(la_loopback("https://LOCALHOST:8443/reg"));
        assert!(la_loopback("https://127.0.0.2:8443"));
        assert!(la_loopback("https://localhost?x=1"));
        assert!(!la_loopback("https://pkg.vifast.org"));
        assert!(!la_loopback("https://127.0.0.1.evil.example"));
        assert!(!la_loopback("https://127.0.0.256"));
        assert!(!la_loopback("/tmp/registry"));
    }

    #[test]
    fn st1158_alias_index_phai_hop_le() {
        let mut net = KhongMang;
        let cat = Catalog::moi(PathBuf::from("."), "/tmp/reg".into(), &mut net);
        for bad in ["Bad_Alias", "Bad Alias_"] {
            let body = index_json("src/lib.vis").replace(
                "\"deps\":{}",
                &format!("\"deps\":{{\"{bad}\":{{\"version\":\"^1.0.0\",\"package\":\"other\"}}}}"),
            );
            let e = doc_index(&cat, "aa", "/tmp/reg", &body).unwrap_err();
            assert!(e.contains("tên phụ thuộc"), "{bad}: {e}");
        }
        let body = index_json("src/lib.vis").replace(
            "\"deps\":{}",
            "\"deps\":{\"good_alias\":{\"version\":\"^1.0.0\",\"package\":\"other\"}}",
        );
        assert!(doc_index(&cat, "aa", "/tmp/reg", &body).is_ok());
    }

    #[test]
    fn st890_entry_khong_an_toan_bi_tu_choi_va_fuzz_index() {
        let mut net = KhongMang;
        let cat = Catalog::moi(PathBuf::from("."), "/tmp/reg".into(), &mut net);
        let ok = index_json("src/lib.vis");
        assert!(doc_index(&cat, "aa", "/tmp/reg", &ok).is_ok());
        for bad in ["../x", "/abs", "a\\\\b"] {
            let e = doc_index(&cat, "aa", "/tmp/reg", &index_json(bad)).unwrap_err();
            assert!(e.contains("entry"), "{bad}: {e}");
        }
        let mut s: u64 = 0x0BADF00DCAFE1234;
        let base = index_json("src/lib.vis");
        for ca in 0..800u32 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let mut v = base.as_bytes().to_vec();
            let i = (s as usize) % v.len();
            let pat = b"{}[]\":,0123456789abcxyz-+";
            v[i] = pat[((s >> 8) as usize) % pat.len()];
            if ca % 3 == 0 {
                v.truncate(i.max(1));
            }
            let text = String::from_utf8_lossy(&v).to_string();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                doc_index(&cat, "aa", "/tmp/reg", &text)
            }));
            assert!(r.is_ok(), "panic ca={ca}");
            if let Ok(Ok(ds)) = r {
                for m in ds {
                    assert!(kiem_path(&m.entry).is_ok());
                    assert!(m.name == "aa");
                }
            }
        }
    }

    #[test]
    fn st896_kiem_cheo_deps_va_entry_index_archive() {
        let mut net = KhongMang;
        let cat = Catalog::moi(PathBuf::from("."), "/tmp/reg".into(), &mut net);
        let mut map = BTreeMap::new();
        map.insert(
            "vis.toml".into(),
            b"[package]\nname = \"aa\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\n\n[dependencies]\nbb = \"^1.0.0\"\ncc = { path = \"../cc\", version = \"^2.0.0\" }\n".to_vec(),
        );
        map.insert(
            "src/lib.vis".into(),
            b"pub fn f() -> int:\n    1\n".to_vec(),
        );
        map.insert(
            "src/khac.vis".into(),
            b"pub fn g() -> int:\n    2\n".to_vec(),
        );
        let _ = GoiNoiDung::tu_tar(&map, "aa", "1.0.0", Some("src/lib.vis")).unwrap();
        let bytes = archive::tao_tar_gz(&map).unwrap();
        let mut deps = BTreeMap::new();
        for (alias, req) in [("bb", "^1.0.0"), ("cc", "^2.0.0")] {
            deps.insert(
                alias.to_string(),
                YeuCauDep {
                    target: alias.to_string(),
                    req: VersionReq::parse(req).unwrap(),
                    nguon: NguonChiDinh::Registry("/tmp/reg".into()),
                },
            );
        }
        let mut m = BanMeta {
            name: "aa".into(),
            version: Version::parse("1.0.0").unwrap(),
            entry: "src/lib.vis".into(),
            deps: BTreeMap::new(),
            yanked: false,
            source: "registry+/tmp/reg".into(),
            archive_sha256: None,
            tree_sha256: None,
            sig: None,
            nguon: NguonChiDinh::Registry("/tmp/reg".into()),
            vi_tri: None,
            archive: None,
        };
        let e = doc_archive(&cat, &m, "/tmp/reg", &bytes).unwrap_err();
        assert!(e.contains("deps") && e.contains("VS0707"), "{e}");
        m.deps = deps;
        assert!(doc_archive(&cat, &m, "/tmp/reg", &bytes).is_ok());
        m.deps.get_mut("cc").unwrap().nguon = NguonChiDinh::Url {
            url: "https://evil.example/cc.tar.gz".into(),
        };
        let e = doc_archive(&cat, &m, "/tmp/reg", &bytes).unwrap_err();
        assert!(e.contains("nguồn lệch"), "{e}");
        m.deps.get_mut("cc").unwrap().nguon = NguonChiDinh::Registry("/tmp/reg".into());
        m.entry = "src/khac.vis".into();
        let e = doc_archive(&cat, &m, "/tmp/reg", &bytes).unwrap_err();
        assert!(e.contains("entry") && e.contains("lệch"), "{e}");
    }

    #[test]
    fn st890_doc_cache_tu_lanh_khi_lech_hash() {
        let d = std::env::temp_dir().join(format!("vis-sparse-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("x.tar.gz");
        std::fs::write(&p, b"bad").unwrap();
        assert!(doc_cache(&p, Some(&"0".repeat(64))).is_none());
        assert!(!p.exists(), "cache lệch hash phải bị xoá");
        std::fs::write(&p, b"tot").unwrap();
        let h = archive::sha256_hex(b"tot");
        assert_eq!(doc_cache(&p, Some(&h)).as_deref(), Some(b"tot".as_ref()));
        assert!(p.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-1005** — `ghi_cache_atomic` quét tmp mồ côi của thư mục cache trước khi ghi:
    /// tmp pid chết bị dọn, tmp của tiến trình mình được giữ, đích có nội dung mới.
    #[test]
    fn st1005_ghi_cache_atomic_quet_tmp_mo_coi() {
        let d = std::env::temp_dir().join(format!("vis-st1005-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let chet = d.join("x.json.tmp-4294967295-123456789-0");
        std::fs::write(&chet, b"cu").unwrap();
        // non-Linux giữ tmp < 24h ⇒ đặt mtime quá hạn như khuôn ST-949
        let t = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 86400);
        let f = std::fs::OpenOptions::new().write(true).open(&chet).unwrap();
        f.set_modified(t).unwrap();
        drop(f);
        let song = d.join(format!("y.json.tmp-{}-1", std::process::id()));
        std::fs::write(&song, b"song").unwrap();
        let dich = d.join("aa.json");
        ghi_cache_atomic(&dich, b"{}").expect("ghi cache phải thành công");
        assert_eq!(std::fs::read(&dich).unwrap(), b"{}");
        assert!(!chet.exists(), "tmp pid chết phải bị quét");
        assert!(song.exists(), "tmp của tiến trình sống phải được giữ");
        let _ = std::fs::remove_dir_all(&d);
    }
    /// **ST-1013** — index dep `path`/`url` bị từ chối tại biên; đọc index/cache quá
    /// trần bị chặn trước khi nạp cả tệp vào bộ nhớ.
    #[test]
    fn st1013_index_dep_path_url_va_tran_doc_som() {
        let mut net = KhongMang;
        let cat = Catalog::moi(PathBuf::from("."), "/tmp/reg".into(), &mut net);
        for field in ["path", "url"] {
            let body = index_json("src/lib.vis").replace(
                "\"deps\":{}",
                &format!("\"deps\":{{\"bb\":{{\"{field}\":\"/tmp/x\",\"version\":\"^1.0.0\"}}}}"),
            );
            let e = doc_index(&cat, "aa", "/tmp/reg", &body).unwrap_err();
            assert!(e.contains(field), "phải từ chối `{field}`: {e}");
        }
        let d = std::env::temp_dir().join(format!("vis-st1013-limit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let big = d.join("big.json");
        let f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&big)
            .unwrap();
        f.set_len((MAX_INDEX as u64) + 1).unwrap();
        drop(f);
        let e = doc_chuoi_gioi_han(&big, MAX_INDEX).unwrap_err();
        assert!(e.contains("vượt giới hạn"), "{e}");
        let big_cache = d.join("big.tar.gz");
        let f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&big_cache)
            .unwrap();
        f.set_len((archive::MAX_TAR as u64) + 1).unwrap();
        drop(f);
        assert!(doc_cache(&big_cache, None).is_none());
        assert!(!big_cache.exists(), "cache quá trần phải bị xoá");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1014_etag_loc_ky_tu_dieu_khien_bi_bo() {
        assert!(etag_hop_le("\"abc\""));
        assert!(!etag_hop_le(""));
        assert!(!etag_hop_le("abc\r\nX-Evil: 1"));
        assert!(!etag_hop_le(&"a".repeat(257)));
    }
    #[test]
    fn st1034_doc_bytes_gioi_han_dung_tran_va_take() {
        let d = std::env::temp_dir().join(format!("vis-sparse-1034-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("f");
        std::fs::write(&p, b"12345").unwrap();
        assert_eq!(doc_bytes_gioi_han(&p, 5).unwrap(), b"12345");
        let e = doc_bytes_gioi_han(&p, 4).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
        let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(unix)]
    #[test]
    fn st1052_doc_chuoi_gioi_han_tu_choi_fifo_va_thu_muc() {
        let d = std::env::temp_dir().join(format!("vis-sparse-1052-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let fifo = d.join("fifo");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        let e = doc_chuoi_gioi_han(&fifo, MAX_INDEX).unwrap_err();
        assert!(e.contains("tệp thường"), "{e}");
        let e2 = doc_chuoi_gioi_han(&d, MAX_INDEX).unwrap_err();
        assert!(e2.contains("tệp thường"), "{e2}");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(unix)]
    #[test]
    fn st1072_doc_bytes_gioi_han_chan_fifo_va_thu_muc() {
        let d = std::env::temp_dir().join(format!("vis-sparse-1072-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let fifo = d.join("fifo");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        let e = doc_bytes_gioi_han(&fifo, archive::MAX_TAR).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
        assert!(e.to_string().contains("tệp thường"));
        let e2 = doc_bytes_gioi_han(&d, archive::MAX_TAR).unwrap_err();
        assert_eq!(e2.kind(), std::io::ErrorKind::InvalidInput);
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1126_index_khong_fail_open_kieu_yanked_va_deps() {
        let mut net = KhongMang;
        let cat = Catalog::moi(PathBuf::from("."), "/tmp/reg".into(), &mut net);
        let base = index_json("src/lib.vis");
        let bad_yanked = base.replace("\"deps\":{}", "\"deps\":{},\"yanked\":\"true\"");
        let e = doc_index(&cat, "aa", "/tmp/reg", &bad_yanked).unwrap_err();
        assert!(e.contains("yanked") && e.contains("bool"), "{e}");
        let bad_deps = base.replace("\"deps\":{}", "\"deps\":[]");
        let e2 = doc_index(&cat, "aa", "/tmp/reg", &bad_deps).unwrap_err();
        assert!(e2.contains("deps") && e2.contains("object"), "{e2}");
        let ok_true = base.replace("\"deps\":{}", "\"deps\":{},\"yanked\":true");
        let ds = doc_index(&cat, "aa", "/tmp/reg", &ok_true).unwrap();
        assert_eq!(ds.len(), 1);
        assert!(ds[0].yanked);
        let ok_null = base.replace("\"deps\":{}", "\"deps\":null");
        assert_eq!(
            doc_index(&cat, "aa", "/tmp/reg", &ok_null).unwrap().len(),
            1
        );
    }
}
