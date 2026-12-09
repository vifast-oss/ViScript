// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — host **I/O phụ** (`std.io.eprint/eprintln/is_tty`). Chỉ stderr và
//! kiểm terminal; `print` vẫn là builtin ghi `stdout` của engine. Thiếu host ⇒ `VS0604`.
//!
//! `eprint*` trả `Result` vì ghi stderr có thể hỏng (broken pipe/đầy đĩa); `is_tty` chỉ xét
//! **stdout** — khi stdout bị chuyển vào pipe/tệp thì trả `false`.

pub trait IoHost {
    /// Ghi `s` nguyên văn vào **stderr**, không tự thêm xuống dòng.
    fn eprint(&mut self, s: &str) -> Result<(), String>;

    /// Ghi `s` + `\n` vào **stderr**.
    fn eprintln(&mut self, s: &str) -> Result<(), String>;

    /// `true` ⇔ **stdout** là terminal tương tác.
    fn is_tty(&mut self) -> bool;
}
