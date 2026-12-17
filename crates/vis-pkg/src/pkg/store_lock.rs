// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1178** (VD-927 #4) — khoá store toàn cục bằng `std::fs::File::try_lock()` (0 dep,
//! 0 unsafe, chạy mọi nền kể cả Windows) và guard Drop nhả lock. Từ **ST-1233** (VD-929),
//! phần cơ chế `KhoaTep`/`khoa_tep` nằm dùng chung ở `vis_core::host::fsio`; tệp này chỉ giữ
//! đường dẫn `$VIS_HOME/store/.lock` và wrapper tương thích.

use std::path::{Path, PathBuf};
use std::time::Duration;

use vis_core::host::fsio::KhoaTep;
use vis_loader::home;

/// Hạn chờ mặc định cho thao tác store (install/gc/publish) — lấy từ fsio dùng chung.
pub(super) const CHO_TOI_DA: Duration = vis_core::host::fsio::KHOATEP_CHO_TOI_DA;

/// Khoá tệp `p` độc quyền, chờ tối đa `cho_toi_da` — chuyển tiếp helper dùng chung `fsio`.
pub(crate) fn khoa_tep(p: &Path, cho_toi_da: Duration) -> Result<KhoaTep, String> {
    vis_core::host::fsio::khoa_tep(p, cho_toi_da)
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
    use std::fs::OpenOptions;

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
        assert!(matches!(
            f2.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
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
