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

/// **ST-1037** — thư mục thật (không phải symlink).
fn la_thu_muc_that(p: &Path) -> bool {
    std::fs::symlink_metadata(p)
        .map(|m| m.file_type().is_dir())
        .unwrap_or(false)
}

/// **ST-1133** — mở O_NONBLOCK Unix để khe metadata→open không treo FIFO.
#[cfg(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
fn mo_doc_bundle(p: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const O_NONBLOCK: i32 = 0o4000;
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    const O_NONBLOCK: i32 = 0x0004;
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(p)
}

#[cfg(not(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
)))]
fn mo_doc_bundle(p: &Path) -> std::io::Result<std::fs::File> {
    std::fs::File::open(p)
}

/// **ST-1037** — đọc tệp khi đóng gói có trần (`take(max+1)`, không tin metadata).
fn doc_co_tran(p: &Path, max: usize) -> Result<Vec<u8>, String> {
    use std::io::Read;
    // **ST-1081**: chặn FIFO/không-phải-tệp-thường trước khi mở (khuôn doc_goi_bytes).
    let md0 = std::fs::metadata(p).map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    if !md0.is_file() {
        return Err(format!("`{}` không phải tệp thường", p.display()));
    }
    let f = mo_doc_bundle(p).map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    let md = f
        .metadata()
        .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    if !md.is_file() || md.len() > max as u64 {
        return Err(format!(
            "`{}` không phải tệp thường hoặc vượt trần {max} byte",
            p.display()
        ));
    }
    let mut b = Vec::new();
    f.take((max as u64) + 1)
        .read_to_end(&mut b)
        .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
    if b.len() > max {
        return Err(format!("`{}` vượt trần {max} byte", p.display()));
    }
    Ok(b)
}

/// **ST-1041** — đọc tệp gốc `vis.toml`/`vis.lock`: vắng ⇒ `Ok(None)`; tồn tại nhưng
/// không phải tệp thường (vd symlink) ⇒ lỗi tường minh, không bỏ qua âm thầm.
fn doc_tep_goc(goc: &Path, ten: &str) -> Result<Option<String>, String> {
    let p = goc.join(ten);
    match std::fs::symlink_metadata(&p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("không đọc được metadata `{ten}`: {e}")),
        Ok(md) if !md.file_type().is_file() => Err(format!(
            "`{ten}` của dự án không phải tệp thường (hoặc là symlink) — không đóng gói"
        )),
        Ok(_) => {
            let bytes = doc_co_tran(&p, 16 * 1024 * 1024).map_err(|e| format!("{ten}: {e}"))?;
            String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| format!("{ten} không phải UTF-8 hợp lệ"))
        }
    }
}

fn liet_ke_gon(root: &Path) -> Result<Vec<String>, String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        let rd = std::fs::read_dir(dir)
            .map_err(|e| format!("không đọc được `{}`: {e}", dir.display()))?;
        // **ST-1108**: streaming per-dir (trần MAX_TEP áp ngay khi gặp tệp vượt), sắp cuối hàm.
        for e in rd.flatten() {
            let p = e.path();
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
                if out.len() >= super::bundle::MAX_TEP {
                    return Err(format!(
                        "gói vượt trần {} tệp tại `{}`",
                        super::bundle::MAX_TEP,
                        p.display()
                    ));
                }
                out.push(rel);
            } else {
                return Err(format!("`{}` không phải tệp thường", p.display()));
            }
        }
        Ok(())
    }
    if !la_thu_muc_that(root) {
        return Err(format!(
            "`{}` không phải thư mục gói thật (hoặc là symlink)",
            root.display()
        ));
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
        let bytes = doc_co_tran(&root.join(rel), super::bundle::MAX_TEP_BYTES)
            .map_err(|e| format!("`{rel}` của `{ten}`: {e}"))?;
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
        if !la_thu_muc_that(&dir) {
            return Err(format!(
                "phụ thuộc `path` `{}` của `{}@{}` không tồn tại hoặc là symlink",
                dir.display(),
                g.name,
                g.version
            ));
        }
        return Ok((chuan_hoa_path(&dir), false));
    }
    let vendor = goc.join("vendor").join(format!("{}@{}", g.name, g.version));
    if la_thu_muc_that(&vendor) {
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
    if la_thu_muc_that(&kho) {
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
    // vis.toml + vis.lock ở gốc khoá (đọc có trần 16 MiB).
    if let Some(text) = doc_tep_goc(&goc, "vis.toml")? {
        them("vis.toml".to_string(), text);
    }
    let lock_p = goc.join("vis.lock");
    if let Some(text) = doc_tep_goc(&goc, "vis.lock")? {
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
                let bytes = doc_co_tran(&root.join(&rel), super::bundle::MAX_TEP_BYTES)
                    .map_err(|e| format!("`{rel}` của `{}@{}`: {e}", g.name, g.version))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1037_doc_co_tran_va_root_symlink() {
        let d = std::env::temp_dir().join(format!("vis-bg-1037-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("tep");
        std::fs::write(&p, b"abc").unwrap();
        assert_eq!(doc_co_tran(&p, 3).unwrap(), b"abc");
        assert!(doc_co_tran(&p, 2).is_err());
        #[cfg(unix)]
        {
            let that = d.join("that");
            std::fs::create_dir_all(&that).unwrap();
            std::fs::write(that.join("a.vis"), b"x").unwrap();
            let link = d.join("link");
            std::os::unix::fs::symlink(&that, &link).unwrap();
            assert!(liet_ke_gon(&link).is_err(), "root symlink phải bị từ chối");
            assert!(liet_ke_gon(&that).is_ok());
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            assert!(doc_co_tran(&fifo, 16).is_err());
            let f = mo_doc_bundle(&fifo).expect("O_NONBLOCK phải trả ngay");
            assert!(!f.metadata().unwrap().is_file());
        }
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1108_liet_ke_gon_tu_choi_thu_muc_rong_vuot_tran() {
        let d = std::env::temp_dir().join(format!("vis-bg-1108-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..=super::super::bundle::MAX_TEP {
            std::fs::write(d.join(format!("f{i}")), b"").unwrap();
        }
        let e = liet_ke_gon(&d).unwrap_err();
        assert!(e.contains("8192"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(unix)]
    #[test]
    fn st1041_doc_tep_goc_tu_choi_symlink_khong_bo_qua_am_tham() {
        let d = std::env::temp_dir().join(format!("vis-bg-1041-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let that = d.join("that");
        std::fs::write(&that, b"abc").unwrap();
        let link = d.join("vis.toml");
        std::os::unix::fs::symlink(&that, &link).unwrap();
        let e = doc_tep_goc(&d, "vis.toml").unwrap_err();
        assert!(e.contains("symlink"), "{e}");
        let _ = std::fs::remove_file(&link);
        std::fs::write(&link, b"x = 1").unwrap();
        assert_eq!(
            doc_tep_goc(&d, "vis.toml").unwrap().as_deref(),
            Some("x = 1")
        );
        assert_eq!(doc_tep_goc(&d, "vis.lock").unwrap(), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
