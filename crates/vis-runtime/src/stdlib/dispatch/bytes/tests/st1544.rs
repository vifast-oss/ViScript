// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn st1544_split_terminator() {
    let hex_b = |v: Value| match v {
        Value::Bytes(b) => super::super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let split = |data: &[u8], sep: &[u8]| -> Vec<String> {
        match goi2(
            StdId::BytesSplitTerminator,
            Value::Bytes(data.to_vec()),
            Value::Bytes(sep.to_vec()),
        ) {
            Value::List(xs) => xs.iter().map(|x| hex_b(x.clone())).collect(),
            other => panic!("cần list, được {other:?}"),
        }
    };
    assert_eq!(split(b"a,b,c", b","), vec!["61", "62", "63"]);
    assert_eq!(split(b"a,b,", b","), vec!["61", "62"]);
    assert_eq!(split(b",", b","), vec![""]);
    assert_eq!(split(b",,", b","), vec!["", ""]);
    assert_eq!(split(b"a--b--", b"--"), vec!["61", "62"]);
    assert_eq!(split(b"abc", b","), vec!["616263"]);
    assert_eq!(split(b"", b","), Vec::<String>::new());
    assert_eq!(split(b"abc", b""), vec!["", "61", "62", "63"]);
    assert_eq!(split(b"", b""), vec![""]);
    assert_eq!(split(b",", b""), vec!["", "2c"]);
    assert_eq!(split(b"abc", b"abcd"), vec!["616263"]);
    assert_eq!(split(b"\x00\xff\x00", b"\x00"), vec!["", "ff"]);
    assert_eq!(split(b"\x00\xff\x00", b"\xff"), vec!["00", "00"]);
}
