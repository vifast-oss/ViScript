// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — `vis bundle` v2: thu `vis.toml` + nguồn + `vendor/<name>@<ver>/…`
//! từ `vis.lock` v4 (Global Store / `./vendor` / `path+`) để `.visb` tự chứa 100% ngoại tuyến.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use vis_loader::home;
use vis_loader::lock_meta::{bam, bam_cay_v2, chuan_hoa, doc_lock, kiem_path, GoiKhoa};

use super::bundle::GoiNguon;

fn chuan_hoa_path(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn liet_ke_gon(root: &Path) -> Result<Vec<String>, String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        let rd = std::fs::read_dir(dir)
            .map_err(|e| format!("không đọc được `{}`: {e}", dir.display()))?;
        let mut ds: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        ds.sort();
        for p in ds {
            let meta = std::fs::symlink_metadata(&p)
                .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
            let ft = meta.file_type();
            if ft.is_symlink() {
                return Err(format!("`{}` là symlink — không đóng gói", p.display()));
            }
            let ten = p
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            if ft.is_dir() {
                if matches!(ten.as_str(), ".git" | ".vis" | "target") {
                    continue;
                }
                walk(base, &p, out)?;
            } else if ft.is_file() {
                let rel = p
                    .strip_prefix(base)
                    .map_err(|_| format!("`{}` ngoài gói", p.display()))?
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel == ".vis-tree.sha256" {
                    continue;
                }
                kiem_path(&rel)?;
                out.push(rel);
            } else {
                return Err(format!("`{}` không phải tệp thường", p.display()));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, root, &mut out)?;
    out.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    Ok(out)
}

fn kiem_tree(root: &Path, tree: &str, ten: &str) -> Result<(), String> {
    let ds = liet_ke_gon(root)?;
    let mut cap = Vec::with_capacity(ds.len());
    for rel in &ds {
        let bytes = std::fs::read(root.join(rel))
            .map_err(|e| format!("không đọc được `{rel}` của `{ten}`: {e}"))?;
        let text = chuan_hoa(&bytes)?;
        cap.push((rel.clone(), bam(&text)));
    }
    if bam_cay_v2(&cap) != tree {
        return Err(format!(
            "{}: `{}` bị sửa hoặc thiếu tệp (`tree_sha256` lệch vis.lock)",
            vis_diag::code(707),
            ten
        ));
    }
    Ok(())
}

fn goc_goi_cho_bundle(goc: &Path, g: &GoiKhoa) -> Result<(PathBuf, bool), String> {
    if let Some(p) = g.source.strip_prefix("path+") {
        let dir = {
            let d = Path::new(p);
            if d.is_absolute() {
                d.to_path_buf()
            } else {
                goc.join(d)
            }
        };
        if !dir.is_dir() {
            return Err(format!(
                "phụ thuộc `path` `{}` của `{}@{}` không tồn tại",
                dir.display(),
                g.name,
                g.version
            ));
        }
        return Ok((chuan_hoa_path(&dir), false));
    }
    let vendor = goc.join("vendor").join(format!("{}@{}", g.name, g.version));
    if vendor.is_dir() {
        return Ok((chuan_hoa_path(&vendor), true));
    }
    let tree = g.tree_sha256.as_deref().ok_or_else(|| {
        format!(
            "{}: `{}@{}` thiếu `tree_sha256` trong vis.lock",
            vis_diag::code(706),
            g.name,
            g.version
        )
    })?;
    let kho = home::duong_kho(&g.name, &g.version, tree);
    if kho.is_dir() {
        return Ok((kho, true));
    }
    Err(format!(
        "`vis bundle` thiếu gói `{}@{}` trong Global Store hay `vendor/` — chạy `vis sync` trước",
        g.name, g.version
    ))
}

/// Dựng [`GoiNguon`] từ kết quả nạp thành công (bản v2 — có `vis.toml` + `vendor/`).
pub(crate) fn tu_loaded_v2(loaded: &crate::modules::Loaded) -> Result<GoiNguon, String> {
    let goc = chuan_hoa_path(&loaded.goc_khoa);
    let mut files: Vec<(String, String)> = Vec::new();
    let mut da: BTreeSet<String> = BTreeSet::new();
    let mut them = |rel: String, text: String| {
        if da.insert(rel.clone()) {
            files.push((rel, text));
        }
    };
    // Tệp nguồn dự án (bỏ tệp gói — gom lại từ lock vào vendor/).
    for f in &loaded.files {
        if f.rel.starts_with("pkg/") {
            continue;
        }
        let rel = f
            .path
            .strip_prefix(&goc)
            .ok()
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|| f.rel.clone());
        if rel == "vis.toml" || rel == "vis.lock" || rel.starts_with("vendor/") {
            continue;
        }
        them(rel, f.text.clone());
    }
    // vis.toml + vis.lock ở gốc khoá.
    if goc.join("vis.toml").is_file() {
        let text = std::fs::read_to_string(goc.join("vis.toml"))
            .map_err(|e| format!("không đọc được vis.toml: {e}"))?;
        them("vis.toml".to_string(), text);
    }
    let lock_p = goc.join("vis.lock");
    if lock_p.is_file() {
        let text = std::fs::read_to_string(&lock_p)
            .map_err(|e| format!("không đọc được vis.lock: {e}"))?;
        them("vis.lock".to_string(), text);
        let khoa = doc_lock(&lock_p, true)?;
        for g in &khoa.goi {
            let (root, kiem) = goc_goi_cho_bundle(&goc, g)?;
            if kiem {
                let tree = g.tree_sha256.as_deref().ok_or_else(|| {
                    format!(
                        "{}: `{}@{}` thiếu `tree_sha256`",
                        vis_diag::code(706),
                        g.name,
                        g.version
                    )
                })?;
                kiem_tree(&root, tree, &format!("{}@{}", g.name, g.version))?;
            }
            let ds = liet_ke_gon(&root)?;
            for rel in ds {
                let bytes = std::fs::read(root.join(&rel)).map_err(|e| {
                    format!("không đọc được `{rel}` của `{}@{}`: {e}", g.name, g.version)
                })?;
                let text = chuan_hoa(&bytes)?;
                them(format!("vendor/{}@{}/{}", g.name, g.version, rel), text);
            }
        }
    }
    let main_rel = loaded
        .main
        .strip_prefix(&goc)
        .ok()
        .map(|r| r.to_string_lossy().replace('\\', "/"))
        .or_else(|| files.last().map(|(r, _)| r.clone()))
        .ok_or_else(|| "không xác định được tệp chính".to_string())?;
    GoiNguon::moi(main_rel, files)
}
