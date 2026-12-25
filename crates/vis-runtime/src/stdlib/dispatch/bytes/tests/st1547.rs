// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn st1547_is_ascii_predicates() {
    let kiem = |id: StdId, data: &[u8]| match goi1(id, Value::Bytes(data.to_vec())) {
        Value::Bool(b) => b,
        other => panic!("cần bool, được {other:?}"),
    };
    // Đối chiếu toàn bộ 256 byte đơn với bảng Rust `u8::is_ascii*` và tập whitespace tường minh.
    for b in 0u8..=255 {
        let ws = matches!(b, b' ' | b'\t' | b'\n' | 0x0C | b'\r');
        assert_eq!(
            kiem(StdId::BytesIsAscii, &[b]),
            b < 0x80,
            "is_ascii {b:#04x}"
        );
        assert_eq!(
            kiem(StdId::BytesIsAsciiDigit, &[b]),
            b.is_ascii_digit(),
            "digit {b:#04x}"
        );
        assert_eq!(
            kiem(StdId::BytesIsAsciiAlphabetic, &[b]),
            b.is_ascii_alphabetic(),
            "alpha {b:#04x}"
        );
        assert_eq!(
            kiem(StdId::BytesIsAsciiAlphanumeric, &[b]),
            b.is_ascii_alphanumeric(),
            "alnum {b:#04x}"
        );
        assert_eq!(
            kiem(StdId::BytesIsAsciiWhitespace, &[b]),
            ws,
            "space {b:#04x}"
        );
    }
    // Rỗng: `is_ascii` true, bốn vị từ nhóm false (đúng quy ước `str.is_ascii*`).
    assert!(kiem(StdId::BytesIsAscii, b""));
    for id in [
        StdId::BytesIsAsciiDigit,
        StdId::BytesIsAsciiAlphabetic,
        StdId::BytesIsAsciiAlphanumeric,
        StdId::BytesIsAsciiWhitespace,
    ] {
        assert!(!kiem(id, b""), "rỗng phải false cho {id:?}");
    }
    // Chuỗi trộn: một byte sai ở bất kỳ vị trí nào ⇒ false; ngưỡng 0x7F/0x80/0xFF.
    assert!(kiem(StdId::BytesIsAscii, b"abc\x7f"));
    assert!(!kiem(StdId::BytesIsAscii, b"abc\x80"));
    assert!(!kiem(StdId::BytesIsAscii, b"\xff"));
    assert!(kiem(StdId::BytesIsAsciiDigit, b"0123456789"));
    assert!(!kiem(StdId::BytesIsAsciiDigit, b"12a"));
    assert!(!kiem(StdId::BytesIsAsciiDigit, b"1\x80"));
    assert!(kiem(StdId::BytesIsAsciiAlphabetic, b"aZ"));
    assert!(!kiem(StdId::BytesIsAsciiAlphabetic, b"a0"));
    assert!(kiem(StdId::BytesIsAsciiAlphanumeric, b"aZ09"));
    assert!(!kiem(StdId::BytesIsAsciiAlphanumeric, b"a-b"));
    assert!(kiem(StdId::BytesIsAsciiWhitespace, b" \t\n\x0c\r"));
    assert!(!kiem(StdId::BytesIsAsciiWhitespace, b"\x0b"));
    assert!(!kiem(StdId::BytesIsAsciiWhitespace, b"\x00"));
    assert!(!kiem(StdId::BytesIsAsciiWhitespace, b"\xa0"));
    assert!(!kiem(StdId::BytesIsAsciiWhitespace, b" \x80"));
}
