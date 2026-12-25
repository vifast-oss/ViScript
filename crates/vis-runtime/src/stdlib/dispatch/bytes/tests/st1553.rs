// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn st1553_is_empty_repeat_reverse() {
    let goi = super::super::goi;
    let span = Span::new(0, 0);
    let b = |xs: &[u8]| Value::Bytes(xs.to_vec());
    let ok = |id: StdId, args: &[Value]| goi(id, args, span).expect("không được trap");
    // is_empty
    assert!(matches!(
        ok(StdId::BytesIsEmpty, &[b(b"")]),
        Value::Bool(true)
    ));
    assert!(matches!(
        ok(StdId::BytesIsEmpty, &[b(b"a")]),
        Value::Bool(false)
    ));
    // reverse
    assert_eq!(
        ok(StdId::BytesReverse, &[b(b"")]).show(),
        Value::Bytes(vec![]).show()
    );
    assert_eq!(
        ok(StdId::BytesReverse, &[b(b"abc")]).show(),
        Value::Bytes(b"cba".to_vec()).show()
    );
    let bin = vec![0u8, 128, 255, 1, 127];
    let rev = ok(StdId::BytesReverse, &[Value::Bytes(bin.clone())]);
    let mut want = bin.clone();
    want.reverse();
    assert_eq!(rev.show(), Value::Bytes(want.clone()).show());
    let back = ok(StdId::BytesReverse, &[rev]);
    assert_eq!(back.show(), Value::Bytes(bin).show());
    // repeat thường + 0 + rỗng với n cực lớn (không treo/cấp phát)
    assert_eq!(
        ok(StdId::BytesRepeat, &[b(b"ab"), Value::Int(0)]).show(),
        Value::Bytes(vec![]).show()
    );
    assert_eq!(
        ok(StdId::BytesRepeat, &[b(b"ab"), Value::Int(3)]).show(),
        Value::Bytes(b"ababab".to_vec()).show()
    );
    assert_eq!(
        ok(StdId::BytesRepeat, &[b(b""), Value::Int(i64::MAX)]).show(),
        Value::Bytes(vec![]).show()
    );
    // n âm ⇒ Err; vượt MAX_BYTES (10^7) ⇒ Err (không cấp phát)
    assert!(goi(StdId::BytesRepeat, &[b(b"ab"), Value::Int(-1)], span).is_err());
    assert!(goi(StdId::BytesRepeat, &[b(b"ab"), Value::Int(5_000_001)], span).is_err());
    match ok(StdId::BytesRepeat, &[b(b"ab"), Value::Int(5_000_000)]) {
        Value::Bytes(v) => assert_eq!(v.len(), 10_000_000),
        other => panic!("cần bytes, được {other:?}"),
    }
}
