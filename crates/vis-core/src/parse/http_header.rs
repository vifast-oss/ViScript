// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1235** — quy tắc header HTTP dùng chung cho client/server/vis-up/LSP:
//! token RFC 9110 tchar, kiểm ký tự điều khiển của field-value (cho phép HTAB 0x09),
//! và tìm dấu kết thúc khối header `\r\n\r\n`.

/// Tên header hợp lệ theo RFC 9110 §5.6.2 (token = 1+ tchar ASCII, không rỗng,
/// không `:`/khoảng trắng/CR/LF).
pub fn la_token(s: &str) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
}

/// Field-value chứa ký tự điều khiển ngoài HTAB: byte `< 0x20` trừ `0x09`, và `0x7F`.
/// (RFC 9110 §5.5 cho phép HTAB trong field-value; VT/FF/CR/LF/NUL bị từ chối.)
pub fn co_ctl(v: &str) -> bool {
    v.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7f)
}

/// Vị trí **byte đầu** của `\r\n\r\n` trong `du`; `None` nếu chưa đủ header.
pub fn tim_ket_thuc_header(du: &[u8]) -> Option<usize> {
    du.windows(4).position(|w| w == b"\r\n\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_rfc_9110_va_ctl_htab() {
        assert!(la_token("Content-Length"));
        assert!(la_token("x-token_!#$%&'*+-.^_`|~"));
        assert!(!la_token(""));
        assert!(!la_token("bad header"));
        assert!(!la_token("bad:header"));
        assert!(!la_token("bad\r\n"));
        assert!(!la_token("tên"));
        assert!(!co_ctl("giá trị\tcó HTAB hợp lệ"));
        assert!(co_ctl("có\0NUL"));
        assert!(co_ctl("có\x0bVT"));
        assert!(co_ctl("có\x7fDEL"));
        assert!(co_ctl("có\r\n"));
    }

    #[test]
    fn tim_ket_thuc_header_crlfcrlf() {
        assert_eq!(tim_ket_thuc_header(b"a\r\nb\r\n\r\nbody"), Some(4));
        assert_eq!(tim_ket_thuc_header(b"a\r\n\r\n"), Some(1));
        assert_eq!(tim_ket_thuc_header(b"a\r\nb\r\n"), None);
    }
}
