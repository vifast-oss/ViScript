// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.1)** — Global Store bất biến `$VIS_HOME/store/pkg/<name>@<ver>-<tree16>/`
//! ghi nguyên tử (`store/tmp/<pid>-<rand>` → `rename`), Merkle `vispkg2`, `.vis-tree.sha256`,
//! quyền chỉ đọc. Mọi gói ViScript chỉ cần `vis.toml` (bỏ hoàn toàn `manifest.json`).

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use vis_loader::home;
use vis_loader::lock_meta::{bam as bam_noi_dung, bam_cay_v2, chuan_hoa, kiem_path};

use super::archive;
use super::vis_toml::{doc_toml_co_tran, parse_vis_toml, DepToml};

/// Một tệp đã chuẩn hoá trong gói.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TepGoi {
    pub path: String,
    pub sha256: String,
    pub noi_dung: String,
}

/// Nội dung đầy đủ của một gói ViScript (từ thư mục nguồn / archive / store).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoiNoiDung {
    pub name: String,
    pub version: String,
    pub entry: String,
    pub deps: BTreeMap<String, DepToml>,
    pub files: Vec<TepGoi>,
    /// Merkle `vispkg2` trên các tệp (không gồm `.vis-tree.sha256`).
    pub tree_sha256: String,
}

impl GoiNoiDung {
    /// Đọc một thư mục gói chứa `vis.toml` + mã nguồn; chuẩn hoá mọi tệp UTF-8.
    pub fn tu_thu_muc(root: &Path, entry_override: Option<&str>) -> Result<Self, String> {
        if !la_thu_muc_that(root) {
            return Err(format!(
                "`{}` không phải thư mục gói thật (hoặc là symlink)",
                root.display()
            ));
        }
        let toml_path = root.join("vis.toml");
        let src = doc_toml_co_tran(&toml_path)?;
        let t = parse_vis_toml(&src).map_err(|e| format!("{}: {e}", toml_path.display()))?;
        if t.name.is_empty() {
            return Err(format!("`{}` thiếu `[package]`", toml_path.display()));
        }
        let entry = match entry_override {
            Some(e) => {
                kiem_path(e)?;
                e.to_string()
            }
            None => t
                .entry
                .clone()
                .or_else(|| {
                    ["src/main.vis", "main.vis", "src/lib.vis", "lib.vis"]
                        .into_iter()
                        .find(|c| root.join(c).is_file())
                        .map(str::to_string)
                })
                .ok_or_else(|| {
                    format!(
                        "gói `{}` ({}) thiếu entry (thêm `entry` hoặc tạo src/main.vis/src/lib.vis)",
                        t.name,
                        root.display()
                    )
                })?,
        };
        if !root.join(&entry).is_file() {
            return Err(format!(
                "gói `{}`: entry `{entry}` không tồn tại trong {}",
                t.name,
                root.display()
            ));
        }
        let ds = liet_ke_tat(root)?;
        let mut files = Vec::with_capacity(ds.len());
        for rel in ds {
            let full = root.join(&rel);
            let bytes = doc_tep_co_tran(&full, archive::MAX_TAR)?;
            let noi_dung =
                chuan_hoa(&bytes).map_err(|e| format!("`{rel}` của gói `{}`: {e}", t.name))?;
            let sha256 = bam_noi_dung(&noi_dung);
            files.push(TepGoi {
                path: rel,
                sha256,
                noi_dung,
            });
        }
        files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        let cap: Vec<(String, String)> = files
            .iter()
            .map(|f| (f.path.clone(), f.sha256.clone()))
            .collect();
        let tree_sha256 = bam_cay_v2(&cap);
        Ok(GoiNoiDung {
            name: t.name,
            version: t.version,
            entry,
            deps: t.dep_specs,
            files,
            tree_sha256,
        })
    }

    /// **ST-880b** — dựng `GoiNoiDung` từ bản đồ tệp trong archive (đã bóc thư mục gốc nếu cần).
    pub fn tu_tar(
        map: &BTreeMap<String, Vec<u8>>,
        ten_mong: &str,
        ver_mong: &str,
        entry_mong: Option<&str>,
    ) -> Result<Self, String> {
        let Some(toml_b) = map.get("vis.toml") else {
            return Err("archive thiếu `vis.toml`".to_string());
        };
        let src =
            std::str::from_utf8(toml_b).map_err(|e| format!("vis.toml không phải UTF-8: {e}"))?;
        let t = parse_vis_toml(src)?;
        if t.name != ten_mong || t.version != ver_mong {
            return Err(format!(
                "archive khai `{}@{}`, mong đợi `{}@{}`",
                t.name, t.version, ten_mong, ver_mong
            ));
        }
        let entry_thuc = t
            .entry
            .clone()
            .or_else(|| {
                ["src/main.vis", "main.vis", "src/lib.vis", "lib.vis"]
                    .into_iter()
                    .find(|c| map.contains_key(*c))
                    .map(str::to_string)
            })
            .ok_or_else(|| format!("gói `{}` thiếu entry", t.name))?;
        let entry = match entry_mong {
            Some(e) => {
                if e != entry_thuc {
                    return Err(format!(
                        "{}: gói `{}@{}` entry `{e}` lệch vis.toml trong archive (`{entry_thuc}`)",
                        vis_diag::code(707),
                        t.name,
                        t.version
                    ));
                }
                e.to_string()
            }
            None => entry_thuc,
        };
        if !map.contains_key(&entry) {
            return Err(format!(
                "gói `{}`: entry `{entry}` không có trong archive",
                t.name
            ));
        }
        let mut files = Vec::new();
        for (rel, bytes) in map {
            if rel == ".vis-tree.sha256" {
                continue;
            }
            kiem_path(rel)?;
            if let Some(dau) = rel.split('/').next() {
                if matches!(dau, ".git" | ".vis" | "target" | "vendor") {
                    return Err(format!("gói chứa thư mục dành riêng `{dau}` (`{rel}`)"));
                }
            }
            let noi_dung =
                chuan_hoa(bytes).map_err(|e| format!("`{rel}` của `{}`: {e}", t.name))?;
            let sha256 = bam_noi_dung(&noi_dung);
            files.push(TepGoi {
                path: rel.clone(),
                sha256,
                noi_dung,
            });
        }
        files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        let cap: Vec<(String, String)> = files
            .iter()
            .map(|f| (f.path.clone(), f.sha256.clone()))
            .collect();
        let tree_sha256 = bam_cay_v2(&cap);
        Ok(GoiNoiDung {
            name: t.name,
            version: t.version,
            entry,
            deps: t.dep_specs,
            files,
            tree_sha256,
        })
    }

    /// **ST-898** — đối chiếu `entry` trong `vis.lock` với `vis.toml` thật của thư mục gói/gói
    /// đã cài (chặn lock bị sửa trỏ sang tệp khác có sẵn trong gói).
    pub fn kiem_entry(root: &Path, entry_mong: &str) -> Result<(), String> {
        let toml_path = root.join("vis.toml");
        let src = doc_toml_co_tran(&toml_path)?;
        let t = parse_vis_toml(&src).map_err(|e| format!("{}: {e}", toml_path.display()))?;
        let entry_thuc = t
            .entry
            .clone()
            .or_else(|| {
                ["src/main.vis", "main.vis", "src/lib.vis", "lib.vis"]
                    .into_iter()
                    .find(|c| root.join(c).is_file())
                    .map(str::to_string)
            })
            .ok_or_else(|| {
                format!(
                    "gói `{}` ({}) thiếu entry trong vis.toml",
                    t.name,
                    root.display()
                )
            })?;
        if entry_thuc != entry_mong {
            return Err(format!(
                "{}: gói `{}@{}` entry trong vis.lock `{entry_mong}` lệch vis.toml (`{entry_thuc}`)",
                vis_diag::code(707),
                t.name,
                t.version
            ));
        }
        Ok(())
    }

    /// Đọc lại thư mục đã cài/bé để kiểm toàn vẹn.
    pub fn tu_thu_muc_da_cai(
        root: &Path,
        name: &str,
        version: &str,
        entry: &str,
    ) -> Result<Self, String> {
        Self::kiem_entry(root, entry)?;
        let ds = liet_ke_tat(root)?;
        let mut files = Vec::new();
        for rel in ds {
            let bytes = doc_tep_co_tran(&root.join(&rel), archive::MAX_TAR)
                .map_err(|e| format!("không đọc được `{rel}` trong `{}`: {e}", root.display()))?;
            let noi_dung = chuan_hoa(&bytes)?;
            let sha256 = bam_noi_dung(&noi_dung);
            files.push(TepGoi {
                path: rel,
                sha256,
                noi_dung,
            });
        }
        files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        let cap: Vec<(String, String)> = files
            .iter()
            .map(|f| (f.path.clone(), f.sha256.clone()))
            .collect();
        let tree_sha256 = bam_cay_v2(&cap);
        Ok(GoiNoiDung {
            name: name.to_string(),
            version: version.to_string(),
            entry: entry.to_string(),
            deps: BTreeMap::new(),
            files,
            tree_sha256,
        })
    }
}

/// **ST-883** — thư mục thật, không phải symlink.
fn la_thu_muc_that(p: &Path) -> bool {
    std::fs::symlink_metadata(p)
        .map(|m| m.file_type().is_dir())
        .unwrap_or(false)
}

/// **ST-1056** — đọc tệp gói có trần `max` byte (16 MiB): chỉ tệp thường/không symlink,
/// kiểm trước khi mở để FIFO không treo, kiểm lại trên handle và đọc `take(max+1)`.
pub(super) fn doc_tep_co_tran(p: &Path, max: usize) -> Result<Vec<u8>, String> {
    // **ST-1171**: helper fsio chung (O_NONBLOCK + kiểm handle + trần), từ chối symlink.
    vis_core::host::fsio::doc_tep_thuong_co_tran(p, max as u64, true).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            let msg = e.to_string();
            if msg == "không phải tệp thường" {
                return format!("`{}` không phải tệp thường (hoặc là symlink)", p.display());
            }
            if msg.starts_with("vượt trần ") {
                return format!("`{}` vượt trần {} byte", p.display(), max);
            }
        }
        format!("không đọc được `{}`: {e}", p.display())
    })
}

/// Liệt kê an toàn mọi tệp thường của thư mục gói (bỏ `.vis-tree.sha256`, `.git`, `.vis`, `target`).
pub fn liet_ke_tat(root: &Path) -> Result<Vec<String>, String> {
    if !la_thu_muc_that(root) {
        return Err(format!(
            "`{}` không phải thư mục gói thật (hoặc là symlink)",
            root.display()
        ));
    }
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        let rd = std::fs::read_dir(dir)
            .map_err(|e| format!("không đọc được thư mục `{}`: {e}", dir.display()))?;
        // **ST-1108**: duyệt streaming, không collect+sort cả thư mục trước khi áp trần;
        // đầu ra cuối vẫn được sắp theo byte tại cuối hàm.
        for e in rd.flatten() {
            let p = e.path();
            let meta = std::fs::symlink_metadata(&p)
                .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
            let ft = meta.file_type();
            let ten = p
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            if ft.is_symlink() {
                return Err(format!(
                    "`{}` là symlink — không nhận trong gói",
                    p.display()
                ));
            }
            if ft.is_dir() {
                if dir == base && matches!(ten.as_str(), ".git" | ".vis" | "target" | "vendor") {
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
                if out.len() >= archive::MAX_TEP {
                    return Err(format!(
                        "gói vượt trần {} tệp tại `{}`",
                        archive::MAX_TEP,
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
    let mut out = Vec::new();
    walk(root, root, &mut out)?;
    out.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    Ok(out)
}

static DEM_TMP: AtomicU64 = AtomicU64::new(0);

fn chmod(p: &Path, mode: u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    {
        let _ = (p, mode);
    }
}

/// Ghi gói vào Global Store nguyên tử + chỉ đọc. Nếu đích đã tồn tại ⇒ dùng ngay đích.
/// **ST-883** — marker `.vis-tree.sha256` có khớp `tree_mong`? Dùng phân biệt thư mục
/// dựng dở (được tự lành) với gói bị sửa nội dung (phải báo `VS0707`).
pub fn marker_khop(root: &Path, tree_mong: &str) -> bool {
    // **ST-1057**: marker chỉ 64 hex + newline; đọc có trần thay vì `read_to_string` mở.
    doc_tep_co_tran(&root.join(".vis-tree.sha256"), 4096)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map(|s| s.trim() == tree_mong)
        .unwrap_or(false)
}

/// **ST-994** — tạo một thư mục tạm mới độc quyền trong `tmp_root` bằng `create_dir`
/// (không `create_dir_all` trên tên đã trồng sẵn, không đi theo symlink thư mục).
fn tao_tmp_kho_voi_stamp(
    tmp_root: &Path,
    pid: u32,
    n: u64,
    nano: u128,
) -> std::io::Result<PathBuf> {
    let tmp = tmp_root.join(format!("{pid}-{n}-{nano}"));
    std::fs::create_dir(&tmp)?;
    Ok(tmp)
}

pub fn ghi_kho_atomic(g: &GoiNoiDung) -> Result<PathBuf, String> {
    ghi_kho_atomic2(g).map(|(p, _)| p)
}

/// **ST-1015** — ghi tệp mới độc quyền (`create_new`) + `sync_all` trước khi đóng;
/// dùng cho thư mục staging mới tạo của Global Store/vendor (chưa chmod).
pub(super) fn ghi_file_sync(p: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .map_err(|e| format!("lỗi ghi `{}`: {e}", p.display()))?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| format!("lỗi ghi `{}`: {e}", p.display()))
}

/// **ST-896** — như [`ghi_kho_atomic`] nhưng trả thêm cờ `true` chỉ khi chính lời gọi này
/// thắng `rename` tạo thư mục đích (dùng cho rollback chính xác, không TOCTOU).
pub fn ghi_kho_atomic2(g: &GoiNoiDung) -> Result<(PathBuf, bool), String> {
    let _khoa = super::store_lock::khoa_kho()?;
    ghi_kho_atomic2_duoi_khoa(g)
}

/// **ST-1178** — thân `ghi_kho_atomic2` khi caller đã giữ khoá store (tránh tự deadlock).
fn ghi_kho_atomic2_duoi_khoa(g: &GoiNoiDung) -> Result<(PathBuf, bool), String> {
    let dest = home::duong_kho(&g.name, &g.version, &g.tree_sha256);
    if let Ok(md) = std::fs::symlink_metadata(&dest) {
        let ft = md.file_type();
        if ft.is_symlink() {
            return Err(format!(
                "`{}` là symlink trong Global Store — từ chối dùng",
                dest.display()
            ));
        }
        if ft.is_dir() {
            match kiem_thu_muc(&dest, &g.tree_sha256, &g.name, &g.version) {
                Ok(_) => {
                    chan_dir(&dest);
                    return Ok((dest, false));
                }
                Err(e) if marker_khop(&dest, &g.tree_sha256) => return Err(e),
                Err(_) => {
                    // **ST-883**: đích dựng dở/thiếu marker ⇒ tự lành bằng cách xoá rồi ghi lại.
                    xoa_cay(&dest).map_err(|e| {
                        format!(
                            "không dọn được đích hỏng `{}` để tự lành: {e}",
                            dest.display()
                        )
                    })?;
                }
            }
        } else {
            return Err(format!(
                "`{}` đã tồn tại nhưng không phải thư mục gói",
                dest.display()
            ));
        }
    }
    let tmp_root = home::store_tmp();
    std::fs::create_dir_all(&tmp_root)
        .map_err(|e| format!("không tạo được `{}`: {e}", tmp_root.display()))?;
    let mut tmp_chon: Option<PathBuf> = None;
    let mut loi_cuoi: Option<std::io::Error> = None;
    for _ in 0..8 {
        let n = DEM_TMP.fetch_add(1, Ordering::Relaxed);
        let nano = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        match tao_tmp_kho_voi_stamp(&tmp_root, std::process::id(), n, nano) {
            Ok(t) => {
                tmp_chon = Some(t);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => loi_cuoi = Some(e),
            Err(e) => {
                return Err(format!(
                    "không tạo được thư mục tạm trong `{}`: {e}",
                    tmp_root.display()
                ))
            }
        }
    }
    let Some(tmp) = tmp_chon else {
        return Err(format!(
            "không tạo được thư mục tạm duy nhất trong `{}` sau 8 lần thử: {}",
            tmp_root.display(),
            loi_cuoi
                .map(|e| e.to_string())
                .unwrap_or_else(|| "hết tên thử".to_string())
        ));
    };
    let mut da_tao = false;
    let kq = (|| -> Result<(), String> {
        for f in &g.files {
            kiem_path(&f.path)?;
            let p = tmp.join(&f.path);
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)
                    .map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
            }
            // **ST-1015**: sync nội dung trước khi đóng (chống kẹt hash khi mất điện).
            ghi_file_sync(&p, f.noi_dung.as_bytes())?;
            chmod(&p, 0o444);
        }
        ghi_file_sync(
            &tmp.join(".vis-tree.sha256"),
            format!("{}\n", g.tree_sha256).as_bytes(),
        )?;
        chmod(&tmp.join(".vis-tree.sha256"), 0o444);
        if let Some(p) = dest.parent() {
            std::fs::create_dir_all(p)
                .map_err(|e| format!("không tạo được `{}`: {e}", p.display()))?;
        }
        // **ST-1178**: kiểm lại đích ngay trước rename dưới khoá (chống trồng symlink/file).
        if let Ok(md) = std::fs::symlink_metadata(&dest) {
            if md.file_type().is_symlink() || !md.file_type().is_dir() {
                return Err(format!(
                    "`{}` xuất hiện không phải thư mục gói ngay trước rename — từ chối ghi",
                    dest.display()
                ));
            }
        }
        // **ST-1178**: sync thư mục tmp (bền entry con) trước khi đổi tên.
        super::dong_bo_cha(&tmp);
        match std::fs::rename(&tmp, &dest) {
            Ok(()) => {
                da_tao = true;
                // **ST-1015**: fsync thư mục cha sau rename để tên gói bền qua sự cố.
                super::dong_bo_cha(&dest);
                // đánh dấu chỉ đọc SAU rename (rename thư mục cần quyền ghi trên chính nó)
                chan_dir(&dest);
                Ok(())
            }
            Err(_) if dest.is_dir() => {
                // tiến trình khác vừa thắng đua — chỉ chấp nhận nếu đích hợp lệ
                if la_thu_muc_that(&dest)
                    && kiem_thu_muc(&dest, &g.tree_sha256, &g.name, &g.version).is_ok()
                {
                    chan_dir(&dest);
                    Ok(())
                } else {
                    Err(format!(
                        "đích `{}` tồn tại sau đua nhưng không hợp lệ — chạy lại sync",
                        dest.display()
                    ))
                }
            }
            Err(e) => Err(format!(
                "không chuyển được gói vào kho `{}`: {e}",
                dest.display()
            )),
        }
    })();
    if kq.is_err() || tmp.exists() {
        let _ = xoa_cay(&tmp);
    }
    kq?;
    Ok((dest, da_tao))
}

/// **ST-889/ST-1178** — lắp toàn bộ nội dung đã tải vào Global Store; nếu một gói lỗi giữa
/// chừng thì hoàn tác (best-effort) các thư mục **mới tạo trong giao dịch này** (chỉ cây hợp
/// lệ đúng tree, không đụng gói đã tồn tại trước đó). Chỉ gọi khi caller đã giữ khoá store
/// (`cai_va_ghi_lock`).
pub(super) fn cai_noi_dung_duoi_khoa(kq: &super::nguon::KetQuaGiai) -> Result<(), String> {
    let mut da_tao: Vec<(PathBuf, String, String, String)> = Vec::new();
    let mut ket: Result<(), String> = Ok(());
    for g in &kq.khoa.goi {
        if g.source.starts_with("path+") {
            continue;
        }
        let Some(nd) = kq.noi_dung.iter().find(|n| {
            n.name == g.name
                && n.version == g.version
                && (g.tree_sha256.is_none()
                    || g.tree_sha256.as_deref() == Some(n.tree_sha256.as_str()))
        }) else {
            ket = Err(format!(
                "thiếu nội dung đã tải cho `{}@{}`",
                g.name, g.version
            ));
            break;
        };
        if let Some(t) = &g.tree_sha256 {
            if t != &nd.tree_sha256 {
                ket = Err(format!(
                    "{}: {}@{} tree_sha256 lệch khi lắp (`{}` vs `{t}`)",
                    vis_diag::code(707),
                    g.name,
                    g.version,
                    nd.tree_sha256
                ));
                break;
            }
        }
        match ghi_kho_atomic2_duoi_khoa(nd) {
            Ok((dest, moi_tao)) => {
                if moi_tao {
                    da_tao.push((
                        dest,
                        nd.tree_sha256.clone(),
                        g.name.clone(),
                        g.version.clone(),
                    ));
                }
            }
            Err(e) => {
                ket = Err(e);
                break;
            }
        }
    }
    if let Err(e) = ket {
        for (dest, tree, name, ver) in da_tao.iter().rev() {
            let ok = std::fs::symlink_metadata(dest)
                .map(|m| m.file_type().is_dir() && !m.file_type().is_symlink())
                .unwrap_or(false);
            if ok && kiem_thu_muc(dest, tree, name, ver).is_ok() {
                let _ = xoa_cay(dest);
            }
        }
        return Err(e);
    }
    Ok(())
}

pub(super) fn chan_dir(dir: &Path) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let ft = std::fs::symlink_metadata(&p).map(|m| m.file_type());
            if ft.as_ref().map(|f| f.is_dir()).unwrap_or(false) {
                chan_dir(&p);
            } else if ft.as_ref().map(|f| f.is_file()).unwrap_or(false) {
                chmod(&p, 0o444);
            }
        }
    }
    chmod(dir, 0o555);
}

/// Xoá cây/symlink an toàn kể cả thư mục chỉ đọc (dùng cho GC / dọn tmp / đổi vendor).
pub fn xoa_cay(p: &Path) -> std::io::Result<()> {
    let meta = match std::fs::symlink_metadata(p) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if meta.file_type().is_symlink() {
        return std::fs::remove_file(p);
    }
    if meta.file_type().is_dir() {
        chmod(p, 0o755);
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                let _ = xoa_cay(&e.path());
            }
        }
        std::fs::remove_dir_all(p)
    } else {
        chmod(p, 0o644);
        std::fs::remove_file(p)
    }
}

/// Kiểm toàn vẹn thư mục gói theo `tree_sha256` + `.vis-tree.sha256` (nếu có).
pub fn kiem_thu_muc(
    root: &Path,
    tree_mong: &str,
    name: &str,
    version: &str,
) -> Result<usize, String> {
    if !la_thu_muc_that(root) {
        return Err(format!(
            "`{}@{}`: `{}` không phải thư mục thật (hoặc là symlink)",
            name,
            version,
            root.display()
        ));
    }
    let marker = doc_tep_co_tran(&root.join(".vis-tree.sha256"), 4096)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(|| {
            format!(
                "`{}@{}`: thiếu `.vis-tree.sha256` trong `{}`",
                name,
                version,
                root.display()
            )
        })?;
    if marker.trim() != tree_mong {
        return Err(format!(
            "`{}@{}`: `.vis-tree.sha256` lệch vis.lock",
            name, version
        ));
    }
    let ds = liet_ke_tat(root)?;
    let mut cap = Vec::with_capacity(ds.len());
    for rel in &ds {
        let bytes = doc_tep_co_tran(&root.join(rel), archive::MAX_TAR)
            .map_err(|e| format!("không đọc được `{rel}` của `{name}@{version}`: {e}"))?;
        let text = chuan_hoa(&bytes)?;
        cap.push((rel.clone(), bam_noi_dung(&text)));
    }
    let thuc = bam_cay_v2(&cap);
    if thuc != tree_mong {
        return Err(format!(
            "`{name}@{version}` bị sửa: `tree_sha256` lệch vis.lock (VS0707)"
        ));
    }
    Ok(ds.len())
}

/// Đường dẫn tương đối `to` so với `from` (dùng `/`, có `..` nếu cần).
pub fn duong_tuong_doi(from: &Path, to: &Path) -> String {
    let f = std::fs::canonicalize(from).unwrap_or_else(|_| from.to_path_buf());
    let t = std::fs::canonicalize(to).unwrap_or_else(|_| to.to_path_buf());
    let fc: Vec<Component> = f.components().collect();
    let tc: Vec<Component> = t.components().collect();
    let mut i = 0;
    while i < fc.len() && i < tc.len() && fc[i] == tc[i] {
        i += 1;
    }
    let mut out: Vec<String> = Vec::new();
    for _ in i..fc.len() {
        out.push("..".to_string());
    }
    for c in &tc[i..] {
        out.push(c.as_os_str().to_string_lossy().to_string());
    }
    if out.is_empty() {
        ".".to_string()
    } else {
        out.join("/")
    }
}

/// **ST-896** — mã hoá dòng `known-roots` chứa newline/CR hoặc bị trim khác đi bằng `hex:`.
fn ma_hoa_dong(dong: &str) -> String {
    if dong.contains(['\n', '\r']) || dong != dong.trim() {
        format!("hex:{}", crate::pkg_sig::hex_ma(dong.as_bytes()))
    } else {
        dong.to_string()
    }
}

/// **ST-896** — giải mã danh sách dòng `known-roots` (tương thích dòng thường cũ).
fn giai_ma_cac_dong(txt: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in txt.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(h) = t.strip_prefix("hex:") {
            if h.is_empty() || h.len() % 2 != 0 {
                continue;
            }
            if let Ok(b) = crate::pkg_sig::hex_giai(h, h.len() / 2) {
                if let Ok(s) = String::from_utf8(b) {
                    if !s.is_empty() {
                        out.push(s);
                    }
                }
            }
        } else {
            out.push(t.to_string());
        }
    }
    out
}

/// **ST-883** — ghi nhớ dự án đã dùng Global Store để `gc` giữ gói còn được tham chiếu.
/// **ST-1190 (VD-927 #4)**: lấy khoá store để không đua đọc-nối với GC/tiến trình khác;
/// best-effort (lỗi khoá thì bỏ qua, không làm hỏng lệnh gọi).
pub fn ghi_nhan_goc_du_an(goc: &Path) -> Result<(), String> {
    let _khoa = super::store_lock::khoa_kho()?;
    ghi_nhan_goc_du_an_duoi_khoa(goc);
    Ok(())
}

/// Như [`ghi_nhan_goc_du_an`] khi caller **đã** giữ khoá store (tránh lấy khoá lồng).
pub(super) fn ghi_nhan_goc_du_an_duoi_khoa(goc: &Path) {
    let canon = std::fs::canonicalize(goc).unwrap_or_else(|_| goc.to_path_buf());
    ghi_nhan_goc_vao(&home::store_known_roots(), &canon.to_string_lossy());
}

/// **ST-1014**: ghi một dòng vào tệp known-roots, từ chối nếu đích là symlink
/// (không ghi xuyên link trồng sẵn — đồng bộ bất biến ST-994/1002).
fn ghi_nhan_goc_vao(p: &Path, raw: &str) {
    if let Ok(md) = std::fs::symlink_metadata(p) {
        if md.file_type().is_symlink() || !md.file_type().is_file() {
            return;
        }
    }
    if let Ok(b) = doc_tep_co_tran(p, 1024 * 1024) {
        if let Ok(txt) = String::from_utf8(b) {
            if giai_ma_cac_dong(&txt).iter().any(|x| x == raw) {
                return;
            }
        }
    }
    let dong = ma_hoa_dong(raw);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
    {
        let _ = writeln!(f, "{dong}");
    }
}

/// Đọc danh sách gốc dự án đã biết.
pub fn doc_goc_du_an() -> Vec<PathBuf> {
    doc_tep_co_tran(&home::store_known_roots(), 1024 * 1024)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map(|t| {
            giai_ma_cac_dong(&t)
                .into_iter()
                .map(PathBuf::from)
                .collect()
        })
        .unwrap_or_default()
}

/// **ST-1178** — lắp store + ghi `vis.lock` trong cùng khoá store để GC không thể xoá gói
/// mới lắp trước khi lock dự án trỏ tới. Nếu `ghi_lock` lỗi, gói mới vẫn nằm trong store
/// (bất biến, không nguy hại; GC dọn khi không còn lock tham chiếu).
pub(super) fn cai_va_ghi_lock(
    cwd: &Path,
    kq: &super::nguon::KetQuaGiai,
    ghi_lock: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let _khoa = super::store_lock::khoa_kho()?;
    cai_noi_dung_duoi_khoa(kq)?;
    ghi_lock(cwd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st896_known_roots_ma_hoa_hex_duong_dan_dac_biet() {
        for raw in ["/tmp/du\nan", "/tmp/du\ran", "  /tmp/co-khoang-trang  "] {
            let dong = ma_hoa_dong(raw);
            assert!(dong.starts_with("hex:"), "{raw:?} -> {dong}");
            assert!(!dong.contains('\n') && !dong.contains('\r'));
            let txt = format!("{dong}\n/duong/thuong\nhex:zz\nhex:0\n");
            let ds = giai_ma_cac_dong(&txt);
            assert_eq!(ds, vec![raw.to_string(), "/duong/thuong".to_string()]);
        }
        assert_eq!(ma_hoa_dong("/a/b"), "/a/b");
        assert_eq!(ma_hoa_dong(""), "");
        assert_eq!(
            giai_ma_cac_dong("hex:\n/a\nhex:62\n"),
            vec!["/a".to_string(), "b".to_string()]
        );
        assert!(giai_ma_cac_dong("hex:").is_empty());
    }
}

#[cfg(test)]
mod tests_st994 {
    use super::*;

    #[test]
    fn tao_tmp_kho_voi_stamp_khong_di_theo_symlink() {
        let d = std::env::temp_dir().join(format!("vis-st994-kho-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let nan_nhan = d.join("nan_nhan");
        std::fs::create_dir_all(&nan_nhan).unwrap();
        std::fs::write(nan_nhan.join("sentinel"), b"nguyen").unwrap();
        let pid = std::process::id();
        let ten = d.join(format!("{pid}-42-7"));
        #[cfg(unix)]
        std::os::unix::fs::symlink(&nan_nhan, &ten).unwrap();
        #[cfg(not(unix))]
        std::fs::create_dir_all(&ten).unwrap();
        let e = tao_tmp_kho_voi_stamp(&d, pid, 42, 7).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(nan_nhan.join("sentinel")).unwrap(), b"nguyen");
        let tmp = tao_tmp_kho_voi_stamp(&d, pid, 42, 8).unwrap();
        let md = tmp.symlink_metadata().unwrap();
        assert!(md.is_dir() && !md.file_type().is_symlink());
        let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(unix)]
    #[test]
    fn st1014_known_roots_khong_ghi_xuyen_symlink() {
        let d = std::env::temp_dir().join(format!("vis-st1014-kr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let dich = d.join("dich");
        std::fs::write(&dich, b"nguyen").unwrap();
        let p = d.join("known-roots");
        std::os::unix::fs::symlink(&dich, &p).unwrap();
        ghi_nhan_goc_vao(&p, "/tmp/du-an");
        assert_eq!(std::fs::read(&dich).unwrap(), b"nguyen");
        assert!(p.symlink_metadata().unwrap().file_type().is_symlink());
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1015_ghi_file_sync_dung_noi_dung_va_create_new() {
        let d = std::env::temp_dir().join(format!("vis-st1015-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("tep");
        ghi_file_sync(&p, b"abc").expect("ghi lần đầu");
        assert_eq!(std::fs::read(&p).unwrap(), b"abc");
        let e = ghi_file_sync(&p, b"khac").unwrap_err();
        assert!(e.contains("lỗi ghi"), "{e}");
        assert_eq!(std::fs::read(&p).unwrap(), b"abc");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1056_doc_tep_co_tran_tran_va_liet_ke_tat_4096() {
        let d = std::env::temp_dir().join(format!("vis-st1056-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("nho");
        std::fs::write(&p, b"abc").unwrap();
        assert_eq!(doc_tep_co_tran(&p, 3).unwrap(), b"abc");
        assert!(doc_tep_co_tran(&p, 2).unwrap_err().contains("vượt trần"));
        let lon = d.join("lon");
        let f = std::fs::File::create(&lon).unwrap();
        f.set_len(archive::MAX_TAR as u64 + 1).unwrap();
        drop(f);
        let e = doc_tep_co_tran(&lon, archive::MAX_TAR).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
        #[cfg(unix)]
        {
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            assert!(doc_tep_co_tran(&fifo, archive::MAX_TAR)
                .unwrap_err()
                .contains("tệp thường"));
        }
        let pkg = d.join("pkg");
        std::fs::create_dir_all(&pkg).unwrap();
        for i in 0..=archive::MAX_TEP {
            std::fs::write(pkg.join(format!("f{i}")), b"").unwrap();
        }
        let e = liet_ke_tat(&pkg).unwrap_err();
        assert!(e.contains("4096"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1057_marker_co_tran_va_known_roots_fifo() {
        let d = std::env::temp_dir().join(format!("vis-st1057-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(".vis-tree.sha256"), "abc\n").unwrap();
        assert!(marker_khop(&d, "abc"));
        let f = std::fs::File::create(d.join(".vis-tree.sha256")).unwrap();
        f.set_len(1024 * 1024).unwrap();
        drop(f);
        assert!(
            !marker_khop(&d, "abc"),
            "marker quá trần phải coi là không khớp"
        );
        let e = kiem_thu_muc(&d, "abc", "a", "1.0.0").unwrap_err();
        assert!(e.contains("thiếu `.vis-tree.sha256`"), "{e}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileTypeExt;
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            ghi_nhan_goc_vao(&fifo, "/tmp/du-an");
            assert!(fifo.symlink_metadata().unwrap().file_type().is_fifo());
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
