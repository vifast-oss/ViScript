// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn st1559_chunks_windows() {
    let b = |xs: &[u8]| Value::Bytes(xs.to_vec());
    let hex_list = |v: Value| match v {
        Value::List(xs) => xs
            .iter()
            .map(|x| match x {
                Value::Bytes(bs) => super::super::super::crypto::hex_lower(bs),
                other => panic!("cần bytes, được {other:?}"),
            })
            .collect::<Vec<_>>(),
        other => panic!("cần list, được {other:?}"),
    };
    let run = |id: StdId, d: &[u8], n: i64| goi(id, &[b(d), Value::Int(n)], Span::new(0, 0));
    let chunks = |d: &[u8], n: i64| match run(StdId::BytesChunks, d, n) {
        Ok(v) => hex_list(v),
        Err(e) => panic!("chunks {d:?} {n}: {e:?}"),
    };
    let wins = |d: &[u8], n: i64| match run(StdId::BytesWindows, d, n) {
        Ok(v) => hex_list(v),
        Err(e) => panic!("windows {d:?} {n}: {e:?}"),
    };
    // chunks: rỗng ⇒ []; size=1; size=len; size>len; chia dư/không dư; nhị phân.
    assert_eq!(chunks(b"", 1), Vec::<String>::new());
    assert_eq!(
        chunks(b"abcdef", 1),
        vec!["61", "62", "63", "64", "65", "66"]
    );
    assert_eq!(chunks(b"abcdef", 2), vec!["6162", "6364", "6566"]);
    assert_eq!(chunks(b"abcde", 2), vec!["6162", "6364", "65"]);
    assert_eq!(chunks(b"abcde", 3), vec!["616263", "6465"]);
    assert_eq!(chunks(b"abc", 3), vec!["616263"]);
    assert_eq!(chunks(b"abc", 10), vec!["616263"]);
    assert_eq!(chunks(b"abc", i64::MAX), vec!["616263"]);
    assert_eq!(
        chunks(&[0x00, 0xff, 0x80, 0x7f, 0x00], 2),
        vec!["00ff", "807f", "00"]
    );
    // windows: size > len ⇒ []; size=len; size=1; trượt chồng nhau trái→phải; nhị phân.
    assert_eq!(wins(b"", 1), Vec::<String>::new());
    assert_eq!(wins(b"abc", 4), Vec::<String>::new());
    assert_eq!(wins(b"abc", 3), vec!["616263"]);
    assert_eq!(wins(b"abc", 1), vec!["61", "62", "63"]);
    assert_eq!(wins(b"abcde", 3), vec!["616263", "626364", "636465"]);
    assert_eq!(wins(b"abcd", 2), vec!["6162", "6263", "6364"]);
    assert_eq!(wins(b"ab", i64::MAX), Vec::<String>::new());
    assert_eq!(
        wins(&[0x00, 0xff, 0x80, 0x7f], 2),
        vec!["00ff", "ff80", "807f"]
    );
    // size <= 0 ⇒ trap VS0501 nêu tên hàm (không kênh Err).
    for id in [StdId::BytesChunks, StdId::BytesWindows] {
        let name = id.as_str();
        for n in [0, -1, i64::MIN] {
            let msg = match run(id, b"abc", n) {
                Err(e) => format!("{e:?}"),
                Ok(v) => panic!("phải trap: {}", v.show()),
            };
            assert!(msg.contains(name), "{name}: {msg}");
            assert!(msg.contains("kích thước phải > 0"), "{msg}");
        }
    }
    // Vượt MAX_LIST_ELEMS ⇒ trap tài nguyên trước khi cấp phát danh sách.
    let big = vec![0u8; MAX_LIST_ELEMS + 2];
    for id in [StdId::BytesChunks, StdId::BytesWindows] {
        let msg = match run(id, &big, 1) {
            Err(e) => format!("{e:?}"),
            Ok(v) => panic!("phải trap: {}", v.show()),
        };
        assert!(msg.contains(id.as_str()), "{msg}");
        assert!(msg.contains("quá lớn"), "{msg}");
    }
}
