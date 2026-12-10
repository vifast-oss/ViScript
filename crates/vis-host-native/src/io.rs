// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — `IoHost` native: stderr + kiểm terminal stdout.

use std::io::{BufRead, IsTerminal, Read, Write};

use vis_core::host::IoHost;

/// Host I/O phụ thật của tiến trình native.
#[derive(Debug, Default, Clone, Copy)]
pub struct IoHostNative;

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
        let mut line = String::new();
        let stdin = std::io::stdin();
        stdin
            .lock()
            .take((MAX + 1) as u64)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        if line.len() > MAX {
            return Err(format!("stdin vượt trần {MAX} byte"));
        }
        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }
        Ok(line)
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
}
