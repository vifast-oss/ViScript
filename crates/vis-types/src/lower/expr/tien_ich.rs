// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A4** — hàm tự do dùng chung của `lower::expr` (`first_known`, `giai_escape`,
//! `tach_spec`, `bo_opt`), tách khỏi `expr.rs` để giữ tệp ≤ 1.000 dòng (**chỉ di chuyển mã**).
//! `expr.rs` re-export `pub(super) use tien_ich::*;` nên `chuoi.rs`/`goi/*` giữ nguyên `super::*`.

use super::*;

/// Kiểu "đã biết" đầu tiên trong danh sách; `Type::Error` nếu không có.
pub(crate) fn first_known(it: impl Iterator<Item = Type>) -> Type {
    for t in it {
        if !t.is_error_or_unknown() {
            return t;
        }
    }
    Type::Unknown
}

/// Giải một escape trong chuỗi (`\n`, `\t`, `\"`, `\\`, `\{`, …) — trả (ký tự, số byte đã dùng
/// sau dấu `\`).
/// **VD-241 §3/T4 (A0, 2026-11-19)** — giải mã escape sa `\`; hợp lệ thì trả `(ký tự, số byte)`,
/// sai hoặc không-known-escape thì `Err(VS0102)`. Hỗ trợ: `\n \t \r \0 \\ \" \' \{ \} \u{…}`.
pub(crate) fn giai_escape(sau: &str) -> Result<(char, usize), u16> {
    let mut it = sau.chars();
    match it.next() {
        Some('n') => Ok(('\n', 1)),
        Some('t') => Ok(('\t', 1)),
        Some('r') => Ok(('\r', 1)),
        Some('0') => Ok(('\0', 1)),
        Some('\\') => Ok(('\\', 1)),
        Some('"') => Ok(('"', 1)),
        Some('\'') => Ok(('\'', 1)),
        Some('{') => Ok(('{', 1)),
        Some('}') => Ok(('}', 1)),
        Some('u') => {
            // `\u{XXXXXX}` — 1..=6 chữ hex; giá trị phải là Unicode scalar hợp lệ.
            let rest = &sau[1..];
            if !rest.starts_with('{') {
                return Err(102);
            }
            let Some(close) = rest.find('}') else {
                return Err(102);
            };
            let hex = &rest[1..close];
            if hex.is_empty() || hex.len() > 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(102);
            }
            let v = u32::from_str_radix(hex, 16).map_err(|_| 102u16)?;
            let ch = char::from_u32(v).ok_or(102u16)?;
            Ok((ch, 1 + 1 + hex.len() + 1)) // 'u' + '{' + hex + '}'
        }
        Some(_) => Err(102), // escape không hợp lệ — trùng luật ở lexer (VS0102).
        None => Err(102),
    }
}

/// **R6c (VD-178)**: tách `expr` và `:spec` ở **độ sâu ngoặc 0** của một chỗ nội suy.
pub(crate) fn tach_spec(inner: &str) -> (&str, Option<String>) {
    let mut depth = 0usize;
    for (idx, ch) in inner.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => {
                return (&inner[..idx], Some(inner[idx + 1..].to_string()));
            }
            _ => {}
        }
    }
    (inner, None)
}

/// **VD-263** — bỏ mọi lớp `Option` ngoài cùng của **kiểu mong đợi**: constructor dựng kiểu lõi
/// (`G[int?]`) rồi biên annot mới nâng cả giá trị lên `G[int?]?`.
pub(crate) fn bo_opt(t: &Type) -> &Type {
    let mut cur = t;
    while let Type::Opt(inner) = cur {
        cur = inner;
    }
    cur
}
