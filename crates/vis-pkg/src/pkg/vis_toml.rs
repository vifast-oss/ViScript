// SPDX-License-Identifier: MIT OR Apache-2.0
//! Parser `vis.toml` thuần Rust, tối giản (ST-409c / ADR-013 Pha 1, 0 dep mới).
//!
//! Hỗ trợ đúng lược đồ tối thiểu:
//! ```toml
//! [package]
//! name = "demo"
//! version = "0.1.0"
//! entry = "src/main.vis"
//!
//! [dependencies]
//! math = "^1.2.0"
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
    pub deps: BTreeMap<String, String>,
}

pub fn parse_vis_toml(src: &str) -> Result<VisToml, String> {
    let mut section = String::new();
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    let mut entry: Option<String> = None;
    let mut deps: BTreeMap<String, String> = BTreeMap::new();

    for (i, raw) in src.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            match section.as_str() {
                "package" | "dependencies" => {}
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
        let val = parse_string(v.trim()).ok_or_else(|| {
            format!(
                "vis.toml:{line_no}: giá trị của `{key}` phải là chuỗi TOML trong dấu ngoặc kép"
            )
        })?;
        match section.as_str() {
            "package" => match key {
                "name" => name = Some(val),
                "version" => version = Some(val),
                "entry" => entry = Some(val),
                _ => {
                    return Err(format!(
                        "vis.toml:{line_no}: khoá `package.{key}` không được hỗ trợ"
                    ))
                }
            },
            "dependencies" => {
                if key.is_empty() {
                    return Err(format!("vis.toml:{line_no}: tên phụ thuộc rỗng"));
                }
                deps.insert(key.to_string(), val);
            }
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
    Ok(VisToml {
        name,
        version,
        entry,
        deps,
    })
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
    let home = std::env::var_os("HOME").map(PathBuf::from);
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
