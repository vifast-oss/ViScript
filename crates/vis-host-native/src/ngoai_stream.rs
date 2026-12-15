// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-877 (VD-901)** — phần streaming của `Runner`: `proc.spawn` (chuẩn bị lệnh dùng chung
//! với `run`, spawn stdout/dòng, `ProcLines` reap/kill con). Tách khỏi `ngoai.rs` giữ R1 ≤ 1.000.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use vis_core::Abort;
use vis_diag::{COMMAND_CODES, RUNTIME_CODES};
use vis_syntax::Span;

use super::ngoai::{doc_dong_tran, loi, Runner, MAX_DONG, MAX_STDIN};

/// **ST-950**: trần đầu ra mỗi chiều stdout/stderr của một stage ngoài (8 MiB).
pub(crate) const MAX_OUT: usize = 8 * 1024 * 1024;

/// **ST-1042** — trần đọc tệp qua `fs.read`/`read_bytes`/`read_lines`/`read_raw` (16 MiB).
pub(crate) const MAX_DOC_FS: usize = 16 * 1024 * 1024;

/// **ST-1042** — mở tệp thường an toàn (Unix dùng `O_NONBLOCK` để FIFO không treo trước
/// khi `fstat` kịp từ chối; từ chối mọi loại không phải tệp thường).
#[cfg(unix)]
pub(crate) fn mo_tep_thuong(p: &str) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let fl = rustix::fs::OFlags::NONBLOCK.bits() as i32;
    let f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(fl)
        .open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

#[cfg(not(unix))]
pub(crate) fn mo_tep_thuong(p: &str) -> std::io::Result<std::fs::File> {
    let f = std::fs::File::open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

/// **ST-1089** — mở tệp để ghi/append an toàn: Unix dùng `O_NONBLOCK` để FIFO/thư mục
/// không treo trước khi kiểm, rồi từ chối mọi loại không phải tệp thường trên handle.
#[cfg(unix)]
pub(crate) fn mo_tep_ghi_thuong(p: &str, append: bool) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let fl = rustix::fs::OFlags::NONBLOCK.bits() as i32;
    let mut o = std::fs::OpenOptions::new();
    if append {
        o.append(true).create(true);
    } else {
        o.write(true).create(true).truncate(true);
    }
    let f = o.custom_flags(fl).open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

#[cfg(not(unix))]
pub(crate) fn mo_tep_ghi_thuong(p: &str, append: bool) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    if append {
        o.append(true).create(true);
    } else {
        o.write(true).create(true).truncate(true);
    }
    let f = o.open(p)?;
    if !f.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    Ok(f)
}

/// **ST-1042** — đọc từ handle đã mở có trần (`take(max+1)`) và kiểm tệp thường.
pub(crate) fn doc_tep_tu_file(f: &mut std::fs::File, max: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let md = f.metadata()?;
    if !md.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    if md.len() > max as u64 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    let mut b = Vec::new();
    f.take((max as u64) + 1).read_to_end(&mut b)?;
    if b.len() > max {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    Ok(b)
}

/// **ST-1042** — đọc byte một đường dẫn có trần.
pub(crate) fn doc_duong_dan(p: &str, max: usize) -> std::io::Result<Vec<u8>> {
    let mut f = mo_tep_thuong(p)?;
    doc_tep_tu_file(&mut f, max)
}

/// **ST-1042** — đọc chuỗi UTF-8 một đường dẫn có trần.
pub(crate) fn doc_chuoi_duong_dan(p: &str, max: usize) -> std::io::Result<String> {
    let b = doc_duong_dan(p, max)?;
    String::from_utf8(b).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

/// Kết quả một luồng đọc ống ngoài: `(byte đã đọc tối đa trần, có vượt trần không)`.
type KetDoc = std::io::Result<(Vec<u8>, bool)>;
/// Handle luồng đọc ống ngoài (đặt alias tránh `clippy::type_complexity`).
type TayDoc = std::thread::JoinHandle<KetDoc>;

/// Đọc một ống tới EOF ở thread riêng; tích luỹ tối đa `tran` byte đầu, vượt thì
/// tiếp tục rút ống bỏ dữ liệu (không deadlock) và báo cờ `qua`.
pub(crate) fn doc_ong_co_tran<R: std::io::Read + Send + 'static>(mut r: R, tran: usize) -> TayDoc {
    std::thread::spawn(move || {
        let mut out: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        let mut qua = false;
        loop {
            match r.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let room = tran.saturating_sub(out.len());
                    out.extend_from_slice(&buf[..n.min(room)]);
                    if n > room {
                        qua = true;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok((out, qua))
    })
}

/// Gom kết quả reader thread; thread panic/đọc lỗi đều thành trap có tên chiều.
pub(crate) fn gop_doc(
    ten: &str,
    chieu: &str,
    span: Span,
    h: Option<TayDoc>,
) -> Result<(Vec<u8>, bool), Abort> {
    match h {
        None => Ok((Vec::new(), false)),
        Some(h) => match h.join() {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(e)) => Err(loi(
                &RUNTIME_CODES[0],
                format!("không đọc được {chieu} `{ten}`: {e}"),
                span,
            )),
            Err(_) => Err(loi(
                &RUNTIME_CODES[0],
                format!("lỗi luồng đọc {chieu} `{ten}`"),
                span,
            )),
        },
    }
}

impl Runner {
    /// **ST-877 (VD-901)** — dùng chung kiểm cap/allowlist/canonicalize/trần stdin/log cho
    /// `run`, `run_out`, `run_with` và `spawn` (một nguồn, không lệch luật quyền).
    pub(crate) fn chuan_bi_chay(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<Option<PathBuf>, Abort> {
        if !self.cho_phep_proc {
            return Err(loi(
                &COMMAND_CODES[3],
                format!("[quyền] cần khai `cap[Proc]` cho `{ten}`"),
                span,
            ));
        }
        if self.audit_proc {
            eprintln!("[audit-caps] thiếu cap[Proc] cho `{ten}`");
        }
        let mut duong_chay: Option<PathBuf> = None;
        if let Some(ds) = &self.allow_proc {
            let Some(d) = crate::quyen::chuan_lenh(ten) else {
                return Err(loi(
                    &COMMAND_CODES[3],
                    format!("[quyền] không phân giải được lệnh `{ten}` để kiểm allowlist"),
                    span,
                ));
            };
            if !ds.iter().any(|g| d.as_path() == std::path::Path::new(g)) {
                return Err(loi(
                    &COMMAND_CODES[3],
                    format!(
                        "[quyền] lệnh `{ten}` không nằm trong allowlist của `cap[Proc]` (đã cấp: {})",
                        ds.join(", ")
                    ),
                    span,
                ));
            }
            duong_chay = Some(d);
        }
        if stdin.len() > MAX_STDIN {
            return Err(loi(
                &RUNTIME_CODES[0],
                format!(
                    "stdin của stage `{ten}` quá lớn: {} byte (giới hạn {MAX_STDIN} byte = 8 MiB)",
                    stdin.len()
                ),
                span,
            ));
        }
        if self.giai_thich {
            eprintln!("EXEC {ten} {args:?}");
            if !stdin.is_empty() {
                eprintln!("PIPE stdin {ten} ({} byte)", stdin.len());
            }
        }
        Ok(duong_chay)
    }

    pub(crate) fn mo_proc_dong(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<Box<dyn vis_core::host::LineReader>, Abort> {
        let duong_chay = self.chuan_bi_chay(ten, args, stdin, span)?;
        let mut cmd = match &duong_chay {
            Some(p) => Command::new(p),
            None => Command::new(ten),
        };
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let mut con = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                return Err(loi(
                    &RUNTIME_CODES[0],
                    format!("không chạy được chương trình ngoài `{ten}`: {e}"),
                    span,
                ));
            }
        };
        if let Some(mut si) = con.stdin.take() {
            let du_lieu = stdin.as_bytes().to_vec();
            std::thread::spawn(move || {
                use std::io::Write;
                let _ = si.write_all(&du_lieu);
                let _ = si.flush();
            });
        }
        let out = con.stdout.take().ok_or_else(|| {
            loi(
                &RUNTIME_CODES[0],
                format!("không lấy được stdout của `{ten}`"),
                span,
            )
        })?;
        Ok(Box::new(ProcLines {
            child: con,
            out: std::io::BufReader::new(out),
            ten: ten.to_string(),
            xong: false,
        }))
    }
}

/// **ST-877 (VD-901)** — reader dòng cho `proc.spawn`: giữ `Child` để reap/kill khi Drop.
struct ProcLines {
    child: std::process::Child,
    out: std::io::BufReader<std::process::ChildStdout>,
    ten: String,
    xong: bool,
}

impl vis_core::host::LineReader for ProcLines {
    fn next_line(&mut self) -> Result<Option<String>, String> {
        match doc_dong_tran(&mut self.out, MAX_DONG) {
            Ok(None) => {
                if !self.xong {
                    let _ = self.child.wait();
                    self.xong = true;
                }
                Ok(None)
            }
            Ok(Some(s)) => Ok(Some(s)),
            Err(e) => Err(format!("không đọc được dòng stdout `{}`: {e}", self.ten)),
        }
    }
}

impl Drop for ProcLines {
    fn drop(&mut self) {
        if !self.xong {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ngoai::{doc_dong_tran, MAX_DONG};
    use super::doc_ong_co_tran;
    use std::io::Cursor;

    #[test]
    fn st950_doc_ong_co_tran_chia_tran_va_drain() {
        let (out, qua) = doc_ong_co_tran(std::io::Cursor::new(vec![b'a'; 100]), 10)
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(out.len(), 10);
        assert!(qua);
        let (out, qua) = doc_ong_co_tran(std::io::Cursor::new(vec![b'b'; 10]), 10)
            .join()
            .unwrap()
            .unwrap();
        assert_eq!(out, vec![b'b'; 10]);
        assert!(!qua, "đúng trần không được coi là vượt");
        let (out, qua) = doc_ong_co_tran(std::io::Cursor::new(Vec::<u8>::new()), 10)
            .join()
            .unwrap()
            .unwrap();
        assert!(out.is_empty() && !qua);
        assert!(super::super::ngoai::han_chet(u64::MAX) > std::time::Instant::now());
    }

    #[test]
    fn doc_dong_tran_bien_va_crlf() {
        assert_eq!(
            doc_dong_tran(&mut Cursor::new(b"abc\n".to_vec()), 4).unwrap(),
            Some("abc".into())
        );
        // Đúng trần, không newline ở EOF vẫn hợp lệ.
        assert_eq!(
            doc_dong_tran(&mut Cursor::new(b"abcd".to_vec()), 4).unwrap(),
            Some("abcd".into())
        );
        // Vượt trần 1 byte (tính cả `\n`) ⇒ lỗi.
        let e = doc_dong_tran(&mut Cursor::new(b"abcd\n".to_vec()), 4).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
        assert_eq!(
            doc_dong_tran(&mut Cursor::new(b"ab\r\n".to_vec()), 4).unwrap(),
            Some("ab".into())
        );
        let mut c = Cursor::new(b"x\ny\n".to_vec());
        assert_eq!(doc_dong_tran(&mut c, 16).unwrap(), Some("x".into()));
        assert_eq!(doc_dong_tran(&mut c, 16).unwrap(), Some("y".into()));
        assert_eq!(doc_dong_tran(&mut c, 16).unwrap(), None);
    }

    #[test]
    fn doc_dong_tran_utf8_va_tran_that() {
        let e = doc_dong_tran(&mut Cursor::new(vec![0xff, b'\n']), MAX_DONG).unwrap_err();
        assert!(e.contains("UTF-8"), "{e}");
        let mut big = Cursor::new(vec![b'a'; MAX_DONG + 1]);
        let e = doc_dong_tran(&mut big, MAX_DONG).unwrap_err();
        assert!(e.contains("vượt trần") && e.contains("8 MiB"), "{e}");
    }
    #[test]
    fn st1042_doc_tep_tu_file_chan_qua_tran() {
        let d = std::env::temp_dir().join(format!("vis-host-1042-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let nho = d.join("nho");
        std::fs::write(&nho, b"abc").unwrap();
        let lon = d.join("lon");
        let f = std::fs::File::create(&lon).unwrap();
        f.set_len(super::MAX_DOC_FS as u64 + 1).unwrap();
        drop(f);
        let mut f = std::fs::File::open(&lon).unwrap();
        let e = super::doc_tep_tu_file(&mut f, super::MAX_DOC_FS).unwrap_err();
        assert!(e.to_string().contains("vượt trần"), "{e}");
        let mut f = std::fs::File::open(&nho).unwrap();
        assert_eq!(
            super::doc_tep_tu_file(&mut f, super::MAX_DOC_FS).unwrap(),
            b"abc"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
