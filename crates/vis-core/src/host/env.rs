// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — host **môi trường** (`std.env.*`). `vis-core` không biết OS:
//! host native cài trait, WASI/thiếu host ⇒ `None` ⇒ tầng dispatch trả `VS0604`.
//!
//! Mọi method chỉ **đọc**; không có side effect. `get`/`home_dir` trả `Option` (không có biến
//! hoặc giá trị không phải UTF-8 ⇒ `None`), `vars` trả `Vec` để host kiểm soát thứ tự và
//! runtime sắp lại tất định trước khi dựng `map[str, str]`.

pub trait EnvHost {
    /// Giá trị biến môi trường `name`; thiếu/không UTF-8 ⇒ `None`.
    fn get(&mut self, name: &str) -> Option<String>;

    /// Có biến `name` hay không — `true` kể cả giá trị rỗng (`VAR=`).
    fn has(&mut self, name: &str) -> bool;

    /// Toàn bộ biến môi trường (cặp tên/giá trị UTF-8); runtime sắp theo tên.
    fn vars(&mut self) -> Vec<(String, String)>;

    /// Tên hệ điều hành của **máy đang chạy** (`"linux"`, `"macos"`, `"windows"`, `"wasi"`, …).
    fn os(&mut self) -> String;

    /// Tên kiến trúc CPU của máy đang chạy (`"x86_64"`, `"aarch64"`, `"wasm32"`, …).
    fn arch(&mut self) -> String;

    /// Thư mục cá nhân; không có/không UTF-8 ⇒ `None`.
    fn home_dir(&mut self) -> Option<String>;

    /// Thư mục tạm của hệ điều hành; lỗi/không UTF-8 ⇒ `Err`.
    fn temp_dir(&mut self) -> Result<String, String>;

    /// **ST-1387 (ADR-039 / 0.13-5c)** — kiểm `cap[Env]` cho đọc biến `name`.
    /// Host native bọc [`crate::host::EnvHost`] bằng guard quyền của CLI; mock/host cũ mặc
    /// định cho qua để không vỡ bề mặt hiện có.
    fn kiem_quyen_env(&mut self, _name: &str) -> Result<(), String> {
        Ok(())
    }

    /// **ST-1387** — kiểm `cap[Env]` cho `env.vars` (guard tự lọc từng biến theo allowlist).
    fn kiem_quyen_env_vars(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// **ST-1387** — kiểm `cap[Env]` cho thao tác metadata (`os`, `arch`, `home_dir`,
    /// `temp_dir`) đi qua host môi trường; `loai` là tên hàm không tiền tố (`"os"`, …).
    fn kiem_quyen_env_meta(&mut self, _loai: &str) -> Result<(), String> {
        Ok(())
    }

    /// **ST-1387** — kiểm `cap[Term]` khi `std/term` đọc môi trường qua host này (mock mặc
    /// định cho qua).
    fn kiem_quyen_term(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// **ST-1387** — đọc biến cấu hình **nội bộ** cho `std/log` (`VIS_LOG_LEVEL`,
    /// `VIS_LOG_FORMAT`) và `std/term` (`NO_COLOR`, `CLICOLOR`, `TERM`, `COLORTERM`).
    ///
    /// Không phải API người dùng: mặc định đi qua [`get`](Self::get); guard CLI chỉ cho đúng
    /// các tên cấu hình cố định này đi thẳng (không mở đọc biến môi trường bất kỳ). Chương
    /// trình gọi `env.get(...)` vẫn bị kiểm `cap[Env]` ở tầng dispatch trước khi tới host.
    fn get_cau_hinh(&mut self, name: &str) -> Option<String> {
        self.get(name)
    }
}
