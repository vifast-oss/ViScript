// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1235 (VD-929 0.9-A A2)** — parser dùng chung tầng đáy cho HTTP/URL/LSP/`vis-up`:
//! - [`so`] — chữ số thập phân/hex thuần (chặn `+` mà `str::parse`/`from_str_radix` nhận);
//! - [`http_header`] — token RFC 9110, kiểm CTL (cho phép HTAB), tìm `\r\n\r\n`;
//! - [`percent`] — giải mã percent chặt (lỗi) và khoan dung (LSP giữ `%` hỏng).

pub mod http_header;
pub mod ngay_http;
pub mod percent;
pub mod so;
pub mod url;
