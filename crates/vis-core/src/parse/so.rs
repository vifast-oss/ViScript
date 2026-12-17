// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1235** — parse số **chữ số thuần** dùng chung: chỉ ASCII 0-9 (thập phân) hoặc
//! `0-9a-fA-F` (hex), ít nhất 1 ký tự. Chặn `+5`/`+3` mà `str::parse` và
//! `from_str_radix` của Rust vẫn nhận.

/// Có ít nhất 1 ký tự và toàn bộ là chữ số thập phân ASCII?
pub fn chi_chu_so(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Có ít nhất 1 ký tự và toàn bộ là chữ số hex ASCII?
pub fn chi_hex(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Giá trị một byte hex (`0-9a-fA-F`), `None` với ký tự khác (kể cả `+`).
pub fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_thap_phan<T: std::str::FromStr>(s: &str) -> Option<T> {
    if !chi_chu_so(s) {
        return None;
    }
    s.parse::<T>().ok()
}

/// Parse số thập phân thuần sang `u8`; rỗng/ký tự lạ/tràn ⇒ `None`.
pub fn parse_u8(s: &str) -> Option<u8> {
    parse_thap_phan(s)
}

/// Parse số thập phân thuần sang `u16`; rỗng/ký tự lạ/tràn ⇒ `None`.
pub fn parse_u16(s: &str) -> Option<u16> {
    parse_thap_phan(s)
}

/// Parse số thập phân thuần sang `usize`; rỗng/ký tự lạ/tràn ⇒ `None`.
pub fn parse_usize(s: &str) -> Option<usize> {
    parse_thap_phan(s)
}

/// Parse số thập phân thuần sang `u64`; rỗng/ký tự lạ/tràn ⇒ `None`.
pub fn parse_u64(s: &str) -> Option<u64> {
    parse_thap_phan(s)
}

/// Parse hex thuần sang `u8`; rỗng/ký tự lạ/tràn ⇒ `None`.
pub fn parse_hex_u8(s: &str) -> Option<u8> {
    if !chi_hex(s) {
        return None;
    }
    u8::from_str_radix(s, 16).ok()
}

/// Parse hex thuần sang `u16`; rỗng/ký tự lạ/tràn ⇒ `None`.
pub fn parse_hex_u16(s: &str) -> Option<u16> {
    if !chi_hex(s) {
        return None;
    }
    u16::from_str_radix(s, 16).ok()
}

/// Parse hex thuần sang `usize`; rỗng/ký tự lạ/tràn ⇒ `None`.
pub fn parse_hex_usize(s: &str) -> Option<usize> {
    if !chi_hex(s) {
        return None;
    }
    usize::from_str_radix(s, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thap_phan_chan_dau_cong_rong_va_tran() {
        assert!(chi_chu_so("0"));
        assert!(chi_chu_so("0429"));
        assert!(!chi_chu_so(""));
        assert!(!chi_chu_so("+5"));
        assert!(!chi_chu_so("-1"));
        assert!(!chi_chu_so(" 5"));
        assert!(!chi_chu_so("5a"));
        assert_eq!(parse_u8("255"), Some(255));
        assert_eq!(parse_u8("256"), None);
        assert_eq!(parse_u8("+1"), None);
        assert_eq!(parse_u16("65535"), Some(65535));
        assert_eq!(parse_u16("65536"), None);
        assert_eq!(parse_u16(""), None);
        assert_eq!(parse_usize("0"), Some(0));
        assert_eq!(parse_usize("184467440737095516160"), None);
        assert_eq!(parse_u64("42"), Some(42));
    }

    #[test]
    fn hex_chan_dau_cong_khac_va_tran() {
        assert!(chi_hex("0aF"));
        assert!(!chi_hex(""));
        assert!(!chi_hex("+1"));
        assert!(!chi_hex("0x10"));
        assert_eq!(hex_val(b'a'), Some(10));
        assert_eq!(hex_val(b'F'), Some(15));
        assert_eq!(hex_val(b'+'), None);
        assert_eq!(parse_hex_u8("ff"), Some(255));
        assert_eq!(parse_hex_u8("100"), None);
        assert_eq!(parse_hex_u8("+1"), None);
        assert_eq!(parse_hex_u16("00ff"), Some(255));
        assert_eq!(parse_hex_u16("10000"), None);
        assert_eq!(parse_hex_usize("2a"), Some(42));
        assert_eq!(parse_hex_usize("+2a"), None);
    }
}
