// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

mod st1544;
mod st1547;
mod st1550;
mod st1553;
mod st1556;
mod st1559;
mod st1562;

fn bang(a: Value, b: Value) {
    assert!(a.eq_value(&b), "{} != {}", a.show(), b.show());
}

fn goi1(id: StdId, a: Value) -> Value {
    goi(id, &[a], Span::new(0, 0)).unwrap()
}

fn goi2(id: StdId, a: Value, b: Value) -> Value {
    goi(id, &[a, b], Span::new(0, 0)).unwrap()
}

#[test]
fn len_from_str_va_list() {
    bang(goi1(StdId::BytesLen, Value::Bytes(vec![])), Value::Int(0));
    bang(
        goi1(StdId::BytesFromStr, Value::Str("a😀".into())),
        Value::Bytes(vec![97, 240, 159, 152, 128]),
    );
    bang(
        goi1(StdId::BytesList, Value::Bytes(vec![0, 255])),
        Value::list(vec![Value::Int(0), Value::Int(255)]),
    );
}

#[test]
fn slice_bien_am_va_clamp() {
    let b = || Value::Bytes(vec![1, 2, 3, 4]);
    bang(
        goi(
            StdId::BytesSlice,
            &[b(), Value::Int(1), Value::Int(3)],
            Span::new(0, 0),
        )
        .unwrap(),
        Value::Bytes(vec![2, 3]),
    );
    bang(
        goi(
            StdId::BytesSlice,
            &[b(), Value::Int(-2), Value::Int(4)],
            Span::new(0, 0),
        )
        .unwrap(),
        Value::Bytes(vec![3, 4]),
    );
    bang(
        goi(
            StdId::BytesSlice,
            &[b(), Value::Int(2), Value::Int(1)],
            Span::new(0, 0),
        )
        .unwrap(),
        Value::Bytes(vec![]),
    );
    bang(
        goi(
            StdId::BytesSlice,
            &[b(), Value::Int(-10), Value::Int(99)],
            Span::new(0, 0),
        )
        .unwrap(),
        Value::Bytes(vec![1, 2, 3, 4]),
    );
}

#[test]
fn from_hex_va_vi_tri_loi() {
    // `bytes.from_hex` trả Result; so khớp cụ thể qua `eq_value`.
    bang(
        goi1(StdId::BytesFromHex, Value::Str("00ffAB".into())),
        Value::ok(Value::Bytes(vec![0x00, 0xff, 0xab])),
    );
    let err = goi1(StdId::BytesFromHex, Value::Str("0g".into()));
    let Value::Enum(e) = &err else {
        panic!("phải trả Result: {}", err.show());
    };
    assert_eq!(e.variant, "Err");
    assert!(
        e.args[0].show().contains("vị trí byte 1"),
        "{}",
        e.args[0].show()
    );
    // Parser dùng chung: độ dài lẻ, vị trí ký tự lạ, chuỗi rỗng.
    let parse = super::super::crypto::hex_parse;
    assert!(parse("0").is_err());
    assert_eq!(parse("0g").unwrap_err().0, 1);
    assert_eq!(parse("g0").unwrap_err().0, 0);
    assert!(parse("").unwrap().is_empty());
    assert_eq!(parse("00ffAB").unwrap(), vec![0x00, 0xff, 0xab]);
}

#[test]
fn concat_hex_to_str() {
    bang(
        goi2(
            StdId::BytesConcat,
            Value::Bytes(vec![1, 2]),
            Value::Bytes(vec![3]),
        ),
        Value::Bytes(vec![1, 2, 3]),
    );
    bang(
        goi1(StdId::BytesHex, Value::Bytes(vec![0, 15, 255])),
        Value::Str("000fff".into()),
    );
    bang(
        goi1(StdId::BytesToStr, Value::Bytes(vec![240, 159, 152, 128])),
        Value::ok(Value::Str("😀".into())),
    );
    assert!(matches!(
        goi1(StdId::BytesToStr, Value::Bytes(vec![255])),
        Value::Enum(_)
    ));
}

#[test]
fn st975_bytes_get_bien() {
    let b = || Value::Bytes(b"abc".to_vec());
    bang(
        goi2(StdId::BytesGet, b(), Value::Int(0)),
        Value::some(Value::Int(97)),
    );
    bang(
        goi2(StdId::BytesGet, b(), Value::Int(2)),
        Value::some(Value::Int(99)),
    );
    bang(goi2(StdId::BytesGet, b(), Value::Int(3)), Value::none());
    bang(goi2(StdId::BytesGet, b(), Value::Int(-1)), Value::none());
    bang(
        goi2(StdId::BytesGet, Value::Bytes(vec![]), Value::Int(0)),
        Value::none(),
    );
}

#[test]
fn st1137_write_u64_tu_choi_gia_tri_am() {
    let arg = |v: i64, id: StdId| {
        goi(
            id,
            &[Value::Bytes(vec![0; 8]), Value::Int(0), Value::Int(v)],
            Span::new(0, 0),
        )
        .unwrap()
    };
    for id in [StdId::BytesWriteU64Le, StdId::BytesWriteU64Be] {
        let Value::Enum(e) = arg(-1, id) else {
            panic!("âm phải trả Err");
        };
        assert_eq!(e.variant, "Err");
        let ok = arg(1, id);
        let Value::Enum(eo) = &ok else {
            panic!("dương phải trả Ok");
        };
        assert_eq!(eo.variant, "Ok");
    }
}

#[test]
fn starts_ends_index_of() {
    let a = || Value::Bytes(vec![1, 2, 1, 2]);
    bang(
        goi2(StdId::BytesStartsWith, a(), Value::Bytes(vec![1, 2])),
        Value::Bool(true),
    );
    bang(
        goi2(StdId::BytesEndsWith, a(), Value::Bytes(vec![1, 2])),
        Value::Bool(true),
    );
    bang(
        goi2(StdId::BytesIndexOf, a(), Value::Bytes(vec![1, 2])),
        Value::opt(Some(Value::Int(0))),
    );
    bang(
        goi2(StdId::BytesIndexOf, a(), Value::Bytes(vec![])),
        Value::opt(Some(Value::Int(0))),
    );
    bang(
        goi2(StdId::BytesIndexOf, a(), Value::Bytes(vec![9])),
        Value::none(),
    );
}
#[test]
fn st1189_from_list_phan_tu_khong_phai_int_la_err() {
    let v = goi1(
        StdId::BytesFromList,
        Value::list(vec![Value::Int(1), Value::Str("x".into())]),
    );
    match v {
        Value::Enum(e) if e.variant == "Err" => {
            let msg = e.args[0].show();
            assert!(msg.contains("phần tử chỉ số 1"), "{msg}");
        }
        other => panic!("cần Err, được {other:?}"),
    }
}
#[test]
fn st1502_split_replace_bytes() {
    let hex_list = |v: Value| match v {
        Value::List(xs) => xs
            .iter()
            .map(|x| match x {
                Value::Bytes(b) => super::super::crypto::hex_lower(b),
                other => panic!("cần bytes, được {other:?}"),
            })
            .collect::<Vec<_>>(),
        other => panic!("cần list, được {other:?}"),
    };
    let split = |data: &[u8], sep: &[u8]| {
        hex_list(goi2(
            StdId::BytesSplit,
            Value::Bytes(data.to_vec()),
            Value::Bytes(sep.to_vec()),
        ))
    };
    let replace = |data: &[u8], old: &[u8], new: &[u8]| match goi(
        StdId::BytesReplace,
        &[
            Value::Bytes(data.to_vec()),
            Value::Bytes(old.to_vec()),
            Value::Bytes(new.to_vec()),
        ],
        Span::new(0, 0),
    )
    .unwrap()
    {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    // Nhị phân có 0x00/0xFF, phần rỗng, dấu đầu/cuối, không khớp, sep rỗng.
    assert_eq!(
        split(&[0x61, 0x00, 0x2c, 0x2c, 0x62, 0xff, 0x2c, 0x61], b","),
        vec!["6100", "", "62ff", "61"]
    );
    assert_eq!(split(b"a,,b", b","), vec!["61", "", "62"]);
    assert_eq!(split(b"aa", b"a"), vec!["", "", ""]);
    assert_eq!(split(b"", b","), vec![""]);
    assert_eq!(split(b"abc", b"zz"), vec!["616263"]);
    assert_eq!(split(b"abc", b""), vec!["61", "62", "63"]);
    assert_eq!(split(b"", b""), Vec::<String>::new());
    assert_eq!(split(b"aaaa", b"aa"), vec!["", "", ""]);
    // Thay nhị phân, chồng lấn, không khớp, old rỗng (chèn tại mọi biên byte).
    assert_eq!(
        replace(
            &[0x61, 0x00, 0x2c, 0x2c, 0x62, 0xff, 0x2c, 0x61],
            b",,",
            b"XX"
        ),
        "6100585862ff2c61"
    );
    assert_eq!(replace(b"aaa", b"aa", b"b"), "6261");
    assert_eq!(replace(b"ab", b"z", b"Y"), "6162");
    assert_eq!(replace(b"ab", b"", b"-"), "2d612d622d");
    assert_eq!(replace(b"", b"", b"-"), "2d");
}
#[test]
fn st1505_join_split_once_rsplit_once() {
    let hex_list = |v: Value| match v {
        Value::List(xs) => xs
            .iter()
            .map(|x| match x {
                Value::Bytes(b) => super::super::crypto::hex_lower(b),
                other => panic!("cần bytes, được {other:?}"),
            })
            .collect::<Vec<_>>(),
        other => panic!("cần list, được {other:?}"),
    };
    let join = |parts: Vec<Vec<u8>>, sep: &[u8]| {
        let list = Value::list(parts.into_iter().map(Value::Bytes).collect());
        match goi2(StdId::BytesJoin, list, Value::Bytes(sep.to_vec())) {
            Value::Bytes(b) => super::super::crypto::hex_lower(&b),
            other => panic!("join phải trả bytes: {other:?}"),
        }
    };
    let opt_parts = |v: Value| match v {
        Value::Enum(e) if e.variant == "Some" => Some(hex_list(e.args[0].clone())),
        Value::Enum(e) if e.variant == "None" => None,
        other => panic!("cần Option: {other:?}"),
    };
    let split_once = |data: &[u8], sep: &[u8]| {
        opt_parts(goi2(
            StdId::BytesSplitOnce,
            Value::Bytes(data.to_vec()),
            Value::Bytes(sep.to_vec()),
        ))
    };
    let rsplit_once = |data: &[u8], sep: &[u8]| {
        opt_parts(goi2(
            StdId::BytesRsplitOnce,
            Value::Bytes(data.to_vec()),
            Value::Bytes(sep.to_vec()),
        ))
    };
    assert_eq!(join(vec![], b","), "");
    assert_eq!(join(vec![b"".to_vec()], b","), "");
    assert_eq!(join(vec![b"ab".to_vec()], b","), "6162");
    assert_eq!(
        join(
            vec![vec![0x00, 0xff], vec![], vec![0x2c, 0x2c]],
            b"\x00\xff"
        ),
        "00ff00ff00ff2c2c"
    );
    let bad = goi(
        StdId::BytesJoin,
        &[Value::list(vec![Value::Int(1)]), Value::Bytes(Vec::new())],
        Span::new(0, 0),
    );
    assert!(bad.is_err(), "phần tử không phải bytes phải trap");
    let big = vec![b'a'; 5_000_001];
    let over = goi(
        StdId::BytesJoin,
        &[
            Value::list(vec![Value::Bytes(big.clone()), Value::Bytes(big)]),
            Value::Bytes(vec![b',']),
        ],
        Span::new(0, 0),
    );
    assert!(over.is_err(), "vượt MAX_BYTES phải trap");
    assert_eq!(
        split_once(b"a,,b,,c", b",,"),
        Some(vec!["61".into(), "622c2c63".into()])
    );
    assert_eq!(
        split_once(b"abc", b"a"),
        Some(vec!["".into(), "6263".into()])
    );
    assert_eq!(
        split_once(b"abc", b"c"),
        Some(vec!["6162".into(), "".into()])
    );
    assert_eq!(split_once(b"abc", b"x"), None);
    assert_eq!(split_once(b"", b","), None);
    assert_eq!(
        split_once(b"abc", b""),
        Some(vec!["".into(), "616263".into()])
    );
    assert_eq!(split_once(b"", b""), Some(vec!["".into(), "".into()]));
    assert_eq!(
        split_once(b"aaa", b"aa"),
        Some(vec!["".into(), "61".into()])
    );
    assert_eq!(
        rsplit_once(b"a,,b,,c", b",,"),
        Some(vec!["612c2c62".into(), "63".into()])
    );
    assert_eq!(
        rsplit_once(b"abc", b""),
        Some(vec!["616263".into(), "".into()])
    );
    assert_eq!(rsplit_once(b"", b""), Some(vec!["".into(), "".into()]));
    assert_eq!(rsplit_once(b"", b","), None);
    assert_eq!(rsplit_once(b"abc", b"x"), None);
    assert_eq!(
        rsplit_once(b"a,b,c", b","),
        Some(vec!["612c62".into(), "63".into()])
    );
}
#[test]
fn st1508_rsplit_replace_first_last() {
    let hex_list = |v: Value| match v {
        Value::List(xs) => xs
            .iter()
            .map(|x| match x {
                Value::Bytes(b) => super::super::crypto::hex_lower(b),
                other => panic!("cần bytes, được {other:?}"),
            })
            .collect::<Vec<_>>(),
        other => panic!("cần list, được {other:?}"),
    };
    let rsplit = |data: &[u8], sep: &[u8]| {
        hex_list(goi2(
            StdId::BytesRsplit,
            Value::Bytes(data.to_vec()),
            Value::Bytes(sep.to_vec()),
        ))
    };
    let rep = |id: StdId, data: &[u8], old: &[u8], new: &[u8]| match goi(
        id,
        &[
            Value::Bytes(data.to_vec()),
            Value::Bytes(old.to_vec()),
            Value::Bytes(new.to_vec()),
        ],
        Span::new(0, 0),
    )
    .unwrap()
    {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    assert_eq!(rsplit(b"a,b,c", b","), vec!["63", "62", "61"]);
    assert_eq!(rsplit(b"a,b,", b","), vec!["", "62", "61"]);
    assert_eq!(rsplit(b",a", b","), vec!["61", ""]);
    assert_eq!(rsplit(b"a,,b", b","), vec!["62", "", "61"]);
    assert_eq!(rsplit(b"abc", b"x"), vec!["616263"]);
    assert_eq!(rsplit(b"abc", b"abcd"), vec!["616263"]);
    assert_eq!(rsplit(b"", b","), vec![""]);
    assert_eq!(rsplit(b"aaa", b"aa"), vec!["", "61"]);
    assert_eq!(rsplit(b"abab", b"aba"), vec!["62", ""]);
    assert_eq!(rsplit(b"abc", b""), vec!["", "63", "62", "61", ""]);
    assert_eq!(rsplit(b"", b""), vec!["", ""]);
    assert_eq!(rsplit(b"a", b""), vec!["", "61", ""]);
    assert_eq!(rsplit(&[0x00, 0xff, 0x00], &[0x00]), vec!["", "ff", ""]);
    // replace_first / replace_last.
    assert_eq!(
        rep(StdId::BytesReplaceFirst, b"banana", b"na", b"X"),
        "6261586e61"
    );
    assert_eq!(
        rep(StdId::BytesReplaceLast, b"banana", b"na", b"X"),
        "62616e6158"
    );
    assert_eq!(rep(StdId::BytesReplaceFirst, b"abc", b"z", b"X"), "616263");
    assert_eq!(rep(StdId::BytesReplaceLast, b"abc", b"z", b"X"), "616263");
    assert_eq!(rep(StdId::BytesReplaceFirst, b"abc", b"", b"-"), "2d616263");
    assert_eq!(rep(StdId::BytesReplaceFirst, b"", b"", b"-"), "2d");
    assert_eq!(rep(StdId::BytesReplaceLast, b"abc", b"", b"-"), "6162632d");
    assert_eq!(rep(StdId::BytesReplaceLast, b"", b"", b"-"), "2d");
    assert_eq!(rep(StdId::BytesReplaceFirst, b"aaa", b"aa", b"b"), "6261");
    assert_eq!(rep(StdId::BytesReplaceLast, b"aaa", b"aa", b"b"), "6162");
    // trần MAX_BYTES ⇒ trap.
    let big = vec![b'a'; 5_000_001];
    let over = |id: StdId| {
        goi(
            id,
            &[
                Value::Bytes(big.clone()),
                Value::Bytes(Vec::new()),
                Value::Bytes(big.clone()),
            ],
            Span::new(0, 0),
        )
        .is_err()
    };
    assert!(over(StdId::BytesReplaceFirst));
    assert!(over(StdId::BytesReplaceLast));
}

#[test]
fn st1511_trim_start_end() {
    let hex = |v: Value| match v {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let trim = |id: StdId, data: &[u8], cut: &[u8]| {
        hex(goi2(
            id,
            Value::Bytes(data.to_vec()),
            Value::Bytes(cut.to_vec()),
        ))
    };
    let cut = b" \t\r\n\x00";
    assert_eq!(trim(StdId::BytesTrim, b" \t\x00ab\r\n ", cut), "6162");
    assert_eq!(
        trim(StdId::BytesTrimStart, b" \t\x00ab\r\n ", cut),
        "61620d0a20"
    );
    assert_eq!(
        trim(StdId::BytesTrimEnd, b" \t\x00ab\r\n ", cut),
        "2009006162"
    );
    assert_eq!(trim(StdId::BytesTrim, b"   ", cut), "");
    assert_eq!(trim(StdId::BytesTrimStart, b"   ", cut), "");
    assert_eq!(trim(StdId::BytesTrimEnd, b"   ", cut), "");
    assert_eq!(trim(StdId::BytesTrim, b"abc", b""), "616263");
    assert_eq!(trim(StdId::BytesTrim, b"", cut), "");
    assert_eq!(
        trim(StdId::BytesTrim, b"\x00\xffab\xff\x00", b"\x00\xff"),
        "6162"
    );
    assert_eq!(
        trim(StdId::BytesTrimStart, b"\xffab\xff", b"\xfe\xff"),
        "6162ff"
    );
    assert_eq!(
        trim(StdId::BytesTrimEnd, b"\xffab\xff", b"\xfe\xff"),
        "ff6162"
    );
    assert_eq!(trim(StdId::BytesTrim, b"xyz", b"xyz"), "");
    assert_eq!(trim(StdId::BytesTrimStart, b"banana", b"ban"), "");
    assert_eq!(trim(StdId::BytesTrimStart, b"bananax", b"ban"), "78");
    assert_eq!(trim(StdId::BytesTrimEnd, b"xbanana", b"na"), "7862");
    assert_eq!(trim(StdId::BytesTrimEnd, b"banana", b"na"), "62");
}

#[test]
fn st1514_last_index_of_contains_count() {
    let pos = |data: &[u8], needle: &[u8]| match goi2(
        StdId::BytesLastIndexOf,
        Value::Bytes(data.to_vec()),
        Value::Bytes(needle.to_vec()),
    ) {
        Value::Enum(e) if e.variant == "Some" => match &e.args[0] {
            Value::Int(i) => Some(*i),
            other => panic!("cần int, được {other:?}"),
        },
        Value::Enum(e) if e.variant == "None" => None,
        other => panic!("cần Option, được {other:?}"),
    };
    let contains = |data: &[u8], needle: &[u8]| match goi2(
        StdId::BytesContains,
        Value::Bytes(data.to_vec()),
        Value::Bytes(needle.to_vec()),
    ) {
        Value::Bool(b) => b,
        other => panic!("cần bool, được {other:?}"),
    };
    let count = |data: &[u8], needle: &[u8]| match goi2(
        StdId::BytesCount,
        Value::Bytes(data.to_vec()),
        Value::Bytes(needle.to_vec()),
    ) {
        Value::Int(i) => i,
        other => panic!("cần int, được {other:?}"),
    };
    assert_eq!(pos(b"banana", b"na"), Some(4));
    assert_eq!(pos(b"aaaa", b"aa"), Some(2));
    assert_eq!(pos(b"aaa", b"aa"), Some(1));
    assert_eq!(pos(b"\x00\xffab\xff", b"\xff"), Some(4));
    assert_eq!(pos(b"abc", b""), Some(3));
    assert_eq!(pos(b"", b""), Some(0));
    assert_eq!(pos(b"abc", b"z"), None);
    assert_eq!(pos(b"abc", b"abcd"), None);
    assert_eq!(pos(b"", b"a"), None);
    assert!(contains(b"banana", b"nan"));
    assert!(contains(b"\xff\x00", b"\x00"));
    assert!(contains(b"", b""));
    assert!(contains(b"abc", b""));
    assert!(!contains(b"banana", b"xyz"));
    assert!(!contains(b"abc", b"abcd"));
    assert!(!contains(b"", b"a"));
    assert_eq!(count(b"aaaa", b"aa"), 2);
    assert_eq!(count(b"aaa", b"aa"), 1);
    assert_eq!(count(b"banana", b"na"), 2);
    assert_eq!(count(b"banana", b"x"), 0);
    assert_eq!(count(b"abc", b""), 4);
    assert_eq!(count(b"", b""), 1);
    assert_eq!(count(b"", b"a"), 0);
    assert_eq!(count(b"\x00\xff\x00\xff\x00", b"\x00\xff"), 2);
}

#[test]
fn st1517_trim_matches_start_end() {
    let hex = |v: Value| match v {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let go = |id: StdId, data: &[u8], pat: &[u8]| {
        hex(goi2(
            id,
            Value::Bytes(data.to_vec()),
            Value::Bytes(pat.to_vec()),
        ))
    };
    let both = |data: &[u8], pat: &[u8]| go(StdId::BytesTrimMatches, data, pat);
    let start = |data: &[u8], pat: &[u8]| go(StdId::BytesTrimStartMatches, data, pat);
    let end = |data: &[u8], pat: &[u8]| go(StdId::BytesTrimEndMatches, data, pat);
    assert_eq!(both(b"ababhelloabab", b"ab"), "68656c6c6f");
    assert_eq!(start(b"ababx", b"ab"), "78");
    assert_eq!(end(b"xabab", b"ab"), "78");
    assert_eq!(both(b"abab", b"ab"), "");
    assert_eq!(both(b"abc", b""), "616263");
    assert_eq!(start(b"abc", b"abcd"), "616263");
    assert_eq!(end(b"abc", b"abcd"), "616263");
    assert_eq!(both(b"aaa", b"aa"), "61");
    assert_eq!(start(b"aaa", b"aa"), "61");
    assert_eq!(end(b"aaa", b"aa"), "61");
    assert_eq!(both(b"ababa", b"aba"), "6261");
    assert_eq!(start(b"ababa", b"aba"), "6261");
    assert_eq!(end(b"ababa", b"aba"), "6162");
    assert_eq!(both(b"\x00\xff\x00\xffz\x00\xff", b"\x00\xff"), "7a");
    assert_eq!(start(b"\x00\xffz\x00\xff", b"\x00\xff"), "7a00ff");
    assert_eq!(end(b"\x00\xffz\x00\xff", b"\x00\xff"), "00ff7a");
    assert_eq!(both(b"", b"ab"), "");
}

#[test]
fn st1520_trim_ascii_start_end() {
    let hex = |v: Value| match v {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let go = |id: StdId, data: &[u8]| {
        hex(goi(id, &[Value::Bytes(data.to_vec())], Span::new(0, 0)).unwrap())
    };
    let both = |d: &[u8]| go(StdId::BytesTrimAscii, d);
    let start = |d: &[u8]| go(StdId::BytesTrimAsciiStart, d);
    let end = |d: &[u8]| go(StdId::BytesTrimAsciiEnd, d);
    let ws = b" \x09\x0a\x0c\x0d";
    let mut x = ws.to_vec();
    x.extend_from_slice(b"ab\xff");
    x.extend_from_slice(ws);
    assert_eq!(both(&x), "6162ff");
    assert_eq!(start(&x), "6162ff20090a0c0d");
    assert_eq!(end(&x), "20090a0c0d6162ff");
    assert_eq!(both(ws), "");
    assert_eq!(start(ws), "");
    assert_eq!(end(ws), "");
    assert_eq!(both(b""), "");
    assert_eq!(both(b" \x0bab\x00\x0b "), "0b6162000b");
    assert_eq!(both(b"\x00\xff"), "00ff");
    assert_eq!(both(b"\x85\xa0x\x85\xa0"), "85a07885a0");
    assert_eq!(both(b"\x0bx\x0b"), "0b780b");
}

#[test]
fn st1523_splitn_replace_n() {
    let hex_b = |v: Value| match v {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let splitn = |data: &[u8], sep: &[u8], n: i64| -> Vec<String> {
        match goi(
            StdId::BytesSplitn,
            &[
                Value::Bytes(data.to_vec()),
                Value::Bytes(sep.to_vec()),
                Value::Int(n),
            ],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::List(xs) => xs.iter().map(|x| hex_b(x.clone())).collect(),
            other => panic!("cần list, được {other:?}"),
        }
    };
    let rep = |data: &[u8], old: &[u8], new: &[u8], n: i64| -> String {
        hex_b(
            goi(
                StdId::BytesReplaceN,
                &[
                    Value::Bytes(data.to_vec()),
                    Value::Bytes(old.to_vec()),
                    Value::Bytes(new.to_vec()),
                    Value::Int(n),
                ],
                Span::new(0, 0),
            )
            .unwrap(),
        )
    };
    assert_eq!(splitn(b"a,b,c", b",", 2), vec!["61", "622c63"]);
    assert_eq!(splitn(b"a,b,c", b",", 1), vec!["612c622c63"]);
    assert_eq!(splitn(b"a,b,c", b",", 3), vec!["61", "62", "63"]);
    assert_eq!(splitn(b"a,b,c", b",", 0), Vec::<String>::new());
    assert_eq!(splitn(b"a,b,c", b",", 99), vec!["61", "62", "63"]);
    assert_eq!(splitn(b"a,b,c", b",", i64::MAX), vec!["61", "62", "63"]);
    assert_eq!(splitn(b"abc", b",", 2), vec!["616263"]);
    assert_eq!(splitn(b"", b",", 2), vec![""]);
    assert_eq!(splitn(b"a,b,", b",", 2), vec!["61", "622c"]);
    assert_eq!(splitn(b"a,b,", b",", 3), vec!["61", "62", ""]);
    assert_eq!(splitn(b",", b",", 2), vec!["", ""]);
    assert_eq!(splitn(b"a::b::c", b"::", 2), vec!["61", "623a3a63"]);
    assert_eq!(splitn(b"abc", b"", 2), vec!["", "616263"]);
    assert_eq!(splitn(b"abc", b"", 1), vec!["616263"]);
    assert_eq!(splitn(b"abc", b"", 3), vec!["", "61", "6263"]);
    assert_eq!(splitn(b"abc", b"", 9), vec!["", "61", "62", "63", ""]);
    assert_eq!(splitn(b"", b"", 2), vec!["", ""]);
    assert_eq!(splitn(b"", b"", 1), vec![""]);
    assert_eq!(splitn(b"a", b"", 3), vec!["", "61", ""]);
    assert_eq!(splitn(b"\x00\xff\x00", b"\x00", 2), vec!["", "ff00"]);
    assert_eq!(splitn(b"\x00\xff\x00", b"\x00", 3), vec!["", "ff", ""]);
    assert_eq!(rep(b"aaaa", b"a", b"b", 0), "61616161");
    assert_eq!(rep(b"aaaa", b"a", b"b", 1), "62616161");
    assert_eq!(rep(b"aaaa", b"a", b"b", 2), "62626161");
    assert_eq!(rep(b"aaaa", b"a", b"b", 4), "62626262");
    assert_eq!(rep(b"aaaa", b"a", b"b", 99), "62626262");
    assert_eq!(rep(b"aaaa", b"a", b"b", i64::MAX), "62626262");
    assert_eq!(rep(b"banana", b"na", b"X", 1), "6261586e61");
    assert_eq!(rep(b"banana", b"na", b"X", 2), "62615858");
    assert_eq!(rep(b"ababab", b"ab", b"X", 2), "58586162");
    assert_eq!(rep(b"aaaa", b"aa", b"b", 2), "6262");
    assert_eq!(rep(b"abc", b"z", b"X", 2), "616263");
    assert_eq!(rep(b"abc", b"abcd", b"X", 5), "616263");
    assert_eq!(rep(b"", b"a", b"b", 3), "");
    assert_eq!(rep(b"abc", b"", b"-", 0), "616263");
    assert_eq!(rep(b"abc", b"", b"-", 1), "2d616263");
    assert_eq!(rep(b"abc", b"", b"-", 2), "2d612d6263");
    assert_eq!(rep(b"abc", b"", b"-", 3), "2d612d622d63");
    assert_eq!(rep(b"abc", b"", b"-", 4), "2d612d622d632d");
    assert_eq!(rep(b"abc", b"", b"-", 9), "2d612d622d632d");
    assert_eq!(rep(b"", b"", b"-", 1), "2d");
    assert_eq!(rep(b"", b"", b"-", 9), "2d");
    assert_eq!(rep(b"banana", b"na", b"", 2), "6261");
    assert_eq!(rep(b"\x00\xff\x00\xff", b"\x00\xff", b"\xfe", 1), "fe00ff");
    assert_eq!(rep(b"\x00\xff\x00\xff", b"\x00\xff", b"\xfe", 2), "fefe");
    // n < 0 ⇒ trap VS0501 (Err) cho cả hai hàm.
    assert!(goi(
        StdId::BytesSplitn,
        &[
            Value::Bytes(b"a,b".to_vec()),
            Value::Bytes(b",".to_vec()),
            Value::Int(-1)
        ],
        Span::new(0, 0),
    )
    .is_err());
    assert!(goi(
        StdId::BytesReplaceN,
        &[
            Value::Bytes(b"a".to_vec()),
            Value::Bytes(b"a".to_vec()),
            Value::Bytes(b"b".to_vec()),
            Value::Int(-1)
        ],
        Span::new(0, 0),
    )
    .is_err());
    // Trần MAX_BYTES khi old rỗng: chèn 1 lần `new` 5.000.001 byte vào `data` 5.000.001 byte.
    let big = vec![b'a'; 5_000_001];
    assert!(goi(
        StdId::BytesReplaceN,
        &[
            Value::Bytes(big.clone()),
            Value::Bytes(Vec::new()),
            Value::Bytes(big),
            Value::Int(1)
        ],
        Span::new(0, 0),
    )
    .is_err());
}

#[test]
fn st1526_ascii_case() {
    let hex_b = |v: Value| match v {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let lower = |d: &[u8]| hex_b(goi1(StdId::BytesToAsciiLowercase, Value::Bytes(d.to_vec())));
    let upper = |d: &[u8]| hex_b(goi1(StdId::BytesToAsciiUppercase, Value::Bytes(d.to_vec())));
    let eq = |a: &[u8], b: &[u8]| match goi2(
        StdId::BytesEqIgnoreAsciiCase,
        Value::Bytes(a.to_vec()),
        Value::Bytes(b.to_vec()),
    ) {
        Value::Bool(x) => x,
        other => panic!("cần bool, được {other:?}"),
    };
    assert_eq!(lower(b"AbC\x00\x7f\x80\xffZz@["), "616263007f80ff7a7a405b");
    assert_eq!(upper(b"AbC\x00\x7f\x80\xffzZ`{"), "414243007f80ff5a5a607b");
    assert_eq!(lower(b""), "");
    assert_eq!(upper(b""), "");
    assert_eq!(lower(b"A@[`{\x7f"), "61405b607b7f");
    assert_eq!(upper(b"a@[`{\x7f"), "41405b607b7f");
    assert_eq!(lower(b"\xc0\xdb\xe0\xfb"), "c0dbe0fb");
    assert_eq!(upper(b"\xc0\xdb\xe0\xfb"), "c0dbe0fb");
    assert_eq!(lower(b"aZ"), "617a");
    assert_eq!(upper(b"aZ"), "415a");
    assert_eq!(lower(b"aZ\x80"), "617a80");
    assert_eq!(upper(b"aZ\x80"), "415a80");
    assert_eq!(lower(b"A[z\x7f"), "615b7a7f");
    assert_eq!(upper(b"A[z\x7f"), "415b5a7f");
    assert!(eq(b"AbC", b"aBc"));
    assert!(eq(b"ABC", b"abc"));
    assert!(eq(b"abc", b"abc"));
    assert!(!eq(b"AbC", b"ABd"));
    assert!(!eq(b"abc", b"abcd"));
    assert!(!eq(b"", b"a"));
    assert!(!eq(b"@", b"`"));
    assert!(!eq(b"[", b"{"));
    assert!(!eq(b"\x7f", b"\x7f\x00"));
    assert!(!eq(b"\x80", b"\xc0"));
    assert!(!eq(b"\x00\xff", b"\x00\xfe"));
    assert!(eq(b"\x00\xff", b"\x00\xff"));
    assert!(eq(b"", b""));
}

#[test]
fn st1529_starts_ends_ignore_case() {
    let go = |id: StdId, data: &[u8], pat: &[u8]| match goi2(
        id,
        Value::Bytes(data.to_vec()),
        Value::Bytes(pat.to_vec()),
    ) {
        Value::Bool(x) => x,
        other => panic!("cần bool, được {other:?}"),
    };
    let starts = |d: &[u8], p: &[u8]| go(StdId::BytesStartsWithIgnoreAsciiCase, d, p);
    let ends = |d: &[u8], p: &[u8]| go(StdId::BytesEndsWithIgnoreAsciiCase, d, p);
    assert!(starts(b"Content-Type", b"content-type"));
    assert!(starts(b"Content-Type", b"content"));
    assert!(starts(b"Content-Type", b"CONTENT"));
    assert!(!starts(b"Content-Type", b"contents"));
    assert!(starts(b"AbC", b"aBc"));
    assert!(!starts(b"abc", b"abd"));
    assert!(!starts(b"abc", b"abcd"));
    assert!(starts(b"abc", b""));
    assert!(starts(b"", b""));
    assert!(!starts(b"", b"a"));
    assert!(starts(b"@X", b"@x"));
    assert!(!starts(b"@x", b"`x"));
    assert!(starts(b"\x00\xffAb", b"\x00\xffaB"));
    assert!(!starts(b"\x80A", b"\xc0a"));
    assert!(ends(b"text/plain; charset=UTF-8", b"charset=utf-8"));
    assert!(ends(b"text/plain", b"plain"));
    assert!(ends(b"text/plain", b"PLAIN"));
    assert!(!ends(b"text/plain", b"plains"));
    assert!(!ends(b"abc", b"abcd"));
    assert!(ends(b"abc", b""));
    assert!(ends(b"", b""));
    assert!(!ends(b"", b"a"));
    assert!(ends(b"AbZ", b"aBz"));
    assert!(!ends(b"AbZ", b"abx"));
    assert!(ends(b"X@", b"x@"));
    assert!(ends(b"\x00\xffAb", b"\x00\xffaB"));
    assert!(ends(b"\x80A", b"\x80a"));
    assert!(!ends(b"\x80A", b"\xc0a"));
}

#[test]
fn st1532_find_contains_ignore_case() {
    let find = |data: &[u8], needle: &[u8]| match goi2(
        StdId::BytesFindIgnoreAsciiCase,
        Value::Bytes(data.to_vec()),
        Value::Bytes(needle.to_vec()),
    ) {
        Value::Enum(e) if e.variant == "Some" => match &e.args[0] {
            Value::Int(i) => Some(*i),
            other => panic!("cần int, được {other:?}"),
        },
        Value::Enum(e) if e.variant == "None" => None,
        other => panic!("cần Option, được {other:?}"),
    };
    let contains = |data: &[u8], needle: &[u8]| match goi2(
        StdId::BytesContainsIgnoreAsciiCase,
        Value::Bytes(data.to_vec()),
        Value::Bytes(needle.to_vec()),
    ) {
        Value::Bool(x) => x,
        other => panic!("cần bool, được {other:?}"),
    };
    assert_eq!(find(b"Content-Type: text/plain", b"content-type"), Some(0));
    assert_eq!(find(b"abcXYZdef", b"xyz"), Some(3));
    assert_eq!(find(b"banana", b"NA"), Some(2));
    assert_eq!(find(b"abc", b""), Some(0));
    assert_eq!(find(b"", b""), Some(0));
    assert_eq!(find(b"abc", b"abcd"), None);
    assert_eq!(find(b"abc", b"z"), None);
    assert_eq!(find(b"", b"a"), None);
    assert_eq!(find(b"\x00\xffAb", b"\x00\xffab"), Some(0));
    assert_eq!(find(b"\x80A\x7f", b"\x80a"), Some(0));
    assert_eq!(find(b"@A", b"`a"), None);
    assert!(contains(b"Hello World", b"WORLD"));
    assert!(!contains(b"Hello", b"xyz"));
    assert!(contains(b"abc", b""));
    assert!(contains(b"", b""));
    assert!(!contains(b"", b"a"));
    assert!(!contains(b"abc", b"abcd"));
    assert!(contains(b"\x00\xffab", b"\xffAB"));
    assert!(contains(b"\x80A", b"\x80a"));
    assert!(!contains(b"@A", b"`a"));
}

#[test]
fn st1535_count_ignore_case() {
    let count = |data: &[u8], needle: &[u8]| match goi2(
        StdId::BytesCountIgnoreAsciiCase,
        Value::Bytes(data.to_vec()),
        Value::Bytes(needle.to_vec()),
    ) {
        Value::Int(i) => i,
        other => panic!("cần int, được {other:?}"),
    };
    assert_eq!(count(b"Banana", b"an"), 2);
    assert_eq!(count(b"BANANA", b"an"), 2);
    assert_eq!(count(b"aaaa", b"AA"), 2);
    assert_eq!(count(b"aaa", b"aa"), 1);
    assert_eq!(count(b"abABab", b"ab"), 3);
    assert_eq!(count(b"abc", b""), 4);
    assert_eq!(count(b"", b""), 1);
    assert_eq!(count(b"abc", b"abcd"), 0);
    assert_eq!(count(b"abc", b"z"), 0);
    assert_eq!(count(b"", b"a"), 0);
    assert_eq!(count(b"\x00\xffAb\x00\xffaB", b"\xffAB"), 2);
    assert_eq!(count(b"\x80A\x80a", b"\x80a"), 2);
    assert_eq!(count(b"@A", b"`a"), 0);
    assert_eq!(count(b"A[", b"a{"), 0);
    assert_eq!(count(b"\x7fA", b"\x7fa"), 1);
}

#[test]
fn st1538_rsplitn() {
    let hex_b = |v: Value| match v {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let rsplitn = |data: &[u8], sep: &[u8], n: i64| -> Vec<String> {
        match goi(
            StdId::BytesRsplitn,
            &[
                Value::Bytes(data.to_vec()),
                Value::Bytes(sep.to_vec()),
                Value::Int(n),
            ],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::List(xs) => xs.iter().map(|x| hex_b(x.clone())).collect(),
            other => panic!("cần list, được {other:?}"),
        }
    };
    assert_eq!(rsplitn(b"a--b--", b"--", 1), vec!["612d2d622d2d"]);
    assert_eq!(rsplitn(b"a--b--", b"--", 2), vec!["", "612d2d62"]);
    assert_eq!(rsplitn(b"a--b--", b"--", 3), vec!["", "62", "61"]);
    assert_eq!(rsplitn(b"a--b--", b"--", 4), vec!["", "62", "61"]);
    assert_eq!(rsplitn(b"a--b--", b"--", 0), Vec::<String>::new());
    assert_eq!(rsplitn(b"a--b--", b"--", 99), vec!["", "62", "61"]);
    assert_eq!(rsplitn(b"a--b--", b"--", i64::MAX), vec!["", "62", "61"]);
    assert_eq!(rsplitn(b"a::b::c", b"::", 2), vec!["63", "613a3a62"]);
    assert_eq!(rsplitn(b"abc", b",", 2), vec!["616263"]);
    assert_eq!(rsplitn(b"", b",", 2), vec![""]);
    assert_eq!(rsplitn(b"abc", b"", 1), vec!["616263"]);
    assert_eq!(rsplitn(b"abc", b"", 2), vec!["", "616263"]);
    assert_eq!(rsplitn(b"abc", b"", 3), vec!["", "63", "6162"]);
    assert_eq!(rsplitn(b"abc", b"", 4), vec!["", "63", "62", "61"]);
    assert_eq!(rsplitn(b"abc", b"", 5), vec!["", "63", "62", "61", ""]);
    assert_eq!(rsplitn(b"abc", b"", 9), vec!["", "63", "62", "61", ""]);
    assert_eq!(rsplitn(b"", b"", 2), vec!["", ""]);
    assert_eq!(rsplitn(b"", b"", 1), vec![""]);
    assert_eq!(rsplitn(b"a", b"", 3), vec!["", "61", ""]);
    assert_eq!(rsplitn(b"\x00\xff\x00", b"\x00", 2), vec!["", "00ff"]);
    assert_eq!(rsplitn(b"\x00\xff\x00", b"\x00", 3), vec!["", "ff", ""]);
    assert_eq!(rsplitn(b"\x00\xff\x00", b"\x00", 4), vec!["", "ff", ""]);
    // n < 0 ⇒ trap VS0501 (Err) nêu tên hàm.
    assert!(goi(
        StdId::BytesRsplitn,
        &[
            Value::Bytes(b"a,b".to_vec()),
            Value::Bytes(b",".to_vec()),
            Value::Int(-1),
        ],
        Span::new(0, 0),
    )
    .is_err());
}

#[test]
fn st1541_split_inclusive() {
    let hex_b = |v: Value| match v {
        Value::Bytes(b) => super::super::crypto::hex_lower(&b),
        other => panic!("cần bytes, được {other:?}"),
    };
    let split = |data: &[u8], sep: &[u8]| -> Vec<String> {
        match goi2(
            StdId::BytesSplitInclusive,
            Value::Bytes(data.to_vec()),
            Value::Bytes(sep.to_vec()),
        ) {
            Value::List(xs) => xs.iter().map(|x| hex_b(x.clone())).collect(),
            other => panic!("cần list, được {other:?}"),
        }
    };
    assert_eq!(split(b"a,b,c", b","), vec!["612c", "622c", "63"]);
    assert_eq!(split(b"a,b,", b","), vec!["612c", "622c"]);
    assert_eq!(split(b",", b","), vec!["2c"]);
    assert_eq!(split(b"a--b--", b"--"), vec!["612d2d", "622d2d"]);
    assert_eq!(split(b"abc", b","), vec!["616263"]);
    assert_eq!(split(b"", b","), Vec::<String>::new());
    assert_eq!(split(b"abc", b""), vec!["", "61", "62", "63"]);
    assert_eq!(split(b"", b""), vec![""]);
    assert_eq!(split(b",", b""), vec!["", "2c"]);
    assert_eq!(split(b"abc", b"abcd"), vec!["616263"]);
    assert_eq!(split(b"aaaa", b"aa"), vec!["6161", "6161"]);
    assert_eq!(split(b"\x00\xff\x00", b"\x00"), vec!["00", "ff00"]);
    assert_eq!(split(b"\x00\xff\x00", b"\xff"), vec!["00ff", "00"]);
}
