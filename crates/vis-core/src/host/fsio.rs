// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1169 (VD-927 0.8-A), mở rộng ST-1233 (VD-929 0.9-A)** — helper hệ tệp dùng chung:
//! đọc tệp thường có trần (`O_NONBLOCK` trên Unix để chặn treo FIFO kể cả khe metadata→open,
//! kiểm lại handle + `take(max+1)`), mở ghi append an toàn, ghi đè nguyên tử
//! (`create_new` tmp + `sync_all` + `rename` + fsync cha tuỳ chọn) và khoá tệp `KhoaTep`
//! (`File::try_lock` + guard Drop) cho store. Trả `io::ErrorKind::InvalidData` cho sai loại/
//! cỡ/UTF-8; khoá trả lỗi chuỗi có mã `VS0706`.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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
/// Mở chỉ-đọc không chặn trên Unix (`O_NONBLOCK`) để metadata→open không treo FIFO.
pub fn mo_doc_an_toan(p: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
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
pub fn mo_doc_an_toan(p: &Path) -> io::Result<File> {
    File::open(p)
}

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
/// Mở tạo-mới-nếu-vắng + append không chặn trên Unix (`O_NONBLOCK`) cho tệp lịch sử.
pub fn mo_ghi_append_an_toan(p: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .create(true)
        .append(true)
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
pub fn mo_ghi_append_an_toan(p: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(p)
}

fn loi_khong_thuong() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "không phải tệp thường")
}

fn loi_vuot_tran(max: u64) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("vượt trần {max} byte"))
}

/// Đọc tệp thường tối đa `max` byte; `tu_choi_symlink` kiểm `symlink_metadata` trước khi mở.
pub fn doc_tep_thuong_co_tran(p: &Path, max: u64, tu_choi_symlink: bool) -> io::Result<Vec<u8>> {
    let meta = if tu_choi_symlink {
        fs::symlink_metadata(p)?
    } else {
        fs::metadata(p)?
    };
    if !meta.file_type().is_file() {
        return Err(loi_khong_thuong());
    }
    if meta.len() > max {
        return Err(loi_vuot_tran(max));
    }
    let f = mo_doc_an_toan(p)?;
    let md = f.metadata()?;
    if !md.file_type().is_file() {
        return Err(loi_khong_thuong());
    }
    if md.len() > max {
        return Err(loi_vuot_tran(max));
    }
    let mut b = Vec::new();
    f.take(max.saturating_add(1)).read_to_end(&mut b)?;
    if b.len() as u64 > max {
        return Err(loi_vuot_tran(max));
    }
    Ok(b)
}

/// Như [`doc_tep_thuong_co_tran`] nhưng trả `String` UTF-8 (lỗi UTF-8 giữ thông điệp cũ).
pub fn doc_chuoi_thuong_co_tran(p: &Path, max: u64, tu_choi_symlink: bool) -> io::Result<String> {
    let b = doc_tep_thuong_co_tran(p, max, tu_choi_symlink)?;
    String::from_utf8(b).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

/// Mở tệp ghi/append an toàn: tạo mới nếu vắng, `truncate` khi `append=false`, chặn treo FIFO
/// bằng `O_NONBLOCK` trên Unix và từ chối handle không phải tệp thường (`InvalidData`).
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
pub fn mo_ghi_an_toan(p: &Path, append: bool) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut o = OpenOptions::new();
    if append {
        o.append(true).create(true);
    } else {
        o.write(true).create(true).truncate(true);
    }
    let f = o.custom_flags(O_NONBLOCK).open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(loi_khong_thuong());
    }
    Ok(f)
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
pub fn mo_ghi_an_toan(p: &Path, append: bool) -> io::Result<File> {
    let mut o = OpenOptions::new();
    if append {
        o.append(true).create(true);
    } else {
        o.write(true).create(true).truncate(true);
    }
    let f = o.open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(loi_khong_thuong());
    }
    Ok(f)
}

/// Ghi tệp mới độc quyền (`create_new`) + `sync_all`, tuỳ chọn quyền tệp mới trên Unix.
/// Lỗi ghi dọn chính tệp vừa tạo trước khi trả lỗi.
pub fn ghi_tep_moi_voi_quyen(p: &Path, bytes: &[u8], quyen_moi: Option<u32>) -> io::Result<()> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    if let Some(m) = quyen_moi {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(m);
    }
    #[cfg(not(unix))]
    let _ = quyen_moi;
    let mut f = opts.open(p)?;
    if let Err(e) = f.write_all(bytes).and_then(|_| f.sync_all()) {
        drop(f);
        don_tmp(p);
        return Err(e);
    }
    Ok(())
}

/// Ghi tệp mới độc quyền (`create_new`) + `sync_all`; dùng cho staging bất biến.
pub fn ghi_tep_moi_co_sync(p: &Path, bytes: &[u8]) -> io::Result<()> {
    ghi_tep_moi_voi_quyen(p, bytes, None)
}

fn nano_hien_tai() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// Ghi `data` vào tệp tạm mới toanh (`create_new`, thử tối đa 8 tên
/// `.{ten}.tmp-{pid}-{nano}-{thu}`) trong `dir`, `sync_all`, trả đường dẫn để caller tự đổi tên.
/// `mode` chỉ áp lúc mở trên Unix.
pub fn tao_tep_tam_moi(dir: &Path, ten: &str, data: &[u8], mode: u32) -> io::Result<PathBuf> {
    tao_tep_tam_moi_voi_nano(dir, ten, data, mode, nano_hien_tai())
}

fn tao_tep_tam_moi_voi_nano(
    dir: &Path,
    ten: &str,
    data: &[u8],
    mode: u32,
    nano: u128,
) -> io::Result<PathBuf> {
    let mut loi_cuoi = None;
    for thu in 0..8u32 {
        let cand = dir.join(format!(".{ten}.tmp-{}-{nano}-{thu}", std::process::id()));
        match ghi_tep_moi_voi_quyen(&cand, data, Some(mode)) {
            Ok(()) => return Ok(cand),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => loi_cuoi = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(loi_cuoi.unwrap_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "không tạo được tệp tạm sau 8 lần",
        )
    }))
}

/// Fsync thư mục cha của `p` best-effort (Unix mở thư mục + `sync_all`; nền khác no-op).
pub fn dong_bo_cha(p: &Path) {
    #[cfg(unix)]
    {
        let cha = match p.parent() {
            Some(d) if !d.as_os_str().is_empty() => d,
            _ => Path::new("."),
        };
        if let Ok(f) = File::open(cha) {
            let _ = f.sync_all();
        }
    }
    #[cfg(not(unix))]
    let _ = p;
}

/// Dọn tệp tạm trên Windows: nếu bị read-only thì gỡ cờ readonly rồi thử lại.
#[cfg(windows)]
fn don_tmp(p: &Path) {
    if fs::remove_file(p).is_ok() {
        return;
    }
    if let Ok(md) = fs::metadata(p) {
        let mut perm = md.permissions();
        if perm.readonly() {
            perm.set_readonly(false);
            let _ = fs::set_permissions(p, perm);
        }
    }
    let _ = fs::remove_file(p);
}

/// Dọn tệp tạm trên nền không phải Windows.
#[cfg(not(windows))]
fn don_tmp(p: &Path) {
    let _ = fs::remove_file(p);
}

/// Ghi đè tệp nguyên tử: tệp tạm `create_new` cùng thư mục (thử tối đa 8 tên), ghi +
/// `sync_all`, giữ quyền của đích cũ nếu có (mask `0o777` trên Unix), `rename` rồi (tuỳ
/// `bat_dong_bo`) fsync thư mục cha. Không đi theo symlink tại chính đường dẫn tệp tạm; lỗi
/// dọn tệp tạm trước khi trả.
pub fn ghi_tep_atomic(dest: &Path, data: &[u8], bat_dong_bo: bool) -> io::Result<()> {
    ghi_tep_atomic_voi_quyen(dest, data, None, false, bat_dong_bo)
}

/// Như [`ghi_tep_atomic`] nhưng có tuỳ chọn cho cache/artifact:
/// - `quyen_moi`: `Some(mode)` ⇒ tệp mới luôn mang quyền `mode` (Unix) thay vì giữ quyền đích cũ;
/// - `tu_choi_dich_symlink`: đích tồn tại phải là tệp thường không-symlink (kiểm cả trước khi ghi
///   tệp tạm lẫn ngay trước `rename`);
/// - `bat_dong_bo`: fsync thư mục cha sau `rename`.
///
/// Trên Windows (mọi caller), nếu `rename` từ chối vì đích tồn tại: chỉ gỡ đích khi nó vẫn là
/// tệp thường không-symlink, thử `rename` lại, cuối cùng fallback `copy` từ tệp tạm (sync đích
/// rồi dọn tệp tạm) để không mất cả nội dung cũ lẫn mới khi lần `rename` thứ hai lỗi.
pub fn ghi_tep_atomic_voi_quyen(
    dest: &Path,
    data: &[u8],
    quyen_moi: Option<u32>,
    tu_choi_dich_symlink: bool,
    bat_dong_bo: bool,
) -> io::Result<()> {
    ghi_tep_atomic_voi_quyen_voi_nano(
        dest,
        data,
        quyen_moi,
        tu_choi_dich_symlink,
        bat_dong_bo,
        nano_hien_tai(),
    )
}

fn ghi_tep_atomic_voi_quyen_voi_nano(
    dest: &Path,
    data: &[u8],
    quyen_moi: Option<u32>,
    tu_choi_dich_symlink: bool,
    bat_dong_bo: bool,
    nano: u128,
) -> io::Result<()> {
    let dir = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let ten = dest
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "tep".to_string());
    let quyen_cu = if tu_choi_dich_symlink {
        match fs::symlink_metadata(dest) {
            Ok(m) if m.file_type().is_symlink() || !m.is_file() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "đích không phải tệp thường",
                ));
            }
            Ok(m) => Some(m.permissions()),
            Err(_) => None,
        }
    } else {
        fs::metadata(dest).ok().map(|m| m.permissions())
    };
    let mut tmp = None;
    for thu in 0..8u32 {
        let cand = dir.join(format!(".{ten}.tmp-{}-{nano}-{thu}", std::process::id()));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        if let Some(m) = quyen_moi {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(m);
        }
        match opts.open(&cand) {
            Ok(mut f) => {
                let kq = f.write_all(data).and_then(|_| f.sync_all());
                drop(f);
                if let Err(e) = kq {
                    don_tmp(&cand);
                    return Err(io::Error::new(e.kind(), format!("ghi tệp tạm: {e}")));
                }
                if quyen_moi.is_none() {
                    if let Some(q) = quyen_cu.clone() {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            let _ = fs::set_permissions(
                                &cand,
                                fs::Permissions::from_mode(q.mode() & 0o777),
                            );
                        }
                        #[cfg(not(unix))]
                        {
                            let _ = fs::set_permissions(&cand, q);
                        }
                    }
                }
                tmp = Some(cand);
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(io::Error::new(e.kind(), format!("tạo tệp tạm: {e}")));
            }
        }
    }
    let Some(tmp) = tmp else {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "không tạo được tệp tạm sau 8 lần",
        ));
    };
    if tu_choi_dich_symlink {
        if let Ok(m) = fs::symlink_metadata(dest) {
            if m.file_type().is_symlink() || !m.is_file() {
                don_tmp(&tmp);
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "đích không phải tệp thường",
                ));
            }
        }
    }
    if let Err(e) = fs::rename(&tmp, dest) {
        #[cfg(windows)]
        let mut da_doi = false;
        #[cfg(not(windows))]
        let da_doi = false;
        #[cfg(windows)]
        {
            // Windows: `rename` từ chối ghi đè đích tồn tại. Chỉ gỡ đích khi nó vẫn là file
            // thường không-symlink tại thời điểm kiểm tra lại.
            let ghi_de_duoc = fs::symlink_metadata(dest)
                .map(|m| m.is_file() && !m.file_type().is_symlink())
                .unwrap_or(false);
            if ghi_de_duoc && fs::remove_file(dest).is_ok() {
                if fs::rename(&tmp, dest).is_ok() {
                    da_doi = true;
                } else if fs::copy(&tmp, dest).is_ok() {
                    // Cứu nội dung mới khi rename lần hai lỗi (không để mất cả cũ lẫn mới).
                    if let Ok(f) = File::open(dest) {
                        let _ = f.sync_all();
                    }
                    don_tmp(&tmp);
                    da_doi = true;
                }
            }
        }
        if !da_doi {
            don_tmp(&tmp);
            return Err(io::Error::new(e.kind(), format!("đổi tên: {e}")));
        }
    }
    if bat_dong_bo {
        dong_bo_cha(dest);
    }
    Ok(())
}

/// Hạn chờ mặc định cho khoá tệp store (`VD-927 #4`, 30 giây).
pub const KHOATEP_CHO_TOI_DA: Duration = Duration::from_secs(30);

/// Guard giữ khoá tệp tư vấn (`File::try_lock`); `Drop` nhả khoá (best-effort).
#[derive(Debug)]
pub struct KhoaTep {
    f: File,
}

impl Drop for KhoaTep {
    fn drop(&mut self) {
        let _ = self.f.unlock();
    }
}

/// Khoá tệp `p` độc quyền, chờ tối đa `cho_toi_da` (lỗi `VS0706` nếu hết hạn hoặc path
/// không phải tệp thường/symlink/FIFO). Dùng `try_lock` poll 25 ms, 0 dep, 0 unsafe.
pub fn khoa_tep(p: &Path, cho_toi_da: Duration) -> Result<KhoaTep, String> {
    if let Ok(md) = fs::symlink_metadata(p) {
        if md.file_type().is_symlink() || !md.file_type().is_file() {
            return Err(format!(
                "{}: `{}` không phải tệp thường — từ chối mở khoá",
                vis_diag::code(706),
                p.display()
            ));
        }
    }
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(any(target_os = "linux", target_os = "android"))]
        const FLAGS: i32 = O_NONBLOCK; // O_NONBLOCK
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        const FLAGS: i32 = 0x0004; // O_NONBLOCK
        #[cfg(any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        ))]
        const NOFOLLOW: i32 = {
            #[cfg(any(target_os = "linux", target_os = "android"))]
            {
                0o400000 // O_NOFOLLOW
            }
            #[cfg(not(any(target_os = "linux", target_os = "android")))]
            {
                0x0100 // O_NOFOLLOW
            }
        };
        #[cfg(not(any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        )))]
        const NOFOLLOW: i32 = 0;
        opts.custom_flags(FLAGS | NOFOLLOW);
    }
    let f = opts.open(p).map_err(|e| {
        format!(
            "{}: không mở được khoá `{}`: {e}",
            vis_diag::code(706),
            p.display()
        )
    })?;
    let md = f.metadata().map_err(|e| {
        format!(
            "{}: không kiểm được khoá `{}`: {e}",
            vis_diag::code(706),
            p.display()
        )
    })?;
    if !md.is_file() {
        return Err(format!(
            "{}: `{}` không phải tệp thường — từ chối khoá",
            vis_diag::code(706),
            p.display()
        ));
    }
    match fs::symlink_metadata(p) {
        Ok(md2) if md2.file_type().is_file() && !md2.file_type().is_symlink() => {}
        _ => {
            return Err(format!(
                "{}: `{}` bị đổi loại tệp khi mở khoá",
                vis_diag::code(706),
                p.display()
            ));
        }
    }
    let bat_dau = Instant::now();
    loop {
        match f.try_lock() {
            Ok(()) => return Ok(KhoaTep { f }),
            Err(TryLockError::WouldBlock) => {
                if bat_dau.elapsed() >= cho_toi_da {
                    let thoi = if cho_toi_da.as_secs() == 0 {
                        format!("{} ms", cho_toi_da.as_millis())
                    } else {
                        format!("{}s", cho_toi_da.as_secs())
                    };
                    return Err(format!(
                        "{}: `{}` đang bị khoá bởi tiến trình khác quá {thoi} — thử lại sau",
                        vis_diag::code(706),
                        p.display()
                    ));
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(TryLockError::Error(e)) => {
                return Err(format!(
                    "{}: không khoá được `{}`: {e}",
                    vis_diag::code(706),
                    p.display()
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_tep_co_tran_kiem_handle_tran_va_fifo() {
        let d = std::env::temp_dir().join(format!("vis-core-fsio-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let ok = d.join("ok");
        fs::write(&ok, b"abc").unwrap();
        assert_eq!(doc_tep_thuong_co_tran(&ok, 3, false).unwrap(), b"abc");
        assert!(doc_tep_thuong_co_tran(&ok, 2, false).is_err());
        let lon = d.join("lon");
        let f = File::create(&lon).unwrap();
        f.set_len(10).unwrap();
        drop(f);
        assert!(doc_tep_thuong_co_tran(&lon, 9, false).is_err());
        assert_eq!(doc_chuoi_thuong_co_tran(&ok, 3, false).unwrap(), "abc");
        #[cfg(unix)]
        {
            let link = d.join("link");
            std::os::unix::fs::symlink(&ok, &link).unwrap();
            assert!(doc_tep_thuong_co_tran(&link, 3, true).is_err());
            assert_eq!(doc_chuoi_thuong_co_tran(&link, 3, false).unwrap(), "abc");
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            assert!(doc_tep_thuong_co_tran(&fifo, 16, false).is_err());
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn ghi_tep_atomic_ghi_de_khong_sot_tmp_va_giu_quyen() {
        let d = std::env::temp_dir().join(format!("vis-core-fsio-atomic-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let dest = d.join("a.txt");
        ghi_tep_atomic(&dest, b"mot", true).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"mot");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dest, fs::Permissions::from_mode(0o640)).unwrap();
            ghi_tep_atomic(&dest, b"hai", true).unwrap();
            assert_eq!(fs::read(&dest).unwrap(), b"hai");
            let mode = fs::metadata(&dest).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o640, "phải giữ quyền đích cũ");
        }
        let sot: Vec<_> = fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(sot.is_empty(), "sót tmp: {sot:?}");
        // Đích là thư mục ⇒ rename lỗi phải dọn tệp tạm, không rò.
        let bad = d.join("thu_muc");
        fs::create_dir(&bad).unwrap();
        assert!(ghi_tep_atomic(&bad, b"x", true).is_err());
        let sot: Vec<_> = fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(sot.is_empty(), "sót tmp sau lỗi rename: {sot:?}");
        let _ = fs::remove_dir_all(&d);
    }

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
    #[test]
    fn mo_ghi_append_an_toan_khong_treo_fifo() {
        let d = std::env::temp_dir().join(format!("vis-core-fsio-append-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let fifo = d.join("f");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        // Mở ghi FIFO với O_NONBLOCK fail ngay ENXIO (không treo chờ người đọc).
        assert!(mo_ghi_append_an_toan(&fifo).is_err());
        let ok = d.join("ok");
        {
            let mut f = mo_ghi_append_an_toan(&ok).unwrap();
            f.write_all(b"a\n").unwrap();
        }
        assert_eq!(fs::read(&ok).unwrap(), b"a\n");
        assert!(mo_doc_an_toan(&fifo).is_ok());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn khoa_tep_try_lock_drop_va_tran_cho() {
        let d = std::env::temp_dir().join(format!("vis-core-fsio-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let p = d.join(".lock");
        let g = khoa_tep(&p, Duration::from_secs(1)).unwrap();
        let e = khoa_tep(&p, Duration::from_millis(40)).unwrap_err();
        assert!(e.contains("VS0706") && e.contains("đang bị khoá"), "{e}");
        drop(g);
        let _g2 = khoa_tep(&p, Duration::ZERO).unwrap();
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn mo_ghi_an_toan_tao_truncate_append_va_ghi_moi_doc_quyen() {
        let d = std::env::temp_dir().join(format!("vis-core-fsio-write-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let p = d.join("tep");
        {
            let mut f = mo_ghi_an_toan(&p, false).unwrap();
            f.write_all(b"mot").unwrap();
        }
        {
            let mut f = mo_ghi_an_toan(&p, true).unwrap();
            f.write_all(b"hai").unwrap();
        }
        assert_eq!(fs::read(&p).unwrap(), b"mothai");
        {
            let mut f = mo_ghi_an_toan(&p, false).unwrap();
            f.write_all(b"ba").unwrap();
        }
        assert_eq!(fs::read(&p).unwrap(), b"ba");
        let moi = d.join("moi");
        ghi_tep_moi_co_sync(&moi, b"x").unwrap();
        assert_eq!(fs::read(&moi).unwrap(), b"x");
        assert!(ghi_tep_moi_co_sync(&moi, b"y").is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let quyen = d.join("quyen");
            ghi_tep_moi_voi_quyen(&quyen, b"q", Some(0o600)).unwrap();
            let m = fs::symlink_metadata(&quyen).unwrap();
            assert_eq!(m.permissions().mode() & 0o777, 0o600);
            let tam = tao_tep_tam_moi(&d, "x", b"abc", 0o755).unwrap();
            let mt = fs::symlink_metadata(&tam).unwrap();
            assert!(mt.is_file() && !mt.file_type().is_symlink());
            assert_eq!(mt.permissions().mode() & 0o777, 0o755);
            assert_eq!(fs::read(&tam).unwrap(), b"abc");
            // Đích symlink bị từ chối và nạn nhân nguyên vẹn.
            let nan = d.join("nan");
            fs::write(&nan, b"giu").unwrap();
            let link = d.join("link");
            std::os::unix::fs::symlink(&nan, &link).unwrap();
            assert!(ghi_tep_atomic_voi_quyen(&link, b"moi", Some(0o600), true, true).is_err());
            assert_eq!(fs::read(&nan).unwrap(), b"giu");
            assert!(fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink());
            // Quyền mới 0600 thay vì giữ quyền đích cũ.
            let tep = d.join("tep2");
            fs::write(&tep, b"cu").unwrap();
            ghi_tep_atomic_voi_quyen(&tep, b"moi", Some(0o600), true, true).unwrap();
            assert_eq!(fs::read(&tep).unwrap(), b"moi");
            assert_eq!(
                fs::symlink_metadata(&tep).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn retry_8_ten_tam_va_atomic_khong_cham_ten_trom() {
        let d = std::env::temp_dir().join(format!("vis-core-fsio-retry-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let pid = std::process::id();
        for i in 0..8u32 {
            fs::write(d.join(format!(".x.tmp-{pid}-42-{i}")), b"giu").unwrap();
        }
        let e = tao_tep_tam_moi_voi_nano(&d, "x", b"moi", 0o600, 42).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
        for i in 0..8u32 {
            assert_eq!(
                fs::read(d.join(format!(".x.tmp-{pid}-42-{i}"))).unwrap(),
                b"giu"
            );
        }
        let dest = d.join("dest");
        fs::write(d.join(format!(".dest.tmp-{pid}-43-0")), b"giu0").unwrap();
        ghi_tep_atomic_voi_quyen_voi_nano(&dest, b"moi", Some(0o600), true, false, 43).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"moi");
        assert_eq!(
            fs::read(d.join(format!(".dest.tmp-{pid}-43-0"))).unwrap(),
            b"giu0"
        );
        let dest2 = d.join("dest2");
        for i in 0..8u32 {
            fs::write(d.join(format!(".dest2.tmp-{pid}-44-{i}")), b"giu").unwrap();
        }
        let e =
            ghi_tep_atomic_voi_quyen_voi_nano(&dest2, b"moi", None, false, false, 44).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
        assert!(!dest2.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn khoa_tep_tu_choi_duong_khong_phai_tep() {
        let d = std::env::temp_dir().join(format!("vis-core-fsio-lock-dir-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let e = khoa_tep(&d, Duration::ZERO).unwrap_err();
        assert!(e.contains("không phải tệp thường"), "{e}");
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
        {
            let that = d.join("that");
            fs::write(&that, "x").unwrap();
            let link = d.join("link.lock");
            std::os::unix::fs::symlink(&that, &link).unwrap();
            let e = khoa_tep(&link, Duration::ZERO).unwrap_err();
            assert!(e.contains("không phải tệp thường"), "symlink: {e}");
            let fifo = d.join("fifo.lock");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let e = khoa_tep(&fifo, Duration::ZERO).unwrap_err();
            assert!(e.contains("không phải tệp thường"), "fifo: {e}");
        }
        let _ = fs::remove_dir_all(&d);
    }
}
