// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-877 (VD-901)** — phần streaming của `Runner`: `proc.spawn` (chuẩn bị lệnh dùng chung
//! với `run`, spawn stdout/dòng, `ProcLines` reap/kill con). Tách khỏi `ngoai.rs` giữ R1 ≤ 1.000.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use vis_core::Abort;
use vis_diag::{COMMAND_CODES, RUNTIME_CODES};
use vis_syntax::Span;

use super::ngoai::{doc_dong_tran, loi, Runner, MAX_DONG, MAX_STDIN};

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
    use std::io::Cursor;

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
}
