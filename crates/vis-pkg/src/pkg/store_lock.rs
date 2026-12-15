// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1178** (VD-927 #4) — khoá store toàn cục bằng `std::fs::File::try_lock()` (0 dep,
//! 0 unsafe, chạy mọi nền kể cả Windows) và guard Drop nhả lock. Tách khỏi `store.rs` giữ R1.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use vis_loader::home;

/// Hạn chờ mặc định cho thao tác store (install/gc/publish).
pub(super) const CHO_TOI_DA: Duration = Duration::from_secs(30);

/// Guard giữ lock tệp; `Drop` nhả lock (best-effort — đóng file cũng nhả).
#[derive(Debug)]
pub(super) struct KhoaTep {
    f: File,
}

impl Drop for KhoaTep {
    fn drop(&mut self) {
        let _ = self.f.unlock();
    }
}

/// Khoá tệp `p` độc quyền, chờ tối đa `cho_toi_da` (trả lỗi `VS0706` nếu hết hạn).
pub(crate) fn khoa_tep(p: &Path, cho_toi_da: Duration) -> Result<KhoaTep, String> {
    // **ST-1178** (review): từ chối symlink/thư mục/FIFO trước khi mở; Unix O_NONBLOCK để
    // FIFO tráo giữa kiểm và mở không treo; kiểm lại trên handle sau khi mở.
    if let Ok(md) = std::fs::symlink_metadata(p) {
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
        const FLAGS: i32 = 0o4000; // O_NONBLOCK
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
    match std::fs::symlink_metadata(p) {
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
/// Khoá store toàn cục (`$VIS_HOME/store/.lock`) với hạn mặc định.
pub(super) fn khoa_kho() -> Result<KhoaTep, String> {
    let p = duong_khoa_store();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| {
            format!(
                "{}: không tạo được `{}`: {e}",
                vis_diag::code(706),
                d.display()
            )
        })?;
    }
    khoa_tep(&p, CHO_TOI_DA)
}

fn duong_khoa_store() -> PathBuf {
    home::store_lock()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khoa_tep_try_lock_drop_va_tran_cho() {
        let d = std::env::temp_dir().join(format!("vis-storelock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join(".lock");
        let g = khoa_tep(&p, Duration::from_secs(1)).unwrap();
        // Handle thứ hai cùng tiến trình phải bị WouldBlock (flock/LockFileEx theo open file description).
        let f2 = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&p)
            .unwrap();
        assert!(matches!(f2.try_lock(), Err(TryLockError::WouldBlock)));
        // Hết hạn chờ ngắn ⇒ lỗi VS0706, không treo.
        let e = khoa_tep(&p, Duration::from_millis(60)).unwrap_err();
        assert!(e.contains("VS0706") && e.contains("đang bị khoá"), "{e}");
        drop(f2);
        drop(g);
        // Drop guard đã nhả lock ⇒ mở lại được.
        let _g2 = khoa_tep(&p, Duration::ZERO).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn khoa_tep_tu_choi_duong_khong_phai_tep() {
        let d = std::env::temp_dir().join(format!("vis-storelock-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let e = khoa_tep(&d, Duration::ZERO).unwrap_err();
        assert!(e.contains("không phải tệp thường"), "{e}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let that = d.join("that");
            std::fs::write(&that, "x").unwrap();
            let link = d.join("link.lock");
            symlink(&that, &link).unwrap();
            let e = khoa_tep(&link, Duration::ZERO).unwrap_err();
            assert!(e.contains("không phải tệp thường"), "symlink: {e}");
            let dangling = d.join("dangling.lock");
            symlink(d.join("khong-co"), &dangling).unwrap();
            let e = khoa_tep(&dangling, Duration::ZERO).unwrap_err();
            assert!(e.contains("không phải tệp thường"), "dangling: {e}");
            let fifo = d.join("fifo.lock");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let e = khoa_tep(&fifo, Duration::ZERO).unwrap_err();
            assert!(e.contains("không phải tệp thường"), "fifo: {e}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
