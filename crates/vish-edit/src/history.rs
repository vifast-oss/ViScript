// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-304** — lịch sử **append-only** + tìm mờ (subsequence) cho ViShell.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// **ST-1125** — trần nạp lịch sử (16 MiB) chống tệp khổng lồ.
const MAX_HISTORY_BYTES: u64 = 16 * 1024 * 1024;

/// **ST-1125** — mở chỉ-đọc O_NONBLOCK trên Unix để khe metadata→open không treo FIFO.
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
fn mo_history(p: &Path) -> io::Result<fs::File> {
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
fn mo_history(p: &Path) -> io::Result<fs::File> {
    fs::File::open(p)
}

/// **ST-1165** — mở ghi append O_NONBLOCK (chặn treo FIFO khi `add`).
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
fn mo_history_ghi(p: &Path) -> io::Result<fs::File> {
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
fn mo_history_ghi(p: &Path) -> io::Result<fs::File> {
    OpenOptions::new().create(true).append(true).open(p)
}

#[derive(Debug, Clone, Default)]
pub struct History {
    entries: Vec<String>,
    path: Option<PathBuf>,
}

impl History {
    /// Nạp lịch sử từ `path` (nếu có); file được **append**, không ghi đè.
    pub fn new(path: Option<PathBuf>) -> io::Result<Self> {
        let mut h = Self {
            entries: Vec::new(),
            path,
        };
        if let Some(p) = &h.path {
            // **ST-1125**: giữ ngữ nghĩa vắng/không thường ⇒ rỗng; tệp thường đọc có trần và
            // kiểm lại loại/cỡ trên handle sau khi mở.
            if let Ok(md) = fs::metadata(p) {
                if md.is_file() {
                    if md.len() > MAX_HISTORY_BYTES {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("vượt trần {MAX_HISTORY_BYTES} byte"),
                        ));
                    }
                    let f = mo_history(p)?;
                    let md2 = f.metadata()?;
                    if !md2.is_file() {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "không phải tệp thường",
                        ));
                    }
                    if md2.len() > MAX_HISTORY_BYTES {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("vượt trần {MAX_HISTORY_BYTES} byte"),
                        ));
                    }
                    let mut s = String::new();
                    f.take(MAX_HISTORY_BYTES + 1).read_to_string(&mut s)?;
                    if s.len() as u64 > MAX_HISTORY_BYTES {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("vượt trần {MAX_HISTORY_BYTES} byte"),
                        ));
                    }
                    h.entries = s
                        .lines()
                        .filter(|l| !l.is_empty())
                        .map(str::to_string)
                        .collect();
                }
            }
        }
        Ok(h)
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Thêm một dòng vào bộ nhớ + **append** file (nếu có). Dòng rỗng bị bỏ qua.
    /// **ST-1165**: kiểm tệp thường + trần 16 MiB trước khi ghi; chặn treo FIFO.
    pub fn add(&mut self, line: &str) -> io::Result<()> {
        if line.is_empty() {
            return Ok(());
        }
        let them = (line.len() as u64).saturating_add(1);
        if them > MAX_HISTORY_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("dòng vượt trần {MAX_HISTORY_BYTES} byte"),
            ));
        }
        if let Some(p) = &self.path {
            if let Some(d) = p.parent() {
                fs::create_dir_all(d)?;
            }
            let mut f = mo_history_ghi(p)?;
            let md = f.metadata()?;
            if !md.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "không phải tệp thường",
                ));
            }
            if md.len().saturating_add(them) > MAX_HISTORY_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("vượt trần {MAX_HISTORY_BYTES} byte"),
                ));
            }
            writeln!(f, "{line}")?;
        }
        self.entries.push(line.to_string());
        Ok(())
    }

    /// Tìm mờ: mọi ký tự của `needle` xuất hiện theo thứ tự; điểm ưu tiên khớp liền nhau và
    /// vị trí sớm. Kết quả mới nhất đứng trước khi điểm bằng nhau.
    pub fn fuzzy(&self, needle: &str) -> Vec<&str> {
        let n = needle.to_lowercase();
        let mut ds: Vec<(i32, usize, &str)> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, s)| score(&s.to_lowercase(), &n).map(|sc| (sc, i, s.as_str())))
            .collect();
        ds.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
        ds.into_iter().map(|(_, _, s)| s).collect()
    }
}

fn score(hay: &str, needle: &str) -> Option<i32> {
    if needle.is_empty() {
        return Some(0);
    }
    let mut sc = 0;
    let mut hi = 0usize;
    let mut prev: Option<usize> = None;
    for (ni, nc) in needle.chars().enumerate() {
        let mut found = None;
        for (i, c) in hay.char_indices().skip_while(|(i, _)| *i < hi) {
            if c == nc {
                found = Some(i);
                break;
            }
        }
        let i = found?;
        sc += 10;
        if prev.is_some_and(|p| p + 1 == i) {
            sc += 15;
        }
        if ni == 0 {
            sc += if i == 0 { 10 } else { 0 };
        }
        prev = Some(i);
        hi = i + nc.len_utf8();
    }
    Some(sc)
}

#[cfg(test)]
mod tests_1125 {
    use super::*;

    #[test]
    fn st1125_history_kiem_handle_va_tran() {
        let d = std::env::temp_dir().join(format!("vish-edit-1125-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let nho = d.join("nho");
        fs::write(&nho, "a\n\nb\n").unwrap();
        let h = History::new(Some(nho)).unwrap();
        assert_eq!(h.entries(), ["a", "b"]);
        assert!(History::new(Some(d.join("vang")))
            .unwrap()
            .entries()
            .is_empty());
        let lon = d.join("lon");
        let f = fs::File::create(&lon).unwrap();
        f.set_len(MAX_HISTORY_BYTES + 1).unwrap();
        drop(f);
        assert!(History::new(Some(lon)).is_err());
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
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let f = mo_history(&fifo).expect("O_NONBLOCK phải trả ngay");
            assert!(!f.metadata().unwrap().is_file());
            assert!(History::new(Some(fifo.clone()))
                .unwrap()
                .entries()
                .is_empty());
            let mut h = History::new(Some(fifo)).unwrap();
            assert!(h.add("x").is_err(), "add vào FIFO phải từ chối");
        }
        let day = d.join("day");
        let mut h = History::new(Some(day.clone())).unwrap();
        let f = fs::File::create(&day).unwrap();
        f.set_len(MAX_HISTORY_BYTES).unwrap();
        drop(f);
        assert!(h.add("x").is_err(), "append vượt trần phải Err");
        assert!(h.entries().is_empty());
        let _ = fs::remove_dir_all(&d);
    }
}
