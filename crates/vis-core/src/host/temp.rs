// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-877 (VD-901)** — tạo thư mục/tệp tạm **độc quyền** với mode `0700`/`0600` trên Unix,
//! dùng entropy OS (`/dev/urandom` khi có; fallback `RandomState`) + tên không đoán được.
//! Dùng chung cho `fs.temp_dir`/`fs.temp_file` và plugin WASI (thay bản sao trong plugin-host).

use std::fs;
use std::path::PathBuf;

/// Entropy cho tên thư mục/tệp tạm — 64 bit; chỉ std, không `unsafe`; đây là tên không đoán
/// được + tạo độc quyền, không phải CSPRNG.
fn entropy_tam(dem: u64) -> u64 {
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut b = [0u8; 8];
        if std::fs::File::open("/dev/urandom")
            .ok()
            .and_then(|mut f| f.read_exact(&mut b).ok())
            .is_some()
        {
            return u64::from_le_bytes(b);
        }
    }
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut h = RandomState::new().build_hasher();
    h.write_u64(t);
    h.write_u64(std::process::id() as u64);
    h.write_u64(dem);
    h.finish()
}

static DEM_TAM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Kiểm tiền tố: rỗng ⇒ `"vis"`; cấm `/`, `\`, NUL, `..` để không thoát thư mục tạm.
fn kiem_prefix(prefix: &str) -> std::io::Result<String> {
    if prefix.is_empty() {
        return Ok("vis".to_string());
    }
    if prefix.contains('/')
        || prefix.contains('\\')
        || prefix.contains('\0')
        || prefix.contains("..")
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("tiền tố `{prefix}` không hợp lệ (cấm `/`, `\\`, NUL, `..`)"),
        ));
    }
    Ok(prefix.to_string())
}

fn ten_tam(prefix: &str, dem: u64) -> String {
    format!(
        "{prefix}-{}-{dem:x}-{:016x}",
        std::process::id(),
        entropy_tam(dem)
    )
}

/// Tạo thư mục tạm **độc quyền** (0700 trên Unix) với tên không đoán được trong thư mục tạm
/// dùng chung: `create` nguyên tử nên thư mục/symlink trồng sẵn tại bất kỳ tên cũ nào cũng chỉ
/// gây thử lại với tên mới, không bao giờ bị theo.
pub fn tao_thu_muc_tam_rieng(prefix: &str) -> std::io::Result<PathBuf> {
    use std::sync::atomic::Ordering;
    let prefix = kiem_prefix(prefix)?;
    for _ in 0..64 {
        let dem = DEM_TAM.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(ten_tam(&prefix, dem));
        #[cfg(unix)]
        let bld = {
            use std::os::unix::fs::DirBuilderExt;
            let mut b = fs::DirBuilder::new();
            b.mode(0o700);
            b
        };
        #[cfg(not(unix))]
        let bld = fs::DirBuilder::new();
        match bld.create(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "không tạo được thư mục tạm duy nhất sau 64 lần thử",
    ))
}

/// Tạo tệp tạm **độc quyền** rỗng (`create_new`, `0600` trên Unix) với tên không đoán được
/// trong thư mục tạm dùng chung; trả đường dẫn tuyệt đối/UTF-8 phía caller.
pub fn tao_tep_tam_rieng(prefix: &str) -> std::io::Result<PathBuf> {
    use std::sync::atomic::Ordering;
    let prefix = kiem_prefix(prefix)?;
    for _ in 0..64 {
        let dem = DEM_TAM.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(ten_tam(&prefix, dem));
        let mut oo = fs::OpenOptions::new();
        oo.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            oo.mode(0o600);
        }
        match oo.open(&path) {
            Ok(_f) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "không tạo được tệp tạm duy nhất sau 64 lần thử",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_mode_va_doc_quyen() {
        let d = tao_thu_muc_tam_rieng("vis-test-temp").expect("temp dir");
        let f = tao_tep_tam_rieng("vis-test-temp").expect("temp file");
        assert!(d.is_dir());
        assert!(f.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dm = fs::metadata(&d).unwrap().permissions().mode() & 0o777;
            let fm = fs::metadata(&f).unwrap().permissions().mode() & 0o777;
            assert_eq!(dm, 0o700, "temp_dir phải 0700");
            assert_eq!(fm, 0o600, "temp_file phải 0600");
        }
        let d2 = tao_thu_muc_tam_rieng("vis-test-temp").expect("temp dir 2");
        assert_ne!(d, d2);
        let _ = fs::remove_dir(&d);
        let _ = fs::remove_dir(&d2);
        let _ = fs::remove_file(&f);
    }

    #[test]
    fn prefix_nguy_hiem_bi_tu_choi_va_prefix_rong_hop_le() {
        assert!(tao_thu_muc_tam_rieng("../thoat").is_err());
        assert!(tao_tep_tam_rieng("a/b").is_err());
        let d = tao_thu_muc_tam_rieng("").expect("prefix rỗng dùng vis");
        assert!(d.file_name().unwrap().to_string_lossy().starts_with("vis-"));
        let _ = fs::remove_dir(&d);
    }
}
