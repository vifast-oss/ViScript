// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1169 (VD-927 0.8-A)** — helper đọc tệp có trần dùng chung: kiểm tệp thường + cỡ trước khi
//! mở, mở `O_NONBLOCK` trên Unix (chặn treo FIFO kể cả khe metadata→open), kiểm lại handle và đọc
//! tối đa `max + 1` byte. Trả `io::ErrorKind::InvalidData` cho sai loại/cỡ/UTF-8.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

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
fn mo_doc_thuong(p: &Path) -> io::Result<File> {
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
fn mo_doc_thuong(p: &Path) -> io::Result<File> {
    File::open(p)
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
    let f = mo_doc_thuong(p)?;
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
}
