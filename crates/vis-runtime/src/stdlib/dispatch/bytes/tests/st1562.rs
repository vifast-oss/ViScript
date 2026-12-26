// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn st1562_chunks_exact_rchunks() {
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
    let ce = |d: &[u8], n: i64| match run(StdId::BytesChunksExact, d, n) {
        Ok(v) => hex_list(v),
        Err(e) => panic!("chunks_exact {d:?} {n}: {e:?}"),
    };
    let rc = |d: &[u8], n: i64| match run(StdId::BytesRchunks, d, n) {
        Ok(v) => hex_list(v),
        Err(e) => panic!("rchunks {d:?} {n}: {e:?}"),
    };
    // chunks_exact: rỗng ⇒ []; size > len ⇒ []; bỏ dư cuối; đúng size; nhị phân.
    assert_eq!(ce(b"", 1), Vec::<String>::new());
    assert_eq!(ce(b"abc", 5), Vec::<String>::new());
    assert_eq!(ce(b"abc", i64::MAX), Vec::<String>::new());
    assert_eq!(ce(b"abcdef", 2), vec!["6162", "6364", "6566"]);
    assert_eq!(ce(b"abcde", 2), vec!["6162", "6364"]);
    assert_eq!(ce(b"abcd", 2), vec!["6162", "6364"]);
    assert_eq!(ce(b"abcde", 3), vec!["616263"]);
    assert_eq!(ce(b"abc", 3), vec!["616263"]);
    assert_eq!(ce(b"abc", 1), vec!["61", "62", "63"]);
    assert_eq!(ce(&[0x00, 0xff, 0x80, 0x7f, 0x00], 2), vec!["00ff", "807f"]);
    // rchunks: rỗng ⇒ []; size >= len ⇒ [data]; chia phải→trái; khối đầu ngắn hơn; nhị phân.
    assert_eq!(rc(b"", 1), Vec::<String>::new());
    assert_eq!(rc(b"abc", 3), vec!["616263"]);
    assert_eq!(rc(b"abc", 5), vec!["616263"]);
    assert_eq!(rc(b"abc", i64::MAX), vec!["616263"]);
    assert_eq!(rc(b"abcde", 2), vec!["6465", "6263", "61"]);
    assert_eq!(rc(b"abcd", 2), vec!["6364", "6162"]);
    assert_eq!(rc(b"abcde", 3), vec!["636465", "6162"]);
    assert_eq!(rc(b"abc", 1), vec!["63", "62", "61"]);
    assert_eq!(
        rc(&[0x00, 0xff, 0x80, 0x7f, 0x00], 2),
        vec!["7f00", "ff80", "00"]
    );
    // size <= 0 ⇒ trap VS0501 nêu tên hàm.
    for id in [StdId::BytesChunksExact, StdId::BytesRchunks] {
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
    for id in [StdId::BytesChunksExact, StdId::BytesRchunks] {
        let msg = match run(id, &big, 1) {
            Err(e) => format!("{e:?}"),
            Ok(v) => panic!("phải trap: {}", v.show()),
        };
        assert!(msg.contains(id.as_str()), "{msg}");
        assert!(msg.contains("quá lớn"), "{msg}");
    }
}
