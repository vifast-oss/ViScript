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

    /// **Sóng 121 (VD-518)** — đọc **toàn bộ stdin** tới EOF (cap 8 MiB, UTF-8 lossy).
    ///
    /// Mặc định `Err` để host cũ/mock không phải sửa; host native override. Hàm **chặn**
    /// luồng gọi — dispatch từ chối khi frame async bật, không để scheduler đứng.
    fn read_stdin(&mut self) -> Result<String, String> {
        Err("read_stdin chưa hỗ trợ".to_string())
    }

    /// **VD-595** — đọc **một dòng** từ stdin, bỏ ký tự xuống dòng ở cuối dòng.
    ///
    /// Hết đầu vào (EOF) trả `Ok("")`. Mặc định `Err` để host cũ/mock không phải sửa;
    /// host native override đọc dòng thật, host WASM lấy từ hàng đợi nhập
    /// (`VIS_INPUT`). Cũng chặn luồng gọi như [`Self::read_stdin`].
    fn read_line(&mut self) -> Result<String, String> {
        Err("read_line chưa hỗ trợ".to_string())
    }

    /// **ST-1387 (ADR-039 / 0.13-5c)** — kiểm `cap[Term]` cho `io.is_tty`/`io.read_line`/
    /// `io.read_stdin`; host native bọc guard quyền của CLI, mock/host cũ mặc định cho qua.
    fn kiem_quyen_term(&mut self) -> Result<(), String> {
        Ok(())
    }
}
