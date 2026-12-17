// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1235** — giải mã percent (`%XX` hai chữ số hex chặt, chặn `%+5`) dùng chung cho
//! HTTP server (`vis-http`), LSP URI (`vis-lsp`) và nơi khác.

use super::so::hex_val;

/// Giải mã percent **chặt**: `%XX` phải đủ 2 chữ số hex ASCII; `cong` ⇒ `+` thành space
/// (query form). Lỗi `%` hỏng/UTF-8 hỏng ⇒ `Err` với thông điệp ổn định cũ.
pub fn giai_ma(s: &str, cong: bool) -> Result<String, String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => {
                let h = b
                    .get(i + 1)
                    .and_then(|&x| hex_val(x))
                    .ok_or_else(|| format!("`%` không hợp lệ tại byte {i}"))?;
                let l = b
                    .get(i + 2)
                    .and_then(|&x| hex_val(x))
                    .ok_or_else(|| format!("`%` không hợp lệ tại byte {i}"))?;
                out.push((h << 4) | l);
                i += 3;
            }
            b'+' if cong => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| "chuỗi sau percent-decode không phải UTF-8".to_string())
}

/// Giải mã percent **khoan dung** (LSP): `%XX` hex hợp lệ được giải mã; `%` không theo sau
/// đủ 2 hex hợp lệ được giữ nguyên. UTF-8 hỏng sau giải mã ⇒ `None`.
pub fn giai_ma_khoan_dung(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex_val(b[i + 1]), hex_val(b[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giai_ma_chat_va_loi_on_dinh() {
        assert_eq!(giai_ma("a%20b", false).unwrap(), "a b");
        assert_eq!(giai_ma("a+b", true).unwrap(), "a b");
        assert_eq!(giai_ma("a+b", false).unwrap(), "a+b");
        assert_eq!(giai_ma("%e1%ba%bf", false).unwrap(), "ế");
        assert_eq!(
            giai_ma("%zz", false).unwrap_err(),
            "`%` không hợp lệ tại byte 0"
        );
        assert_eq!(
            giai_ma("%+5", false).unwrap_err(),
            "`%` không hợp lệ tại byte 0"
        );
        assert_eq!(
            giai_ma("%", false).unwrap_err(),
            "`%` không hợp lệ tại byte 0"
        );
        assert_eq!(
            giai_ma("a%", false).unwrap_err(),
            "`%` không hợp lệ tại byte 1"
        );
        assert_eq!(
            giai_ma("%FF", false).unwrap_err(),
            "chuỗi sau percent-decode không phải UTF-8"
        );
    }

    #[test]
    fn giai_ma_khoan_dung_giu_percent_hong() {
        assert_eq!(giai_ma_khoan_dung("a%20b").as_deref(), Some("a b"));
        assert_eq!(giai_ma_khoan_dung("a%zzb").as_deref(), Some("a%zzb"));
        assert_eq!(giai_ma_khoan_dung("a%+5b").as_deref(), Some("a%+5b"));
        assert_eq!(giai_ma_khoan_dung("%+A").as_deref(), Some("%+A"));
        assert_eq!(giai_ma_khoan_dung("%").as_deref(), Some("%"));
        assert_eq!(giai_ma_khoan_dung("%FF"), None);
    }
}
