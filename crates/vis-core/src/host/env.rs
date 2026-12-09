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
}
