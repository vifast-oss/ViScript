// SPDX-License-Identifier: MIT OR Apache-2.0
//! Đường dẫn, `vis.lock`, gói cài và vị trí `dòng:cột` — helper thuần của [`super`].

use std::path::{Path, PathBuf};

use vis_diag::MODULE_CODES;
use vis_hir::HItem;
use vis_syntax::{Mode, Span};

use crate::lock_meta::{
    bam as bam_noi_dung, chuan_hoa as chuan_hoa_noi_dung, doc_khoa_cua, GoiKhoa,
};

pub(super) fn chuan_hoa(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

/// **ST-391b (VD-447 §2 / ADR-001)**: tối đa **8 bậc cha** tính từ `main_dir` (bậc 0).
const TOI_DA_BAC_CHA: usize = 8;

/// `vis.lock` tại `lock_dir` có được dùng không? Chỉ nhận **tệp thường**; symlink chỉ được nhận
/// khi đích (sau `canonicalize`) vẫn nằm **trong chính `lock_dir`** — chặn symlink thoát biên.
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
    // Symlink: canonicalize cả gốc lẫn đích rồi bắt buộc đích nằm trong gốc.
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

/// Có `.git` (tệp hoặc thư mục — worktree dùng tệp) tại `dir` không? Dùng `symlink_metadata`
/// để không đi theo symlink: sự tồn tại là đủ để đánh dấu ranh giới repo.
fn co_repo_git(dir: &Path) -> bool {
    dir.join(".git").symlink_metadata().is_ok()
}

/// Chạm `$HOME`/`USERPROFILE` hoặc gốc hệ tệp (không còn cha) — dừng, **không leo qua**.
fn la_bien(dir: &Path, home: Option<&Path>) -> bool {
    matches!(home, Some(h) if h == dir) || dir.parent().is_none()
}

/// **ST-391b (VD-447 §2 / ADR-001)**: tìm gốc `vis.lock` bằng cách đi ngược cha từ `main_dir`
/// qua `ancestors()`, dừng ở điều kiện **sớm nhất**:
/// 1. tệp thường `vis.lock` (không symlink thoát khỏi thư mục chứa) ⇒ dùng thư mục đó;
/// 2. thư mục có `.git` ⇒ đã kiểm `vis.lock` tại đây, không leo vượt gốc repo;
/// 3. trần 8 bậc cha;
/// 4. chạm `$HOME`/`USERPROFILE` hoặc gốc `/`/ổ đĩa ⇒ đã kiểm tại đây, không leo qua.
///
/// **Tương thích ngược 100%**: nếu `main_dir/vis.lock` tồn tại thì trả ngay `main_dir` ở bậc 0
/// (hành vi đồng nhất từng byte với v1.0.0). Không tìm thấy ⇒ trả **đúng** `main_dir` ban đầu
/// (đường dẫn thô như cũ), không đổi chữ ký API hay mã lỗi.
pub(super) fn tim_goc_khoa(main_dir: &Path) -> PathBuf {
    let goc = match std::fs::canonicalize(main_dir) {
        Ok(p) => p,
        Err(_) => return main_dir.to_path_buf(),
    };
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| chuan_hoa(Path::new(&h)));

    for (bac, ancestor) in goc.ancestors().enumerate() {
        // (1) vis.lock hợp lệ tại bậc hiện tại — ưu tiên bậc gần nhất.
        if co_khoa_hop_le(ancestor) {
            // Giữ nguyên đường dẫn thô khi lock nằm ngay tại main_dir (bậc 0).
            return if bac == 0 {
                main_dir.to_path_buf()
            } else {
                ancestor.to_path_buf()
            };
        }
        // (2) gốc repo: đã kiểm vis.lock ở đây ⇒ dừng.
        if co_repo_git(ancestor) {
            break;
        }
        // (4) HOME / gốc hệ tệp: đã kiểm ở đây ⇒ dừng.
        if la_bien(ancestor, home.as_deref()) {
            break;
        }
        // (3) trần 8 bậc cha (bậc 8 vẫn được kiểm ở đầu vòng lặp).
        if bac >= TOI_DA_BAC_CHA {
            break;
        }
    }
    main_dir.to_path_buf()
}

/// Đường dẫn tương đối của `p` so với `main_dir` (gốc nạp). `goc_khoa` là nơi chứa `vis.lock`
/// (ST-391b: có thể là **cha** của `main_dir`) ⇒ tệp gói `.vis/pkg/<tên>/<ver>/…` vẫn có rel
/// tổng hợp `pkg/<tên>/<ver>/…`, không va chạm giữa các gói cùng tên tệp.
///
/// **ST-868 (VD-894)**: tệp ngoài `main_dir` (vd `tests/main.vis` nhập `../a/auth.vis` và
/// `../b/auth.vis`) dùng đường tương đối có `..` thay vì `file_name()` — hết va chạm `rel`.
pub(super) fn rel_cua(main_dir: &Path, goc_khoa: &Path, p: &Path) -> String {
    let c = chuan_hoa(p);
    // **ST-868 (VD-894)**: tệp ảo/đường dẫn tương đối chưa canonicalize được (vd `-` của
    // stdin/REPL) giữ nguyên chuỗi tương đối — không ghép `..` theo gốc tuyệt đối.
    if !c.is_absolute() {
        return c.to_string_lossy().replace('\\', "/");
    }
    let goc = chuan_hoa(main_dir);
    let goc_pkg = chuan_hoa(goc_khoa).join(".vis").join("pkg");
    if let Ok(r) = c.strip_prefix(&goc_pkg) {
        return format!("pkg/{}", r.to_string_lossy().replace('\\', "/"));
    }
    if let Ok(r) = c.strip_prefix(&goc) {
        return r.to_string_lossy().replace('\\', "/");
    }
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

/// **ST-868 (VD-894)**: gốc dự án cho biên `use ../` — tổ tiên gần nhất có `.git`/`vis.lock`;
/// không có thì cha của `main_dir` (hoặc chính `main_dir` nếu là gốc hệ tệp).
pub(super) fn tim_goc_du_an(main_dir: &Path) -> PathBuf {
    let goc = match std::fs::canonicalize(main_dir) {
        Ok(p) => p,
        Err(_) => main_dir.to_path_buf(),
    };
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| chuan_hoa(Path::new(&h)));
    for (bac, anc) in goc.ancestors().enumerate() {
        if anc.join(".git").symlink_metadata().is_ok() || anc.join("vis.lock").is_file() {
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

/// Thông điệp "chưa cài gói" (ST-71) — nêu **tên** + gợi ý lệnh.
pub(super) fn chua_cai(ten: &str) -> String {
    format!("chưa cài gói `{ten}` — chạy `vis pkg add {ten}`")
}

/// Tách đường dẫn dưới `.vis/pkg/<tên>/<ver>/` ⇒ `(tên, ver, path trong gói)`.
pub(super) fn tach_pkg(main_dir: &Path, path: &Path) -> Option<(String, String, String)> {
    let c = chuan_hoa(path);
    let goc = chuan_hoa(main_dir).join(".vis").join("pkg");
    let r = c.strip_prefix(&goc).ok()?;
    let mut it = r.components();
    let ten = it.next()?.as_os_str().to_str()?.to_string();
    let ver = it.next()?.as_os_str().to_str()?.to_string();
    let con: PathBuf = it.collect();
    Some((ten, ver, con.to_string_lossy().replace('\\', "/")))
}

/// Chọn tệp module trong gói: không có module ⇒ entry quy ước (`src/main.vis` → `main.vis` → tệp
/// `.vis` đầu theo byte); có module ⇒ `<m>.vis` hoặc `src/<m>.vis` (kể cả `.vish`).
pub(super) fn chon_tep_pkg(goi: &GoiKhoa, duoi: &[String]) -> Result<String, String> {
    let co = |p: &str| goi.files.iter().any(|f| f.path == p);
    let mut ung: Vec<String> = Vec::new();
    if duoi.is_empty() {
        // **ST-90 (VD-110)**: lock có `entry` ⇒ dùng **đúng** nó; thiếu tệp trong lock ⇒ lỗi nêu
        // tên (đường gọi map thành `VS0701`). Lock cũ (không `entry`) ⇒ fallback quy ước bên dưới.
        if let Some(e) = &goi.entry {
            if co(e) {
                return Ok(e.clone());
            }
            return Err(format!(
                "gói `{}@{}`: `entry` `{e}` không có trong `vis.lock` (VS0701)",
                goi.name, goi.version
            ));
        }
        for c in ["src/main.vis", "main.vis"] {
            if co(c) {
                ung.push(c.to_string());
            }
        }
        if ung.is_empty() {
            let mut ds: Vec<&str> = goi
                .files
                .iter()
                .map(|f| f.path.as_str())
                .filter(|p| p.ends_with(".vis"))
                .collect();
            ds.sort();
            if let Some(p) = ds.first() {
                ung.push((*p).to_string());
            }
        }
    } else {
        let m = duoi.join("/");
        for c in [
            format!("{m}.vis"),
            format!("src/{m}.vis"),
            format!("{m}.vish"),
            format!("src/{m}.vish"),
        ] {
            if co(&c) && !ung.contains(&c) {
                ung.push(c);
            }
        }
    }
    match ung.len() {
        1 => Ok(ung.remove(0)),
        0 => Err(format!(
            "gói `{}@{}` không có tệp module `{}`",
            goi.name,
            goi.version,
            duoi.join("/")
        )),
        _ => Err(format!(
            "gói `{}@{}`: module `{}` mơ hồ (nhiều tệp khớp)",
            goi.name,
            goi.version,
            duoi.join("/")
        )),
    }
}

/// Đọc + **kiểm sha** một tệp của gói theo `vis.lock`; trả nội dung **đã chuẩn hoá**.
pub(super) fn doc_tep_goi(
    main_dir: &Path,
    ten: &str,
    ver: &str,
    relpath: &str,
) -> Result<String, (&'static vis_diag::Code, String)> {
    // **R9 (VD-178)**: `pkg` lỗi ⇒ `VS0706`; băm lệch `vis.lock` ⇒ `VS0707`.
    let khoa = doc_khoa_cua(main_dir).map_err(|e| (&MODULE_CODES[5], e))?;
    let goi = khoa
        .iter()
        .find(|g| g.name == ten && g.version == ver)
        .ok_or_else(|| {
            (
                &MODULE_CODES[5],
                format!("gói `{ten}@{ver}` không có trong `vis.lock`"),
            )
        })?;
    let tep = goi
        .files
        .iter()
        .find(|f| f.path == relpath)
        .ok_or_else(|| {
            (
                &MODULE_CODES[5],
                format!("tệp `{relpath}` không có trong lock của `{ten}@{ver}`"),
            )
        })?;
    let full = main_dir
        .join(".vis")
        .join("pkg")
        .join(ten)
        .join(ver)
        .join(relpath);
    let bytes = std::fs::read(&full).map_err(|e| {
        (
            &MODULE_CODES[5],
            format!("không đọc được `{relpath}` của gói `{ten}@{ver}`: {e}"),
        )
    })?;
    let text = chuan_hoa_noi_dung(&bytes).map_err(|e| (&MODULE_CODES[5], e))?;
    if bam_noi_dung(&text) != tep.sha256 {
        return Err((
            &MODULE_CODES[6],
            format!("gói `{ten}@{ver}` bị sửa: `{relpath}` — băm lệch `vis.lock`"),
        ));
    }
    Ok(text)
}

/// Ứng viên tệp theo chế độ: `.vish` trước ở chế độ lệnh, `.vis` trước ở chế độ script.
///
/// **ST-868 (VD-894)**: chỉ coi là đã có đuôi khi kết thúc đúng `.vis`/`.vish` — tên thư mục
/// có dấu chấm như `./v1.2/util` vẫn được thêm đuôi.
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
// **ST-391b (VD-447 §2 / ADR-001)** — unit test cho bốn điều kiện dừng của parent-walk.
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
        std::fs::write(p, "{}").expect("ghi lock");
    }

    fn symlink(tu: &Path, den: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(tu, den).expect("symlink");
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(tu, den).expect("symlink");
    }

    /// (1) Lock ngay tại `main_dir` ⇒ trả **đúng đường dẫn thô** (tương thích v1.0 byte-byte).
    #[test]
    fn lock_tai_main_dir_giu_nguyen() {
        let d = tmp("tai-main");
        ghi(&d.join("vis.lock"));
        let raw = d.join("."); // đường dẫn thô, không canonical
        assert_eq!(tim_goc_khoa(&raw), raw);
        assert!(co_khoa_hop_le(&d));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// (1) Lock ở cha bậc 2–3 ⇒ tìm thấy gốc canonical, không lấy nhầm bậc khác.
    #[test]
    fn lock_cha_bac_2_3() {
        let d = tmp("cha-3");
        ghi(&d.join("vis.lock"));
        let app = d.join("a").join("b").join("c");
        std::fs::create_dir_all(&app).expect("mkdir");
        assert_eq!(tim_goc_khoa(&app), std::fs::canonicalize(&d).unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// (2) Có `.git` ⇒ dừng đúng tại gốc repo, bỏ qua lock ở cha ngoài repo.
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

    /// (1) Symlink `vis.lock` thoát khỏi thư mục chứa ⇒ bị từ chối (dù đích là lock hợp lệ).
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

    /// (3) Trần 8 bậc cha: bậc 8 vẫn được kiểm, bậc 9 thì không.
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
        // main = d9 ⇒ base là bậc 9 ⇒ vượt trần ⇒ không tìm thấy.
        assert_eq!(tim_goc_khoa(&cac[8]), cac[8]);
        // main = d8 ⇒ base là bậc 8 ⇒ vẫn tìm thấy.
        assert_eq!(tim_goc_khoa(&cac[7]), std::fs::canonicalize(&base).unwrap());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// (4) Ranh giới `$HOME`/gốc hệ tệp — hàm thuần, không đụng đĩa.
    #[test]
    fn bien_home_va_goc() {
        let home = Path::new("/home/ps");
        assert!(la_bien(home, Some(home)));
        assert!(la_bien(Path::new("/"), None));
        assert!(!la_bien(Path::new("/home/ps/app"), Some(home)));
    }
}
