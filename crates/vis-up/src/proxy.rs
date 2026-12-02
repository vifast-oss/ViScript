// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403b** — multi-call proxy `vis` (ADR-011 §2.2).

use std::ffi::OsStr;

/// Kiểm tra `argv[0]` có phải chế độ proxy `vis` hay không.
pub fn la_che_do_proxy(arg0: Option<&OsStr>) -> bool {
    let Some(a) = arg0 else { return false };
    let stem = std::path::Path::new(a)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    stem.eq_ignore_ascii_case("vis")
}
