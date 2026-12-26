// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn st1556_remove_strip_prefix_suffix() {
    let b = |xs: &[u8]| Value::Bytes(xs.to_vec());
    let bytes = |v: Value| match v {
        Value::Bytes(x) => x,
        other => panic!("cần bytes, được {other:?}"),
    };
    // remove_prefix / remove_suffix: không lỗi; khớp ⇒ còn lại; không khớp/rỗng ⇒ nguyên data.
    assert_eq!(
        bytes(goi2(StdId::BytesRemovePrefix, b(b"abc"), b(b"ab"))),
        b"c"
    );
    assert_eq!(
        bytes(goi2(StdId::BytesRemovePrefix, b(b"abc"), b(b""))),
        b"abc"
    );
    assert_eq!(
        bytes(goi2(StdId::BytesRemovePrefix, b(b"abc"), b(b"x"))),
        b"abc"
    );
    assert_eq!(
        bytes(goi2(StdId::BytesRemovePrefix, b(b"abc"), b(b"abcd"))),
        b"abc"
    );
    assert_eq!(bytes(goi2(StdId::BytesRemovePrefix, b(b""), b(b""))), b"");
    assert_eq!(
        bytes(goi2(
            StdId::BytesRemovePrefix,
            b(b"\x00\xffab"),
            b(b"\x00\xff")
        )),
        b"ab"
    );
    assert_eq!(
        bytes(goi2(StdId::BytesRemoveSuffix, b(b"abc"), b(b"bc"))),
        b"a"
    );
    assert_eq!(
        bytes(goi2(StdId::BytesRemoveSuffix, b(b"abc"), b(b""))),
        b"abc"
    );
    assert_eq!(
        bytes(goi2(StdId::BytesRemoveSuffix, b(b"abc"), b(b"x"))),
        b"abc"
    );
    assert_eq!(
        bytes(goi2(StdId::BytesRemoveSuffix, b(b"abc"), b(b"abcd"))),
        b"abc"
    );
    assert_eq!(
        bytes(goi2(
            StdId::BytesRemoveSuffix,
            b(b"ab\xff\x00"),
            b(b"\xff\x00")
        )),
        b"ab"
    );
    // strip_prefix / strip_suffix: Some(phần còn lại) / None; rỗng ⇒ Some(data).
    bang(
        goi2(StdId::BytesStripPrefix, b(b"abc"), b(b"ab")),
        Value::opt(Some(b(b"c"))),
    );
    bang(
        goi2(StdId::BytesStripPrefix, b(b"abc"), b(b"x")),
        Value::opt(None),
    );
    bang(
        goi2(StdId::BytesStripPrefix, b(b"abc"), b(b"abcd")),
        Value::opt(None),
    );
    bang(
        goi2(StdId::BytesStripPrefix, b(b"abc"), b(b"")),
        Value::opt(Some(b(b"abc"))),
    );
    bang(
        goi2(StdId::BytesStripPrefix, b(b""), b(b"")),
        Value::opt(Some(b(b""))),
    );
    bang(
        goi2(StdId::BytesStripSuffix, b(b"abc"), b(b"bc")),
        Value::opt(Some(b(b"a"))),
    );
    bang(
        goi2(StdId::BytesStripSuffix, b(b"abc"), b(b"x")),
        Value::opt(None),
    );
    bang(
        goi2(StdId::BytesStripSuffix, b(b"abc"), b(b"")),
        Value::opt(Some(b(b"abc"))),
    );
    bang(
        goi2(StdId::BytesStripSuffix, b(b"\x00\xff"), b(b"\xff")),
        Value::opt(Some(b(b"\x00"))),
    );
}
