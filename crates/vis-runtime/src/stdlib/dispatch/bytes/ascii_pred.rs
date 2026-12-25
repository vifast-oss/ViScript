// SPDX-License-Identifier: MIT OR Apache-2.0
// ST-1547 (0.38-1/VD-1100/ADR-069) + ST-1550 (0.39-1/VD-1102/ADR-070): `bytes.is_ascii*` — 11 vị
// từ ASCII trên `bytes`, khớp bảng Rust `u8::is_ascii*`/`[u8]::is_ascii` và quy ước
// `str.is_ascii*`: `is_ascii` rỗng ⇒ true, các vị từ nhóm rỗng ⇒ false; nhị phân thật kể cả
// `0x80..=0xFF`; không cấp phát, dừng sớm.
use super::*;

pub(super) fn goi(id: StdId, data: &[u8]) -> R<Value> {
    let ok = match id {
        StdId::BytesIsAscii => data.iter().all(|b| b.is_ascii()),
        StdId::BytesIsAsciiDigit => !data.is_empty() && data.iter().all(|b| b.is_ascii_digit()),
        StdId::BytesIsAsciiAlphabetic => {
            !data.is_empty() && data.iter().all(|b| b.is_ascii_alphabetic())
        }
        StdId::BytesIsAsciiAlphanumeric => {
            !data.is_empty() && data.iter().all(|b| b.is_ascii_alphanumeric())
        }
        StdId::BytesIsAsciiWhitespace => {
            !data.is_empty() && data.iter().all(|b| b.is_ascii_whitespace())
        }
        StdId::BytesIsAsciiHexdigit => {
            !data.is_empty() && data.iter().all(|b| b.is_ascii_hexdigit())
        }
        StdId::BytesIsAsciiLowercase => {
            !data.is_empty() && data.iter().all(|b| b.is_ascii_lowercase())
        }
        StdId::BytesIsAsciiUppercase => {
            !data.is_empty() && data.iter().all(|b| b.is_ascii_uppercase())
        }
        StdId::BytesIsAsciiControl => !data.is_empty() && data.iter().all(|b| b.is_ascii_control()),
        StdId::BytesIsAsciiGraphic => !data.is_empty() && data.iter().all(|b| b.is_ascii_graphic()),
        StdId::BytesIsAsciiPunctuation => {
            !data.is_empty() && data.iter().all(|b| b.is_ascii_punctuation())
        }
        _ => unreachable!("dispatch::bytes::ascii_pred chỉ nhận vị từ is_ascii*"),
    };
    Ok(Value::Bool(ok))
}
