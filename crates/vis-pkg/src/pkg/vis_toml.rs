// SPDX-License-Identifier: MIT OR Apache-2.0
//! Parser `vis.toml` thuần Rust, tối giản (ST-409c / ADR-013 Pha 1, 0 dep mới).
//!
//! Hỗ trợ đúng lược đồ tối thiểu (`ADR-013` §2.1):
//! ```toml
//! [package]
//! name = "demo"
//! version = "0.1.0"
//! entry = "src/main.vis"
//! edition = "2.0"
//! vis = "^2.0.0"
//!
//! [dependencies]
//! math = "^1.2.0"
//! util = { version = "^0.3.0", source = "https://example.invalid/util" }
//!
//! [caps]
//! fs = ["/tmp"]
//! ```
//! Tìm tệp theo parent-walk tối đa 8 bậc, dừng ở `.git`/`$HOME`/gốc, cấm symlink thoát biên.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::semver::{Version, VersionReq};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisToml {
    pub name: String,
    pub version: String,
    pub entry: Option<String>,
    /// `package.edition` (`ADR-013` §2.1) — nhãn phiên bản ngôn ngữ, tuỳ chọn.
    pub edition: Option<String>,
    /// `package.vis` (`ADR-013` §2.1) — ràng buộc phiên bản công cụ, tuỳ chọn.
    pub vis: Option<String>,
    /// `[dependencies]`: tên → ràng buộc phiên bản (dạng chuỗi hoặc `version` trong bảng nội tuyến).
    pub deps: BTreeMap<String, String>,
    /// Nguồn của phụ thuộc khai dạng bảng nội tuyến `{ version = "…", source = "…" }`.
    pub dep_sources: BTreeMap<String, String>,
    /// `[caps]`: nhóm quyền → danh sách đối tượng (ví dụ `fs = ["/tmp"]`).
    pub caps: BTreeMap<String, Vec<String>>,
    /// **ST-412a (ADR-013 Pha 3)**: `[trust].keys` — danh sách khoá công khai Ed25519 (64 hex).
    pub trust_keys: Vec<String>,
    /// **ST-792**: `[diagnostics] lang = "vi"|"en"|"ja"` — ngôn ngữ mặc định cho `cause`/`fix`
    /// của `vis check --json --with-help` (CLI/env thắng; xem `docs/chan-doan-da-ngu.md`).
    pub diag_lang: Option<String>,
}

pub fn parse_vis_toml(src: &str) -> Result<VisToml, String> {
    let mut section = String::new();
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    let mut entry: Option<String> = None;
    let mut deps: BTreeMap<String, String> = BTreeMap::new();
    let mut dep_sources: BTreeMap<String, String> = BTreeMap::new();
    let mut caps: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut edition: Option<String> = None;
    let mut vis: Option<String> = None;
    let mut trust_keys: Vec<String> = Vec::new();
    let mut diag_lang: Option<String> = None;

    for (i, raw) in src.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            match section.as_str() {
                "package" | "dependencies" | "caps" | "trust" | "diagnostics" => {}
                _ => {
                    return Err(format!(
                        "vis.toml:{line_no}: bảng `[{section}]` không được hỗ trợ"
                    ))
                }
            }
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!(
                "vis.toml:{line_no}: dòng không hợp lệ (cần `key = \"value\"`)"
            ));
        };
        let key = k.trim();
        let v = v.trim();
        // `[caps]` nhận **mảng chuỗi** (`fs = ["/tmp", "/var"]`) — `ADR-013` §2.1.
        if section == "caps" {
            if key.is_empty() {
                return Err(format!("vis.toml:{line_no}: tên nhóm quyền rỗng"));
            }
            let ds = parse_string_array(v).ok_or_else(|| {
                format!(
                    "vis.toml:{line_no}: `caps.{key}` phải là mảng chuỗi TOML, ví dụ [\"/tmp\"]"
                )
            })?;
            caps.insert(key.to_string(), ds);
            continue;
        }
        // **ST-792**: `[diagnostics] lang = "vi"|"en"|"ja"` — chỉ đổi `cause`/`fix` của
        // `check --with-help`; `message` chẩn đoán vẫn tiếng Việt (xem `chan-doan-da-ngu.md`).
        if section == "diagnostics" {
            if key == "lang" {
                let val = parse_string(v).ok_or_else(|| {
                    format!("vis.toml:{line_no}: `diagnostics.lang` phải là chuỗi TOML")
                })?;
                if !matches!(val.as_str(), "vi" | "en" | "ja") {
                    return Err(format!(
                        "vis.toml:{line_no}: `diagnostics.lang` chỉ nhận \"vi\"|\"en\"|\"ja\""
                    ));
                }
                diag_lang = Some(val);
            } else {
                return Err(format!(
                    "vis.toml:{line_no}: khoá `diagnostics.{key}` không được hỗ trợ"
                ));
            }
            continue;
        }
        // `[trust]` (ST-412a): `keys = ["<64-hex>", ...]`
        if section == "trust" {
            if key == "keys" {
                let ds = parse_string_array(v).ok_or_else(|| {
                    format!(
                        "vis.toml:{line_no}: `trust.keys` phải là mảng chuỗi TOML, ví dụ [\"<64-hex>\"]"
                    )
                })?;
                trust_keys.extend(ds);
            } else {
                return Err(format!(
                    "vis.toml:{line_no}: khoá `trust.{key}` không được hỗ trợ"
                ));
            }
            continue;
        }
        // `[dependencies]` nhận **chuỗi** hoặc **bảng nội tuyến**
        // `{ version = "…", source = "…" }` (`ADR-013` §2.1).
        if section == "dependencies" {
            if key.is_empty() {
                return Err(format!("vis.toml:{line_no}: tên phụ thuộc rỗng"));
            }
            let (req, source) = parse_dep_value(v).ok_or_else(|| {
                format!(
                    "vis.toml:{line_no}: giá trị của `{key}` phải là chuỗi `\"^1.2.0\"` hoặc bảng nội tuyến `{{ version = \"^1.2.0\" }}`"
                )
            })?;
            if let Some(src) = source {
                dep_sources.insert(key.to_string(), src);
            }
            deps.insert(key.to_string(), req);
            continue;
        }
        let val = parse_string(v).ok_or_else(|| {
            format!(
                "vis.toml:{line_no}: giá trị của `{key}` phải là chuỗi TOML trong dấu ngoặc kép"
            )
        })?;
        match section.as_str() {
            "package" => match key {
                "name" => name = Some(val),
                "version" => version = Some(val),
                "entry" => entry = Some(val),
                "edition" => edition = Some(val),
                "vis" => vis = Some(val),
                _ => {
                    return Err(format!(
                        "vis.toml:{line_no}: khoá `package.{key}` không được hỗ trợ"
                    ))
                }
            },
            _ => {
                return Err(format!(
                    "vis.toml:{line_no}: khoá ngoài bảng `[package]`/`[dependencies]`"
                ))
            }
        }
    }

    let name = name.ok_or_else(|| "vis.toml: thiếu `package.name`".to_string())?;
    let version = version.ok_or_else(|| "vis.toml: thiếu `package.version`".to_string())?;
    // #115: đủ 3 thành phần
    Version::parse(&version)
        .map_err(|e| format!("vis.toml: `package.version` không hợp lệ: {e}"))?;
    for (dep, req) in &deps {
        VersionReq::parse(req)
            .map_err(|e| format!("vis.toml: ràng buộc của `{dep}` không hợp lệ: {e}"))?;
    }
    if let Some(e) = &entry {
        if e.is_empty() {
            return Err("vis.toml: `package.entry` rỗng".to_string());
        }
    }
    if let Some(ed) = &edition {
        if ed.is_empty() {
            return Err("vis.toml: `package.edition` rỗng".to_string());
        }
    }
    Ok(VisToml {
        name,
        version,
        entry,
        edition,
        vis,
        deps,
        dep_sources,
        caps,
        trust_keys,
        diag_lang,
    })
}

/// **ST-409e (`ADR-013` §2.1)** — `[caps]` dạng **mảng chuỗi** TOML, ví dụ `["/tmp", "/var"]`.
/// Tối giản, 0 dep mới: chỉ chuỗi thường trong ngoặc kép, phân tách bằng dấu phẩy.
fn parse_string_array(s: &str) -> Option<Vec<String>> {
    let t = s.trim();
    if t.len() < 2 || !t.starts_with('[') || !t.ends_with(']') {
        return None;
    }
    let inner = t[1..t.len() - 1].trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut ra = Vec::new();
    for phan in inner.split(',') {
        ra.push(parse_string(phan.trim())?);
    }
    Some(ra)
}

/// **ST-409e (`ADR-013` §2.1)** — giá trị `[dependencies]`: hoặc chuỗi ràng buộc `"^1.2.0"`, hoặc
/// bảng nội tuyến `{ version = "^1.2.0", source = "..." }` (khoá khác bị bỏ qua, chỉ đọc
/// `version`/`source`). Trả `(ràng buộc, nguồn tuỳ chọn)`.
fn parse_dep_value(s: &str) -> Option<(String, Option<String>)> {
    let t = s.trim();
    if let Some(v) = parse_string(t) {
        return Some((v, None));
    }
    if t.len() < 2 || !t.starts_with('{') || !t.ends_with('}') {
        return None;
    }
    let inner = t[1..t.len() - 1].trim();
    let mut version: Option<String> = None;
    let mut source: Option<String> = None;
    for phan in inner.split(',') {
        let phan = phan.trim();
        if phan.is_empty() {
            continue;
        }
        let (k, v) = phan.split_once('=')?;
        let k = k.trim().trim_matches('"');
        let v = parse_string(v.trim())?;
        match k {
            "version" => version = Some(v),
            "source" => source = Some(v),
            // khoá lạ: bỏ qua (giữ parser tối giản, không từ chối cả bảng).
            _ => {}
        }
    }
    Some((version?, source))
}

/// **ST-410a (ADR-013 §2.2)**: băm SHA-256 hex 64 ký tự của nội dung `vis.toml` sau khi chuẩn
/// hoá `\r\n -> \n` (tất định, 0 dep mới).
pub fn bam_vis_toml(src: &str) -> String {
    vis_loader::lock_meta::bam(&src.replace("\r\n", "\n"))
}

fn parse_string(s: &str) -> Option<String> {
    if s.len() < 2 || !s.starts_with('"') || !s.ends_with('"') {
        return None;
    }
    let inner = &s[1..s.len() - 1];
    // tối giản: không hỗ trợ escape phức tạp, chỉ chuỗi thường
    if inner.contains('\\') || inner.contains('\n') || inner.contains('"') {
        return None;
    }
    Some(inner.to_string())
}

/// Tìm `vis.toml` bằng cách đi ngược tối đa 8 bậc cha.
/// Dừng ở `.git`/`$HOME`/gốc. Cấm symlink thoát biên (không theo symlink khi leo).
pub fn tim_vis_toml(bat_dau: &Path) -> Option<PathBuf> {
    // **ST-409e (`ADR-013` §2.1 / `psvn`)**: trên Windows biến `HOME` thường **không** có; dùng
    // `USERPROFILE` để biên dừng hoạt động đúng cả Linux/macOS lẫn Windows.
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let mut cur = if bat_dau.is_file() {
        bat_dau.parent()?.to_path_buf()
    } else {
        bat_dau.to_path_buf()
    };
    for _ in 0..=8 {
        let cand = cur.join("vis.toml");
        if cand.is_file() {
            // cấm symlink
            if let Ok(meta) = std::fs::symlink_metadata(&cand) {
                if meta.file_type().is_symlink() {
                    return None;
                }
            }
            return Some(cand);
        }
        // dừng ở biên
        if cur.join(".git").exists() {
            return None;
        }
        if let Some(h) = &home {
            if &cur == h {
                return None;
            }
        }
        let parent = cur.parent()?;
        if parent == cur {
            return None;
        }
        cur = parent.to_path_buf();
    }
    None
}

pub fn doc_vis_toml(bat_dau: &Path) -> Result<Option<(PathBuf, VisToml)>, String> {
    let Some(p) = tim_vis_toml(bat_dau) else {
        return Ok(None);
    };
    let src = std::fs::read_to_string(&p)
        .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    let t = parse_vis_toml(&src).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(Some((p, t)))
}
