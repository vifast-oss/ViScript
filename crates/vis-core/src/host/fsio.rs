// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1169 (VD-927 0.8-A), mở rộng ST-1233 (VD-929 0.9-A), ST-1290** — helper hệ tệp dùng chung:
//! đọc tệp thường có trần (`O_NONBLOCK` trên Unix để chặn treo FIFO kể cả khe metadata→open,
//! `O_NOFOLLOW` khi từ chối symlink — ST-1290, kiểm lại handle + `take(max+1)`), mở ghi append
//! an toàn, ghi đè nguyên tử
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

#[cfg(any(target_os = "linux", target_os = "android"))]
const O_NOFOLLOW: i32 = 0o400000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const O_NOFOLLOW: i32 = 0x0100;

#[cfg(any(target_os = "linux", target_os = "android"))]
const ELOOP: i32 = 40;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const ELOOP: i32 = 62;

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
fn mo_doc_theo_tuy_chon(p: &Path, tu_choi_symlink: bool) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut flags = O_NONBLOCK;
    if tu_choi_symlink {
        flags |= O_NOFOLLOW;
    }
    OpenOptions::new().read(true).custom_flags(flags).open(p)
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
/// Mở chỉ-đọc không chặn trên Unix (`O_NONBLOCK`) để metadata→open không treo FIFO.
pub fn mo_doc_an_toan(p: &Path) -> io::Result<File> {
    mo_doc_theo_tuy_chon(p, false)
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
fn mo_doc_khong_follow(p: &Path) -> io::Result<File> {
    mo_doc_theo_tuy_chon(p, true)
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
fn loi_symlink_bi_tu_choi(e: io::Error) -> io::Error {
    if e.raw_os_error() == Some(ELOOP) {
        loi_khong_thuong()
    } else {
        e
    }
}

#[cfg(windows)]
fn mo_doc_khong_follow(p: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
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

#[cfg(not(any(
    all(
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
    ),
    windows
)))]
fn mo_doc_khong_follow(p: &Path) -> io::Result<File> {
    File::open(p)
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
fn loi_symlink_bi_tu_choi(e: io::Error) -> io::Error {
    e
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
        // **ST-1412**: tệp lịch sử shell/REPL chỉ chủ sở hữu đọc/ghi (không lộ lệnh cho user khác).
        .mode(0o600)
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

/// Đọc tệp thường tối đa `max` byte.
///
/// **ST-1290** — khi `tu_choi_symlink=true`, trên Unix mở thẳng bằng `O_NONBLOCK | O_NOFOLLOW`
/// (Windows dùng `FILE_FLAG_OPEN_REPARSE_POINT`) rồi kiểm loại/cỡ trên handle, không còn khe
/// kiểm `symlink_metadata` rồi mở theo đường dẫn. Lỗi `ELOOP` được quy về `loi_khong_thuong`.
pub fn doc_tep_thuong_co_tran(p: &Path, max: u64, tu_choi_symlink: bool) -> io::Result<Vec<u8>> {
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
    if tu_choi_symlink {
        // Nền không có O_NOFOLLOW: kiểm trước như cũ, sau đó vẫn kiểm lại trên handle.
        let meta = fs::symlink_metadata(p)?;
        if !meta.file_type().is_file() {
            return Err(loi_khong_thuong());
        }
        if meta.len() > max {
            return Err(loi_vuot_tran(max));
        }
    }
    if !tu_choi_symlink {
        let meta = fs::metadata(p)?;
        if !meta.file_type().is_file() {
            return Err(loi_khong_thuong());
        }
        if meta.len() > max {
            return Err(loi_vuot_tran(max));
        }
    }
    let f = if tu_choi_symlink {
        mo_doc_khong_follow(p).map_err(loi_symlink_bi_tu_choi)?
    } else {
        mo_doc_an_toan(p)?
    };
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
#[allow(clippy::permissions_set_readonly_false)] // Windows: cần gỡ cờ readonly để xoá được tệp tạm.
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
            // **ST-1266**: Windows `rename` từ chối ghi đè đích tồn tại. Dời đích cũ sang
            // backup cùng thư mục trước; chỉ xoá backup khi cài được nội dung mới, nếu
            // rename/copy đều lỗi thì khôi phục đích cũ để không mất dữ liệu.
            let ghi_de_duoc = fs::symlink_metadata(dest)
                .map(|m| m.is_file() && !m.file_type().is_symlink())
                .unwrap_or(false);
            if ghi_de_duoc {
                let mut bak = None;
                for thu in 0..8u32 {
                    let cand = dir.join(format!(".{ten}.bak-{}-{nano}-{thu}", std::process::id()));
                    match fs::rename(dest, &cand) {
                        Ok(()) => {
                            bak = Some(cand);
                            break;
                        }
                        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                        Err(_) => break,
                    }
                }
                if let Some(bak) = bak {
                    let mut da_cai = false;
                    if fs::rename(&tmp, dest).is_ok() {
                        da_cai = true;
                    } else if fs::copy(&tmp, dest).is_ok() {
                        if let Ok(f) = File::open(dest) {
                            let _ = f.sync_all();
                        }
                        da_cai = true;
                    }
                    if da_cai {
                        let _ = fs::remove_file(&bak);
                        don_tmp(&tmp);
                        da_doi = true;
                    } else {
                        // Khôi phục bản cũ; bỏ mảnh ghi dở nếu copy tạo tệp dở.
                        let _ = fs::remove_file(dest);
                        if fs::rename(&bak, dest).is_err() {
                            let _ = fs::copy(&bak, dest);
                        }
                        don_tmp(&tmp);
                    }
                } else {
                    don_tmp(&tmp);
                }
            } else {
                don_tmp(&tmp);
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
#[path = "fsio_tests.rs"]
mod tests;
