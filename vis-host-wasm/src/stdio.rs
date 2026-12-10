// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-299a (VD-277)** — stdout/stderr của host WASI.
//!
//! Hai chế độ: [`Dich::That`] ghi ngay ra fd 1/2 (WASI), [`Dich::Bo`] gom vào bộ đệm để test
//! tất định. Broken pipe là **lỗi trả về**, không panic; caller quyết định thoát.

use std::io::{self, Write};

/// Đích của stdio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dich {
    /// Ghi thật ra stdout/stderr của tiến trình.
    That,
    /// Gom vào bộ đệm (test).
    Bo,
}

/// Bộ đôi stdout/stderr.
#[derive(Debug)]
pub struct Stdio {
    dich: Dich,
    out: Vec<u8>,
    err: Vec<u8>,
}

impl Stdio {
    /// Ghi thật.
    pub fn that() -> Self {
        Self {
            dich: Dich::That,
            out: Vec::new(),
            err: Vec::new(),
        }
    }

    /// Gom bộ đệm.
    pub fn bo() -> Self {
        Self {
            dich: Dich::Bo,
            out: Vec::new(),
            err: Vec::new(),
        }
    }

    /// Chế độ hiện tại.
    pub fn dich(&self) -> Dich {
        self.dich
    }

    /// Ghi `s` ra stdout; `BrokenPipe` ⇒ `Err` (không panic).
    pub fn ghi_out(&mut self, s: &str) -> Result<(), String> {
        match self.dich {
            Dich::Bo => {
                self.out.extend_from_slice(s.as_bytes());
                Ok(())
            }
            Dich::That => {
                let mut w = io::stdout().lock();
                w.write_all(s.as_bytes())
                    .and_then(|()| w.flush())
                    .map_err(|e| format!("không ghi được stdout: {e}"))
            }
        }
    }

    /// Ghi `s` ra stderr; `BrokenPipe` ⇒ `Err` (không panic).
    pub fn ghi_err(&mut self, s: &str) -> Result<(), String> {
        match self.dich {
            Dich::Bo => {
                self.err.extend_from_slice(s.as_bytes());
                Ok(())
            }
            Dich::That => {
                let mut w = io::stderr().lock();
                w.write_all(s.as_bytes())
                    .and_then(|()| w.flush())
                    .map_err(|e| format!("không ghi được stderr: {e}"))
            }
        }
    }

    /// Bộ đệm stdout (chỉ có nghĩa ở [`Dich::Bo`]).
    pub fn out(&self) -> &[u8] {
        &self.out
    }

    /// Bộ đệm stderr (chỉ có nghĩa ở [`Dich::Bo`]).
    pub fn err(&self) -> &[u8] {
        &self.err
    }
}

/// Host I/O phụ cho bản WASM (VD-595): ghi stderr thật, đọc dòng từ hàng đợi
/// nhập lấy từ biến môi trường `VIS_INPUT` do Worker trên web truyền vào.
/// Stdin thật của WASI đã là mã nguồn (chế độ `--stdin`), nên dữ liệu nhập
/// của chương trình đi qua env thay vì fd 0.
#[derive(Debug, Default)]
pub struct WasiIo {
    con_lai: String,
}

impl WasiIo {
    /// Hàng đợi nhập khởi tạo từ `VIS_INPUT` (rỗng khi vắng).
    pub fn tu_env() -> Self {
        Self {
            con_lai: std::env::var("VIS_INPUT").unwrap_or_default(),
        }
    }
}

impl vis_core::host::IoHost for WasiIo {
    fn eprint(&mut self, s: &str) -> Result<(), String> {
        Stdio::that().ghi_err(s)
    }

    fn eprintln(&mut self, s: &str) -> Result<(), String> {
        let mut st = Stdio::that();
        st.ghi_err(s)?;
        st.ghi_err("\n")
    }

    fn is_tty(&mut self) -> bool {
        false
    }

    fn read_stdin(&mut self) -> Result<String, String> {
        Ok(std::mem::take(&mut self.con_lai))
    }

    fn read_line(&mut self) -> Result<String, String> {
        if self.con_lai.is_empty() {
            return Ok(String::new());
        }
        match self.con_lai.find('\n') {
            Some(i) => {
                let line: String = self.con_lai.drain(..=i).collect();
                Ok(line.trim_end_matches(['\n', '\r']).to_string())
            }
            None => Ok(std::mem::take(&mut self.con_lai)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bo_gom_dung_thu_tu() {
        let mut s = Stdio::bo();
        s.ghi_out("a").unwrap();
        s.ghi_out("b").unwrap();
        s.ghi_err("x").unwrap();
        assert_eq!(s.out(), b"ab");
        assert_eq!(s.err(), b"x");
        assert_eq!(s.dich(), Dich::Bo);
    }
}
