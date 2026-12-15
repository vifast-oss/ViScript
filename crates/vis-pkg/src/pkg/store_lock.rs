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
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(p)
        .map_err(|e| format!("không mở được khoá `{}`: {e}", p.display()))?;
    let bat_dau = Instant::now();
    loop {
        match f.try_lock() {
            Ok(()) => return Ok(KhoaTep { f }),
            Err(TryLockError::WouldBlock) => {
                if bat_dau.elapsed() >= cho_toi_da {
                    return Err(format!(
                        "{}: `{}` đang bị khoá bởi tiến trình khác quá {}s — thử lại sau",
                        vis_diag::code(706),
                        p.display(),
                        cho_toi_da.as_secs()
                    ));
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(TryLockError::Error(e)) => {
                return Err(format!("không khoá được `{}`: {e}", p.display()));
            }
        }
    }
}

/// Khoá store toàn cục (`$VIS_HOME/store/.lock`) với hạn mặc định.
pub(super) fn khoa_kho() -> Result<KhoaTep, String> {
    let p = duong_khoa_store();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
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
        assert!(e.contains("VS0706") || e.contains("đang bị khoá"), "{e}");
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
        assert!(e.contains("không mở được khoá"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
