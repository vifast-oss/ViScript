// SPDX-License-Identifier: MIT OR Apache-2.0
//! Đường dẫn, `vis.lock` v4, gói trong `vendor/`/Global Store/`path+` và vị trí `dòng:cột`.

use std::path::{Path, PathBuf};

use vis_hir::HItem;
use vis_syntax::{Mode, Span};

use crate::home;
use crate::lock_meta::{
    bam as bam_noi_dung, bam_cay_v2, chuan_hoa as chuan_hoa_noi_dung, doc_lock_cua, kiem_path,
    GoiKhoa, Khoa,
};

pub(super) fn chuan_hoa(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

/// **ST-883** — thư mục thật (không phải symlink). Gốc gói/vendor/store phải qua kiểm này.
fn la_thu_muc_that(p: &Path) -> bool {
    std::fs::symlink_metadata(p)
        .map(|m| m.file_type().is_dir())
        .unwrap_or(false)
}

/// Tối đa **8 bậc cha** tính từ `main_dir` (bậc 0).
const TOI_DA_BAC_CHA: usize = 8;

/// **ST-1020** — trần tệp gói (16 MiB) và số tệp gói (4096) khi đọc/kiểm vendor/store.
const TRAN_TEP_GOI_BYTES: u64 = 16 * 1024 * 1024;
const TRAN_SO_TEP_GOI: usize = 4096;

/// `vis.lock` tại `lock_dir` có được dùng không? Chỉ nhận tệp thường; symlink chỉ được nhận
/// khi đích (sau `canonicalize`) vẫn nằm **trong chính `lock_dir`**.
pub(super) fn co_khoa_hop_le(lock_dir: &Path) -> bool {
    let tep = lock_dir.join("vis.lock");
    let md = match std::fs::symlink_metadata(&tep) {
        Ok(m) => m,
        Err(_) => return false,
    };
    let kieu = md.file_type();
    if !kieu.is_symlink() {
        return kieu.is_file();
    }
    let goc = match std::fs::canonicalize(lock_dir) {
        Ok(p) => p,
        Err(_) => return false,
    };
    let dich = match std::fs::canonicalize(&tep) {
        Ok(p) => p,
        Err(_) => return false,
    };
    dich.strip_prefix(goc).is_ok() && dich.is_file()
}

fn co_repo_git(dir: &Path) -> bool {
    dir.join(".git").symlink_metadata().is_ok()
}

fn la_bien(dir: &Path, home: Option<&Path>) -> bool {
    matches!(home, Some(h) if h == dir) || dir.parent().is_none()
}

/// Tìm gốc `vis.lock` bằng parent-walk có biên (8 bậc, `.git`, `$HOME`, gốc ổ đĩa).
pub(super) fn tim_goc_khoa(main_dir: &Path) -> PathBuf {
    let goc = match std::fs::canonicalize(main_dir) {
        Ok(p) => p,
        Err(_) => return main_dir.to_path_buf(),
    };
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| chuan_hoa(Path::new(&h)));

    for (bac, ancestor) in goc.ancestors().enumerate() {
        if co_khoa_hop_le(ancestor) {
            return if bac == 0 {
                main_dir.to_path_buf()
            } else {
                ancestor.to_path_buf()
            };
        }
        if co_repo_git(ancestor) {
            break;
        }
        if la_bien(ancestor, home.as_deref()) {
            break;
        }
        if bac >= TOI_DA_BAC_CHA {
            break;
        }
    }
    main_dir.to_path_buf()
}

/// Đường dẫn tương đối của `p` so với `main_dir` (dùng cho tệp nguồn dự án).
pub(super) fn rel_cua(main_dir: &Path, goc_khoa: &Path, p: &Path) -> String {
    let c = chuan_hoa(p);
    if !c.is_absolute() {
        return c.to_string_lossy().replace('\\', "/");
    }
    let goc = chuan_hoa(main_dir);
    if let Ok(r) = c.strip_prefix(&goc) {
        return r.to_string_lossy().replace('\\', "/");
    }
    let _ = goc_khoa;
    let bc: Vec<_> = goc.components().collect();
    let bp: Vec<_> = c.components().collect();
    let mut chung = 0usize;
    while chung < bc.len() && chung < bp.len() && bc[chung] == bp[chung] {
        chung += 1;
    }
    let mut out = PathBuf::new();
    for _ in chung..bc.len() {
        out.push("..");
    }
    for comp in &bp[chung..] {
        out.push(comp.as_os_str());
    }
    if out.as_os_str().is_empty() {
        c.file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default()
    } else {
        out.to_string_lossy().replace('\\', "/")
    }
}

pub(super) fn tim_goc_du_an(main_dir: &Path) -> PathBuf {
    let goc = match std::fs::canonicalize(main_dir) {
        Ok(p) => p,
        Err(_) => main_dir.to_path_buf(),
    };
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| chuan_hoa(Path::new(&h)));
    for (bac, anc) in goc.ancestors().enumerate() {
        if anc.join(".git").symlink_metadata().is_ok() || co_khoa_hop_le(anc) {
            return anc.to_path_buf();
        }
        if la_bien(anc, home.as_deref()) || bac >= TOI_DA_BAC_CHA {
            break;
        }
    }
    goc.parent()
        .map(Path::to_path_buf)
        .filter(|p| p.parent().is_some())
        .unwrap_or(goc)
}

pub(super) fn thong_diep_thieu_goi(ten: &str, ver: &str) -> String {
    format!("chưa có gói `{ten}@{ver}` trong `vendor/` hay Global Store — chạy `vis sync`")
}

/// Đọc `vis.lock` v4 của gốc khoá.
pub(super) fn doc_khoa_v4(goc_khoa: &Path) -> Result<Khoa, String> {
    if !co_khoa_hop_le(goc_khoa) {
        return Ok(Khoa::default());
    }
    doc_lock_cua(goc_khoa)
}

/// Đang chạy bên trong `.visb` đã giải nén? Khi đó `vendor/` là bản chụp offline của mọi
/// phụ thuộc (kể cả `path+`) và phải thắng cây `path` ngoài gói.
fn dang_trong_bundle(goc_khoa: &Path) -> bool {
    let Some(root) = std::env::var_os("VIS_BUNDLE_ROOT") else {
        return false;
    };
    let Ok(a) = std::fs::canonicalize(goc_khoa) else {
        return false;
    };
    let Ok(b) = std::fs::canonicalize(Path::new(&root)) else {
        return false;
    };
    a == b
}

/// Thư mục gói: `path+` ⇒ cây nguồn live-read; còn lại `./vendor/<name>@<ver>/` nếu có,
/// ngược lại Global Store `$VIS_HOME/store/pkg/<name>@<ver>-<tree16>/`.
pub(super) fn goc_goi_dir(goc_khoa: &Path, g: &GoiKhoa) -> Result<PathBuf, String> {
    let vendor = goc_khoa
        .join("vendor")
        .join(format!("{}@{}", g.name, g.version));
    if let Some(p) = g.source.strip_prefix("path+") {
        if dang_trong_bundle(goc_khoa) && la_thu_muc_that(&vendor) {
            return Ok(chuan_hoa(&vendor));
        }
        let dir = goc_khoa.join(Path::new(p));
        if !dir.exists() {
            if la_thu_muc_that(&vendor) {
                return Ok(chuan_hoa(&vendor));
            }
            return Err(format!(
                "phụ thuộc `path` {} của `{}@{}` không tồn tại",
                dir.display(),
                g.name,
                g.version
            ));
        }
        if !la_thu_muc_that(&dir) {
            return Err(format!(
                "phụ thuộc `path` {} của `{}@{}` không phải thư mục thật (hoặc là symlink)",
                dir.display(),
                g.name,
                g.version
            ));
        }
        return Ok(chuan_hoa(&dir));
    }
    if la_thu_muc_that(&vendor) {
        return Ok(chuan_hoa(&vendor));
    }
    let Some(tree) = g.tree_sha256.as_deref() else {
        return Err(format!(
            "`{}@{}` thiếu `tree_sha256` trong `vis.lock` — tạo lại bằng `vis sync`",
            g.name, g.version
        ));
    };
    let kho = home::duong_kho(&g.name, &g.version, tree);
    if la_thu_muc_that(&kho) {
        return Ok(chuan_hoa(&kho));
    }
    Err(thong_diep_thieu_goi(&g.name, &g.version))
}

/// Liệt kê tệp thường dưới thư mục gói (đường dẫn tương đối `/`, sắp byte), bỏ `.vis-tree.sha256`.
/// Gặp symlink/thiết bị lạ ⇒ lỗi (chặn thoát biên).
pub(super) fn liet_ke_tep(root: &Path) -> Result<Vec<String>, String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        let rd = std::fs::read_dir(dir)
            .map_err(|e| format!("không đọc được thư mục `{}`: {e}", dir.display()))?;
        let mut ds: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        ds.sort();
        for p in ds {
            let meta = std::fs::symlink_metadata(&p)
                .map_err(|e| format!("không đọc được `{}`: {e}", p.display()))?;
            let ft = meta.file_type();
            if ft.is_symlink() {
                return Err(format!(
                    "`{}` là symlink — không nhận trong gói",
                    p.display()
                ));
            }
            let rel = p
                .strip_prefix(base)
                .map_err(|_| format!("đường dẫn `{}` ngoài gói", p.display()))?
                .to_string_lossy()
                .replace('\\', "/");
            if ft.is_dir() {
                walk(base, &p, out)?;
            } else if ft.is_file() {
                if rel == ".vis-tree.sha256" {
                    continue;
                }
                if out.len() >= TRAN_SO_TEP_GOI {
                    return Err(format!(
                        "gói vượt trần {} tệp tại `{}`",
                        TRAN_SO_TEP_GOI,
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

/// **ST-1122** — mở O_NONBLOCK trên Unix để khe symlink_metadata→open không treo FIFO.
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
fn mo_tep_goi(p: &Path) -> std::io::Result<std::fs::File> {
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
fn mo_tep_goi(p: &Path) -> std::io::Result<std::fs::File> {
    std::fs::File::open(p)
}

/// **ST-1020** — đọc tệp thường trong gói có trần byte (chống OOM/TOCTOU metadata).
/// **ST-1122**: kiểm lại loại/cỡ trên handle sau khi mở.
fn doc_tep_co_tran(p: &Path) -> Result<Vec<u8>, std::io::Error> {
    use std::io::Read;
    let md = std::fs::symlink_metadata(p)?;
    if !md.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "không phải tệp thường",
        ));
    }
    if md.len() > TRAN_TEP_GOI_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "vượt trần tệp gói",
        ));
    }
    let f = mo_tep_goi(p)?;
    let md2 = f.metadata()?;
    if !md2.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "không phải tệp thường",
        ));
    }
    if md2.len() > TRAN_TEP_GOI_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "vượt trần tệp gói",
        ));
    }
    let mut bytes = Vec::new();
    f.take(TRAN_TEP_GOI_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > TRAN_TEP_GOI_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "vượt trần tệp gói",
        ));
    }
    Ok(bytes)
}

/// Đọc một tệp trong gói và chuẩn hoá nội dung.
pub(super) fn doc_tep_goi_moi(
    root: &Path,
    relpath: &str,
) -> Result<String, (&'static vis_diag::Code, String)> {
    kiem_path(relpath).map_err(|e| (&vis_diag::MODULE_CODES[5], e))?;
    let full = root.join(relpath);
    let md = std::fs::symlink_metadata(&full).map_err(|e| {
        (
            &vis_diag::MODULE_CODES[5],
            format!("không đọc được `{relpath}` của gói: {e}"),
        )
    })?;
    if !md.file_type().is_file() {
        return Err((
            &vis_diag::MODULE_CODES[5],
            format!("`{relpath}` của gói không phải tệp thường (hoặc là symlink)"),
        ));
    }
    let goc = std::fs::canonicalize(root).ok();
    let that = std::fs::canonicalize(&full).ok();
    if let (Some(g), Some(t)) = (goc, that) {
        if !t.starts_with(&g) {
            return Err((
                &vis_diag::MODULE_CODES[5],
                format!("`{relpath}` của gói thoát biên thư mục gốc"),
            ));
        }
    }
    let bytes = doc_tep_co_tran(&full).map_err(|e| {
        (
            &vis_diag::MODULE_CODES[5],
            format!("không đọc được `{relpath}` của gói: {e}"),
        )
    })?;
    chuan_hoa_noi_dung(&bytes).map_err(|e| (&vis_diag::MODULE_CODES[5], e))
}

/// Kiểm toàn vẹn cây gói theo `tree_sha256` (Merkle `vispkg2`). Trả lỗi mã `VS0707` khi lệch.
pub(super) fn kiem_cay_goi(
    root: &Path,
    goi: &GoiKhoa,
) -> Result<(), (&'static vis_diag::Code, String)> {
    let Some(mong) = goi.tree_sha256.as_deref() else {
        return Ok(());
    };
    let ds = liet_ke_tep(root).map_err(|e| (&vis_diag::MODULE_CODES[5], e))?;
    let mut cap = Vec::with_capacity(ds.len());
    for rel in ds {
        let bytes = doc_tep_co_tran(&root.join(&rel)).map_err(|e| {
            (
                &vis_diag::MODULE_CODES[5],
                format!(
                    "không đọc được `{rel}` của gói `{}@{}`: {e}",
                    goi.name, goi.version
                ),
            )
        })?;
        let text = chuan_hoa_noi_dung(&bytes).map_err(|e| {
            (
                &vis_diag::MODULE_CODES[5],
                format!("`{rel}` của gói `{}@{}`: {e}", goi.name, goi.version),
            )
        })?;
        cap.push((rel, bam_noi_dung(&text)));
    }
    let thuc = bam_cay_v2(&cap);
    if thuc != mong {
        return Err((
            &vis_diag::MODULE_CODES[6],
            format!(
                "gói `{}@{}` bị sửa: `tree_sha256` lệch vis.lock (VS0707)",
                goi.name, goi.version
            ),
        ));
    }
    Ok(())
}

/// Ứng viên tệp theo chế độ: `.vish` trước ở chế độ lệnh, `.vis` trước ở chế độ script.
pub(super) fn ung_vien(goc: &Path, ten: &str, mode: Mode) -> Vec<PathBuf> {
    let base = goc.join(ten);
    if ten.ends_with(".vis") || ten.ends_with(".vish") {
        return vec![base];
    }
    let (a, b) = if mode == Mode::Command {
        ("vish", "vis")
    } else {
        ("vis", "vish")
    };
    vec![base.with_extension(a), base.with_extension(b)]
}

/// Vị trí `dòng:cột` (cột theo scalar, tab = 4 như `lower`).
pub fn vi_tri(text: &str, span: Span) -> (u32, u32) {
    let mut line = 1u32;
    let mut col = 1u32;
    for (i, c) in text.char_indices() {
        if i >= span.start {
            break;
        }
        match c {
            '\n' => {
                line += 1;
                col = 1;
            }
            '\t' => col += 4,
            _ => col += 1,
        }
    }
    (line, col)
}

pub(super) fn span_cua(it: &HItem) -> Span {
    match it {
        HItem::Fn(f) => f.span,
        HItem::Rec(r) => r.span,
        HItem::Enum(e) => e.span,
        HItem::Alias(a) => a.span,
        HItem::Extern(e) => e.span,
        HItem::Const(c) => c.span,
        HItem::Use(u) => u.span,
        HItem::Trait(t) => t.span,
        HItem::Impl(i) => i.span,
    }
}

// ===========================================================================
// Unit test cho bốn điều kiện dừng của parent-walk (ST-391b giữ nguyên).
// ===========================================================================

#[cfg(test)]
mod tests_tim_goc_khoa {
    use super::{co_khoa_hop_le, la_bien, tim_goc_khoa};
    use std::path::{Path, PathBuf};

    fn tmp(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let d =
            std::env::temp_dir().join(format!("vis-lock-walk-{tag}-{}-{}", std::process::id(), n));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("thư mục tạm");
        d
    }

    fn ghi(p: &Path) {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).expect("mkdir");
        }
        std::fs::write(p, "lock_version = 4\n").expect("ghi lock");
    }

    fn symlink(tu: &Path, den: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(tu, den).expect("symlink");
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(tu, den).expect("symlink");
    }

    #[test]
    fn lock_tai_main_dir_giu_nguyen() {
        let d = tmp("tai-main");
        ghi(&d.join("vis.lock"));
        let raw = d.join(".");
        assert_eq!(tim_goc_khoa(&raw), raw);
        assert!(co_khoa_hop_le(&d));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lock_cha_bac_2_3() {
        let d = tmp("cha-3");
        ghi(&d.join("vis.lock"));
        let app = d.join("a").join("b").join("c");
        std::fs::create_dir_all(&app).expect("mkdir");
        assert_eq!(tim_goc_khoa(&app), std::fs::canonicalize(&d).unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn dung_tai_git_khong_leo_qua() {
        let ngoai = tmp("ngoai-git");
        ghi(&ngoai.join("vis.lock"));
        let repo = ngoai.join("repo");
        std::fs::create_dir_all(repo.join(".git")).expect("mkdir .git");
        let app = repo.join("src").join("app");
        std::fs::create_dir_all(&app).expect("mkdir app");
        assert_eq!(tim_goc_khoa(&app), app, "không leo qua .git");
        let _ = std::fs::remove_dir_all(&ngoai);
    }

    #[test]
    fn symlink_thoat_bien_bi_tu_choi() {
        let ngoai = tmp("dich-symlink");
        ghi(&ngoai.join("vis.lock"));
        let repo = tmp("symlink-repo");
        std::fs::create_dir_all(repo.join(".git")).expect("mkdir .git");
        let app = repo.join("app");
        std::fs::create_dir_all(&app).expect("mkdir app");
        symlink(&ngoai.join("vis.lock"), &app.join("vis.lock"));
        assert!(!co_khoa_hop_le(&app), "symlink thoát biên phải bị loại");
        assert_eq!(tim_goc_khoa(&app), app);
        let _ = std::fs::remove_dir_all(&ngoai);
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn tran_8_bac_cha() {
        let base = tmp("tran-8");
        ghi(&base.join("vis.lock"));
        let mut p = base.clone();
        let mut cac: Vec<PathBuf> = Vec::new();
        for i in 1..=9 {
            p = p.join(format!("d{i}"));
            std::fs::create_dir_all(&p).expect("mkdir");
            cac.push(p.clone());
        }
        assert_eq!(tim_goc_khoa(&cac[8]), cac[8]);
        assert_eq!(tim_goc_khoa(&cac[7]), std::fs::canonicalize(&base).unwrap());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn goc_symlink_va_doc_tep_thoat_bien_bi_tu_choi() {
        use super::{doc_tep_goi_moi, liet_ke_tep};
        let base = tmp("root-symlink");
        let that = base.join("that");
        std::fs::create_dir_all(&that).unwrap();
        std::fs::write(that.join("a.vis"), "fn main():\n    pass\n").unwrap();
        let link = base.join("link");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&that, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_dir(&that, &link).unwrap();
        if link.exists() {
            assert!(liet_ke_tep(&link).is_err(), "root symlink phải bị từ chối");
        }
        assert!(doc_tep_goi_moi(&that, "../vis.toml").is_err());
        assert!(doc_tep_goi_moi(&that, "a.vis").is_ok());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn st1020_doc_tep_goi_chan_qua_tran() {
        use super::{doc_tep_co_tran, TRAN_TEP_GOI_BYTES};
        let d = tmp("tran-tep");
        std::fs::write(d.join("nho.vis"), b"ok").unwrap();
        assert_eq!(doc_tep_co_tran(&d.join("nho.vis")).unwrap(), b"ok");
        let f = std::fs::File::create(d.join("lon.vis")).unwrap();
        f.set_len(TRAN_TEP_GOI_BYTES + 1).unwrap();
        assert!(doc_tep_co_tran(&d.join("lon.vis")).is_err());
        #[cfg(unix)]
        {
            let fifo = d.join("fifo.vis");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            assert!(doc_tep_co_tran(&fifo).is_err());
            let f = super::mo_tep_goi(&fifo).expect("O_NONBLOCK phải trả ngay");
            assert!(!f.metadata().unwrap().file_type().is_file());
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn bien_home_va_goc() {
        let home = Path::new("/home/ps");
        assert!(la_bien(home, Some(home)));
        assert!(la_bien(Path::new("/"), None));
        assert!(!la_bien(Path::new("/home/ps/app"), Some(home)));
    }
}
