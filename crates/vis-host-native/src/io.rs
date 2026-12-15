// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — `IoHost` native: stderr + kiểm terminal stdout.

use std::io::{BufRead, IsTerminal, Read, Write};

use vis_core::host::IoHost;

/// Host I/O phụ thật của tiến trình native.
#[derive(Debug, Default, Clone, Copy)]
pub struct IoHostNative;

/// **ST-1083** — đọc một dòng có trần `max` byte (kể cả `\n` như bản cũ); nếu vượt trần
/// thì xả phần dư tới `\n`/EOF trên cùng reader để lần gọi sau nhận đúng dòng kế tiếp.
fn doc_dong_co_tran<R: BufRead>(r: &mut R, max: usize) -> Result<String, String> {
    let mut raw = Vec::new();
    r.by_ref()
        .take(max.saturating_add(1) as u64)
        .read_until(b'\n', &mut raw)
        .map_err(|e| e.to_string())?;
    let qua = raw.len() > max;
    if qua && !raw.ends_with(b"\n") {
        loop {
            let mut bo = Vec::new();
            let n = r
                .by_ref()
                .take(8192)
                .read_until(b'\n', &mut bo)
                .map_err(|e| e.to_string())?;
            if n == 0 || bo.ends_with(b"\n") {
                break;
            }
        }
    }
    if qua {
        return Err(format!("stdin vượt trần {max} byte"));
    }
    let mut line =
        String::from_utf8(raw).map_err(|_| "stream did not contain valid UTF-8".to_string())?;
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    Ok(line)
}

impl IoHost for IoHostNative {
    fn eprint(&mut self, s: &str) -> Result<(), String> {
        // `Stderr` không đệm; ghi từng mảnh là đủ, không cần flush.
        std::io::stderr()
            .write_all(s.as_bytes())
            .map_err(|e| e.to_string())
    }

    fn eprintln(&mut self, s: &str) -> Result<(), String> {
        let mut err = std::io::stderr();
        err.write_all(s.as_bytes())
            .and_then(|()| err.write_all(b"\n"))
            .map_err(|e| e.to_string())
    }

    fn is_tty(&mut self) -> bool {
        std::io::stdout().is_terminal()
    }

    fn read_stdin(&mut self) -> Result<String, String> {
        /// Trần 8 MiB — cùng mức cap thân HTTP/HTTP request.
        const MAX: usize = 8 * 1024 * 1024;
        let mut buf = Vec::new();
        let stdin = std::io::stdin();
        stdin
            .lock()
            .take((MAX + 1) as u64)
            .read_to_end(&mut buf)
            .map_err(|e| e.to_string())?;
        if buf.len() > MAX {
            return Err(format!("stdin vượt trần {MAX} byte"));
        }
        Ok(String::from_utf8_lossy(&buf).into_owned())
    }

    fn read_line(&mut self) -> Result<String, String> {
        /// Trần 8 MiB cho một dòng, cùng mức với `read_stdin`.
        const MAX: usize = 8 * 1024 * 1024;
        let stdin = std::io::stdin();
        let mut lock = stdin.lock();
        doc_dong_co_tran(&mut lock, MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghi_stderr_khong_loi() {
        let mut h = IoHostNative;
        // Test harness bắt stderr; chỉ cần không trả Err.
        h.eprint("").expect("eprint rỗng");
        h.eprintln("").expect("eprintln rỗng");
    }

    #[test]
    fn is_tty_tra_bool() {
        let mut h = IoHostNative;
        let _ = h.is_tty(); // giá trị phụ thuộc harness; chỉ khoá kiểu/không panic
    }
    #[test]
    fn st1083_doc_dong_co_tran_xa_du_dong_sau() {
        let mut r = std::io::Cursor::new(b"hello\r\nworld\n".to_vec());
        assert_eq!(doc_dong_co_tran(&mut r, 10).unwrap(), "hello");
        assert_eq!(doc_dong_co_tran(&mut r, 10).unwrap(), "world");
        assert_eq!(doc_dong_co_tran(&mut r, 10).unwrap(), "");
        let data = format!("{}\nhello\n", "a".repeat(100)).into_bytes();
        let mut r2 = std::io::Cursor::new(data);
        let e = doc_dong_co_tran(&mut r2, 10).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
        assert_eq!(doc_dong_co_tran(&mut r2, 10).unwrap(), "hello");
    }
}
