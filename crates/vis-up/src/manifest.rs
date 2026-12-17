// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-887** — kiểm chặt `visup-channel2`, tên tệp an toàn và phân giải URL manifest.

use crate::net::{parse_json, JVal};
use std::collections::BTreeMap;

pub use crate::net::GIOI_HAN_TAI;

/// Một tệp phát hành trong kênh `visup-channel2`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelAsset {
    pub url: String,
    pub file: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelTarget {
    pub vis: ChannelAsset,
    pub visup: ChannelAsset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelManifest {
    pub format: String,
    pub channel: String,
    pub version: String,
    pub targets: BTreeMap<String, ChannelTarget>,
}

fn ten_nguy_hiem(seg: &str) -> bool {
    if seg.is_empty() || seg.starts_with('.') {
        return true;
    }
    if seg.bytes().any(|b| b <= b' ') || seg.ends_with('.') {
        return true;
    }
    let stem = seg
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    let b = stem.as_bytes();
    b.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && b[3].is_ascii_digit()
}

/// **ST-887**: `t.archive` là basename phẳng an toàn (cấm space/đuôi chấm/thiết bị Windows).
pub fn kiem_ten_archive_an_toan(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains(':')
        || name.contains("..")
        || ten_nguy_hiem(name)
    {
        return Err(format!("visup: tên archive không an toàn `{name}`"));
    }
    let lower = name.to_ascii_lowercase();
    if !(lower.ends_with(".tar.gz") || lower.ends_with(".tgz") || lower.ends_with(".zip")) {
        return Err(format!(
            "visup: tên archive phải kết thúc bằng .tar.gz/.tgz/.zip: `{name}`"
        ));
    }
    Ok(())
}

/// **ST-887**: tên tệp phẳng an toàn (`visup` binary trong channel2).
pub fn kiem_ten_tep_an_toan(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains(':')
        || name.contains("..")
        || ten_nguy_hiem(name)
    {
        return Err(format!("visup: tên tệp không an toàn `{name}`"));
    }
    Ok(())
}

/// **ST-887**: SemVer-lite `X.Y.Z[-pre][+build]` (thuần std, không dep mới).
pub fn la_version_hop_le(v: &str) -> bool {
    parse_version(v).is_some()
}

fn parse_version(v: &str) -> Option<([u64; 3], Option<String>)> {
    let (rest, build) = match v.split_once('+') {
        Some((a, b)) => (a, Some(b)),
        None => (v, None),
    };
    if let Some(b) = build {
        if b.split('.')
            .any(|s| s.is_empty() || !s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'))
        {
            return None;
        }
    }
    let (core, pre) = match rest.split_once('-') {
        Some((a, b)) => (a, Some(b.to_string())),
        None => (rest, None),
    };
    if let Some(p) = pre.as_deref() {
        if p.split('.')
            .any(|s| s.is_empty() || !s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'))
        {
            return None;
        }
    }
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut nums = [0u64; 3];
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty()
            || !p.bytes().all(|c| c.is_ascii_digit())
            || (*p != "0" && p.starts_with('0'))
        {
            return None;
        }
        nums[i] = p.parse().ok()?;
    }
    Some((nums, pre))
}

/// So sánh định danh prerelease theo SemVer: số so theo giá trị, số < chữ, tập ngắn hơn
/// thấp hơn khi các phần trước bằng nhau.
fn so_sanh_dinh_danh_pre(a: &str, b: &str) -> std::cmp::Ordering {
    let so_a = a.bytes().all(|c| c.is_ascii_digit());
    let so_b = b.bytes().all(|c| c.is_ascii_digit());
    match (so_a, so_b) {
        (true, true) => {
            let xa = a.trim_start_matches('0');
            let xb = b.trim_start_matches('0');
            xa.len().cmp(&xb.len()).then_with(|| xa.cmp(xb))
        }
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

fn so_sanh_pre(a: &str, b: &str) -> std::cmp::Ordering {
    let mut ia = a.split('.');
    let mut ib = b.split('.');
    loop {
        match (ia.next(), ib.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) => {
                let o = so_sanh_dinh_danh_pre(x, y);
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
        }
    }
}

/// So sánh SemVer-lite (F5): trả `Some(Ordering)` khi cả hai hợp lệ.
pub fn so_sanh_version(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    let (na, pa) = parse_version(a)?;
    let (nb, pb) = parse_version(b)?;
    let o = na.cmp(&nb);
    if o != std::cmp::Ordering::Equal {
        return Some(o);
    }
    Some(match (pa, pb) {
        (None, None) => std::cmp::Ordering::Equal,
        (Some(_), None) => std::cmp::Ordering::Less, // pre-release < release
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(a), Some(b)) => so_sanh_pre(&a, &b),
    })
}

/// F5: true nếu `target` thấp hơn `current` (downgrade).
pub fn la_ha_cap(target: &str, current: &str) -> bool {
    matches!(
        so_sanh_version(target, current),
        Some(std::cmp::Ordering::Less)
    )
}

fn kiem_khoa(
    obj: &BTreeMap<String, JVal>,
    cho_phep: &[&str],
    ngu_canh: &str,
) -> Result<(), String> {
    for k in obj.keys() {
        if !cho_phep.contains(&k.as_str()) {
            return Err(format!("visup: {ngu_canh} có khoá lạ `{k}`"));
        }
    }
    Ok(())
}

fn doc_asset(
    obj: &BTreeMap<String, JVal>,
    k: &str,
    ten_truong: &str,
    la_archive: bool,
) -> Result<ChannelAsset, String> {
    let cho_phep: &[&str] = if la_archive {
        &["url", "archive", "sha256", "size"]
    } else {
        &["url", "file", "sha256", "size"]
    };
    kiem_khoa(obj, cho_phep, &format!("asset `{k}`"))?;
    let url = obj
        .get("url")
        .and_then(|x| x.as_str())
        .ok_or_else(|| format!("visup: target `{k}` thiếu url"))?
        .to_string();
    let file = obj
        .get(ten_truong)
        .and_then(|x| x.as_str())
        .ok_or_else(|| format!("visup: target `{k}` thiếu {ten_truong}"))?
        .to_string();
    let sha256 = obj
        .get("sha256")
        .and_then(|x| x.as_str())
        .ok_or_else(|| format!("visup: target `{k}` thiếu sha256"))?
        .to_string();
    if !url.contains("://") {
        return Err(format!(
            "visup: target `{k}` url phải tuyệt đối (https://): `{url}`"
        ));
    }
    crate::net::kiem_url_an_toan(&url).map_err(|e| format!("{e} (target `{k}`)"))?;
    if !crate::sha::la_hex64(&sha256) {
        return Err(format!("visup: target `{k}` sha256 phải đúng 64 ký tự hex"));
    }
    let size = match obj.get("size") {
        Some(JVal::Num(n)) if *n > 0.0 && *n <= GIOI_HAN_TAI as f64 && n.fract() == 0.0 => {
            *n as u64
        }
        _ => {
            return Err(format!(
                "visup: target `{k}` size phải là số nguyên dương ≤ {GIOI_HAN_TAI}"
            ))
        }
    };
    if la_archive {
        kiem_ten_archive_an_toan(&file).map_err(|e| format!("{e} (target `{k}`)"))?;
    } else {
        kiem_ten_tep_an_toan(&file).map_err(|e| format!("{e} (target `{k}`)"))?;
    }
    Ok(ChannelAsset {
        url,
        file,
        sha256,
        size,
    })
}

/// Parse + kiểm chặt JSON `visup-channel2` (đủ `vis` + `visup`, không khoá lạ).
pub fn parse_channel_manifest(json: &str) -> Result<ChannelManifest, String> {
    let v = parse_json(json)?;
    let obj = v
        .as_obj()
        .ok_or_else(|| "visup: channel manifest phải là object JSON".to_string())?;
    kiem_khoa(
        obj,
        &["format", "channel", "version", "date", "targets"],
        "channel manifest",
    )?;
    let format = obj
        .get("format")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    if format != "visup-channel2" {
        return Err(format!(
            "visup: format channel không hỗ trợ `{format}` — cần `visup-channel2`"
        ));
    }
    let channel = obj
        .get("channel")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    if !matches!(channel.as_str(), "stable" | "beta" | "nightly") {
        return Err(format!(
            "visup: channel manifest có channel không hợp lệ `{channel}`"
        ));
    }
    let version = obj
        .get("version")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    if !la_version_hop_le(&version) {
        return Err(format!(
            "visup: channel manifest version không hợp lệ `{version}`"
        ));
    }
    let targets_v = obj
        .get("targets")
        .and_then(|x| x.as_obj())
        .ok_or_else(|| "visup: channel manifest thiếu targets".to_string())?;
    if targets_v.is_empty() {
        return Err("visup: channel manifest targets rỗng".to_string());
    }
    let mut targets = BTreeMap::new();
    for (k, tv) in targets_v {
        if k.is_empty()
            || k.starts_with('-')
            || k.ends_with('-')
            || !k
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        {
            return Err(format!("visup: target triple không hợp lệ `{k}`"));
        }
        let to = tv
            .as_obj()
            .ok_or_else(|| format!("visup: target `{k}` không hợp lệ"))?;
        kiem_khoa(to, &["vis", "visup"], &format!("target `{k}`"))?;
        let vis_obj = to
            .get("vis")
            .and_then(|x| x.as_obj())
            .ok_or_else(|| format!("visup: target `{k}` thiếu `vis`"))?;
        let visup_obj = to
            .get("visup")
            .and_then(|x| x.as_obj())
            .ok_or_else(|| format!("visup: target `{k}` thiếu `visup`"))?;
        let vis = doc_asset(vis_obj, k, "archive", true)?;
        let visup = doc_asset(visup_obj, k, "file", false)?;
        targets.insert(k.clone(), ChannelTarget { vis, visup });
    }
    Ok(ChannelManifest {
        format,
        channel,
        version,
        targets,
    })
}

/// **ST-887**: danh sách URL manifest ứng viên theo layout GitHub/mirror phẳng.
pub fn ung_vien_manifest(base: &str, spec: &str) -> Vec<String> {
    let base = base.trim_end_matches('/');
    let channel = matches!(spec, "stable" | "beta" | "nightly");
    if channel {
        if let Some(root) = base.strip_suffix("/releases/download") {
            vec![
                format!("{root}/releases/latest/download/channel-{spec}.json"),
                format!("{base}/channel-{spec}.json"),
            ]
        } else {
            vec![format!("{base}/channel-{spec}.json")]
        }
    } else {
        let ver = spec.strip_prefix('v').unwrap_or(spec);
        if let Some(root) = base.strip_suffix("/latest/download") {
            vec![
                format!("{root}/download/v{ver}/channel-stable.json"),
                format!("{base}/v{ver}/channel-stable.json"),
            ]
        } else {
            vec![format!("{base}/v{ver}/channel-stable.json")]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn so_sanh_version_co_ban() {
        assert!(la_ha_cap("0.7.0", "0.8.0"));
        assert!(!la_ha_cap("0.8.0", "0.8.0"));
        assert!(!la_ha_cap("0.8.1", "0.8.0"));
        assert!(la_ha_cap("0.8.0-rc1", "0.8.0"));
        assert_eq!(
            so_sanh_version("1.2.3", "1.2.3"),
            Some(std::cmp::Ordering::Equal)
        );
        // **ST-1264**: định danh prerelease số so theo giá trị (SemVer), không lexicographic.
        assert!(la_ha_cap("1.0.0-rc.2", "1.0.0-rc.10"));
        assert!(!la_ha_cap("1.0.0-rc.10", "1.0.0-rc.2"));
        assert!(la_ha_cap("1.0.0-alpha.2", "1.0.0-alpha.10"));
        assert!(la_ha_cap("1.0.0-1", "1.0.0-alpha"));
        assert!(!la_ha_cap("1.0.0-alpha", "1.0.0-1"));
        assert!(!la_ha_cap("1.0.0-rc1", "1.0.0-rc1"));
        assert!(la_ha_cap("1.0.0-rc1.2", "1.0.0-rc1.10"));
    }
}
