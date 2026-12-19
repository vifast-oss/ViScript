// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1387 (ADR-039 / 0.13-5c)** — [`EnvGuard`]/[`IoGuard`]: cưỡng chế `cap[Env]`/`cap[Term]`
//! ở biên host native, cùng mẫu [`super::FsGuard`]/[`crate::net_quyen::NetGuard`].
//!
//! - [`EnvGuard`] kiểm `cap[Env]` trước khi đọc biến (`get`/`has`/`get_or`/`require` qua tầng
//!   dispatch); `vars()` chỉ trả biến được phép (không rò biến ngoài allowlist); metadata
//!   `os`/`arch`/`home_dir`/`temp_dir` theo chính sách [`super::Quyen::kiem_env_meta`].
//! - [`IoGuard`] kiểm `cap[Term]` cho `is_tty`/`read_stdin`/`read_line`; `eprint`/`eprintln`
//!   (stderr chẩn đoán/log) **không** cần `cap[Term]`.
//!
//! Tầng dispatch đã kiểm quyền qua `Host::kiem_cap_env*`/`Host::kiem_cap_term` để đổi `Err`
//! thành trap `VS0604`; các kiểm tra trong guard là phòng thủ theo chiều sâu (gọi trực tiếp
//! host cũng không lọt dữ liệu).

use vis_core::host::{EnvHost, IoHost};

use super::Quyen;

/// Bọc `EnvHost` để cưỡng chế `cap[Env]`.
pub struct EnvGuard<'a> {
    pub trong: &'a mut dyn EnvHost,
    pub quyen: &'a Quyen,
}

impl EnvHost for EnvGuard<'_> {
    fn get(&mut self, name: &str) -> Option<String> {
        if self.quyen.bat && !self.quyen.env_cho_phep(name) {
            return None;
        }
        self.trong.get(name)
    }

    fn has(&mut self, name: &str) -> bool {
        if self.quyen.bat && !self.quyen.env_cho_phep(name) {
            return false;
        }
        self.trong.has(name)
    }

    /// Chỉ trả biến được `cap[Env]` cho phép; allowlist `@ "NAME"` ⇒ tối đa đúng biến đó.
    fn vars(&mut self) -> Vec<(String, String)> {
        let mut ds = self.trong.vars();
        if self.quyen.bat {
            ds.retain(|(k, _)| self.quyen.env_cho_phep(k));
        }
        ds
    }

    fn os(&mut self) -> String {
        if self.quyen.bat && self.quyen.kiem_env_meta("os").is_err() {
            return String::new();
        }
        self.trong.os()
    }

    fn arch(&mut self) -> String {
        if self.quyen.bat && self.quyen.kiem_env_meta("arch").is_err() {
            return String::new();
        }
        self.trong.arch()
    }

    fn home_dir(&mut self) -> Option<String> {
        if self.quyen.bat && self.quyen.kiem_env_meta("home_dir").is_err() {
            return None;
        }
        self.trong.home_dir()
    }

    fn temp_dir(&mut self) -> Result<String, String> {
        if self.quyen.bat {
            self.quyen.kiem_env_meta("temp_dir")?;
        }
        self.trong.temp_dir()
    }

    fn kiem_quyen_env(&mut self, name: &str) -> Result<(), String> {
        self.quyen.kiem_env(name)
    }

    fn kiem_quyen_env_vars(&mut self) -> Result<(), String> {
        self.quyen.kiem_env_vars()
    }

    fn kiem_quyen_env_meta(&mut self, loai: &str) -> Result<(), String> {
        self.quyen.kiem_env_meta(loai)
    }

    fn kiem_quyen_term(&mut self) -> Result<(), String> {
        self.quyen.kiem_term()
    }

    /// Chỉ các biến cấu hình cố định của `std/log`/`std/term` được đọc nội bộ; mọi tên khác
    /// vẫn qua [`EnvGuard::get`] (kiểm `cap[Env]`).
    fn get_cau_hinh(&mut self, name: &str) -> Option<String> {
        if matches!(
            name,
            "VIS_LOG_LEVEL" | "VIS_LOG_FORMAT" | "NO_COLOR" | "CLICOLOR" | "TERM" | "COLORTERM"
        ) {
            self.trong.get(name)
        } else {
            self.get(name)
        }
    }
}

/// Bọc `IoHost` để cưỡng chế `cap[Term]`.
pub struct IoGuard<'a> {
    pub trong: &'a mut dyn IoHost,
    pub quyen: &'a Quyen,
}

impl IoHost for IoGuard<'_> {
    fn eprint(&mut self, s: &str) -> Result<(), String> {
        self.trong.eprint(s)
    }

    fn eprintln(&mut self, s: &str) -> Result<(), String> {
        self.trong.eprintln(s)
    }

    fn is_tty(&mut self) -> bool {
        if self.quyen.bat && self.quyen.kiem_term().is_err() {
            return false;
        }
        self.trong.is_tty()
    }

    fn read_stdin(&mut self) -> Result<String, String> {
        if self.quyen.bat {
            self.quyen.kiem_term()?;
        }
        self.trong.read_stdin()
    }

    fn read_line(&mut self) -> Result<String, String> {
        if self.quyen.bat {
            self.quyen.kiem_term()?;
        }
        self.trong.read_line()
    }

    fn kiem_quyen_term(&mut self) -> Result<(), String> {
        self.quyen.kiem_term()
    }
}
