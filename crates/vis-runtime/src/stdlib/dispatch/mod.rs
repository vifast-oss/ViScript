// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-325a (R1 headroom)** — dispatch `std.*` tách theo miền từ `stdlib.rs`, chuyển
//! **nguyên văn**, không đổi ngữ nghĩa/opcode/VBC1/cache.
//!
//! `stdlib::call_by_id` vẫn là `match` **vét cạn compile-time** (không `_ =>`) — router chuyển
//! `StdId` tới đúng miền; mỗi `goi` ở đây có nhánh dự phòng `unreachable!()` (lỗi nội bộ rõ,
//! không im lặng) để bảo vệ khi router lệch. Số hàm std hiện hành xem `StdId::COUNT`
//! / `agent/API-STD.txt` (không ghim số ở comment).

pub(crate) mod args;
pub(crate) mod base64;
pub(crate) mod bit;
pub(crate) mod bytes;
pub(crate) mod coll;
pub(crate) mod compress;
pub(crate) mod crypto;
pub(crate) mod csv;
pub(crate) mod decimal;
pub(crate) mod env;
pub(crate) mod fsnet;
pub(crate) mod hash;
pub(crate) mod ini;
pub(crate) mod io;
pub(crate) mod json;
pub(crate) mod list;
pub(crate) mod log;
pub(crate) mod map;
pub(crate) mod math;
pub(crate) mod proc;
pub(crate) mod rand;
pub(crate) mod regex;
pub(crate) mod semver;
pub(crate) mod shell;
pub(crate) mod sqlite;
pub(crate) mod str;
pub(crate) mod stream_io;
pub(crate) mod sync;
pub(crate) mod term;
pub(crate) mod testing;
pub(crate) mod text;
pub(crate) mod time_json;
pub(crate) mod time_sleep;
pub(crate) mod time_types;
pub(crate) mod toml;
pub(crate) mod url;

#[cfg(test)]
mod fuzz_decode;
