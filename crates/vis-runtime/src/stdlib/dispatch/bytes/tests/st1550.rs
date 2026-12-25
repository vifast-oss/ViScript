// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn st1550_is_ascii_class_predicates() {
    let kiem = |id: StdId, data: &[u8]| match goi1(id, Value::Bytes(data.to_vec())) {
        Value::Bool(b) => b,
        other => panic!("cần bool, được {other:?}"),
    };
    let ids = [
        (
            StdId::BytesIsAsciiHexdigit,
            (|b: u8| b.is_ascii_hexdigit()) as fn(u8) -> bool,
        ),
        (StdId::BytesIsAsciiLowercase, |b: u8| b.is_ascii_lowercase()),
        (StdId::BytesIsAsciiUppercase, |b: u8| b.is_ascii_uppercase()),
        (StdId::BytesIsAsciiControl, |b: u8| b.is_ascii_control()),
        (StdId::BytesIsAsciiGraphic, |b: u8| b.is_ascii_graphic()),
        (StdId::BytesIsAsciiPunctuation, |b: u8| {
            b.is_ascii_punctuation()
        }),
    ];
    for (id, f) in ids {
        for b in 0u8..=255 {
            assert_eq!(kiem(id, &[b]), f(b), "{id:?} byte {b:#04x}");
        }
        assert!(!kiem(id, b""), "rỗng phải false cho {id:?}");
    }
    // Mẫu trộn + biên 0x20/0x21/0x7E/0x7F/0x80.
    assert!(kiem(StdId::BytesIsAsciiHexdigit, b"09aAfF"));
    assert!(!kiem(StdId::BytesIsAsciiHexdigit, b"0g"));
    assert!(!kiem(StdId::BytesIsAsciiHexdigit, b"0\x80"));
    assert!(kiem(StdId::BytesIsAsciiLowercase, b"az"));
    assert!(!kiem(StdId::BytesIsAsciiLowercase, b"aA"));
    assert!(kiem(StdId::BytesIsAsciiUppercase, b"AZ"));
    assert!(!kiem(StdId::BytesIsAsciiUppercase, b"Aa"));
    assert!(kiem(
        StdId::BytesIsAsciiControl,
        b"\x00\x09\x0a\x0d\x1f\x7f"
    ));
    assert!(!kiem(StdId::BytesIsAsciiControl, b" "));
    assert!(kiem(StdId::BytesIsAsciiGraphic, b"!~"));
    assert!(!kiem(StdId::BytesIsAsciiGraphic, b" "));
    assert!(!kiem(StdId::BytesIsAsciiGraphic, b"\x7f"));
    assert!(kiem(StdId::BytesIsAsciiPunctuation, b"!@#[]{}~"));
    assert!(!kiem(StdId::BytesIsAsciiPunctuation, b"a0"));
    assert!(!kiem(StdId::BytesIsAsciiPunctuation, b" "));
    assert!(!kiem(StdId::BytesIsAsciiPunctuation, b"!\x80"));
}
