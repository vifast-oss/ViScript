// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 123 (VD-520)** — `std.csv`: RFC 4180 (dấu phẩy), quote kép, CRLF/LF.
//!
//! `csv.parse` trả `Err` dữ liệu khi quote không đóng/quote giữa field/ký tự sau quote
//! không hợp lệ; `csv.encode` quote field chứa `,`/`"`/CR/LF và nhân đôi `"`; dùng CRLF
//! giữa các hàng, **không** thêm CRLF cuối. BOM UTF-8 đầu vào được bỏ qua.

use super::super::*;

fn parse(s: &str) -> Result<Vec<Vec<String>>, String> {
    parse_with(s, ',')
}

fn parse_with(s: &str, delim: char) -> Result<Vec<Vec<String>>, String> {
    parse_with_gioi_han(s, delim, MAX_LIST_ELEMS)
}

fn parse_with_gioi_han(
    s: &str,
    delim: char,
    max_fields: usize,
) -> Result<Vec<Vec<String>>, String> {
    let s = s.strip_prefix('\u{feff}').unwrap_or(s);
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let cs: Vec<char> = s.chars().collect();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut i = 0;
    let mut ket_thuc_bang_newline = false;
    let mut co_du_lieu = false;
    let mut tong_truong = 0usize;
    while i < cs.len() {
        let c = cs[i];
        if in_quotes {
            match c {
                '"' => {
                    if cs.get(i + 1) == Some(&'"') {
                        field.push('"');
                        i += 2;
                    } else {
                        in_quotes = false;
                        i += 1;
                        if let Some(&n) = cs.get(i) {
                            if n != delim && n != '\r' && n != '\n' {
                                return Err(format!(
                                    "sau dấu đóng quote phải là `,`/xuống dòng, gặp `{n}`"
                                ));
                            }
                        }
                    }
                }
                _ => {
                    field.push(c);
                    i += 1;
                }
            }
            ket_thuc_bang_newline = false;
            continue;
        }
        match c {
            '"' => {
                if !field.is_empty() {
                    return Err("quote xuất hiện giữa field không được quote".to_string());
                }
                in_quotes = true;
                co_du_lieu = true;
                i += 1;
            }
            c if c == delim => {
                tong_truong += 1;
                if tong_truong > max_fields {
                    return Err(format!("vượt trần {max_fields} trường"));
                }
                row.push(std::mem::take(&mut field));
                co_du_lieu = true;
                i += 1;
                ket_thuc_bang_newline = false;
            }
            '\r' | '\n' => {
                if c == '\r' && cs.get(i + 1) == Some(&'\n') {
                    i += 2;
                } else {
                    i += 1;
                }
                tong_truong += 1;
                if tong_truong > max_fields {
                    return Err(format!("vượt trần {max_fields} trường"));
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                co_du_lieu = false;
                ket_thuc_bang_newline = true;
            }
            _ => {
                field.push(c);
                co_du_lieu = true;
                i += 1;
                ket_thuc_bang_newline = false;
            }
        }
    }
    if in_quotes {
        return Err("quote chưa được đóng".to_string());
    }
    if co_du_lieu || !ket_thuc_bang_newline {
        tong_truong += 1;
        if tong_truong > max_fields {
            return Err(format!("vượt trần {max_fields} trường"));
        }
        row.push(field);
        if !row.is_empty() || !rows.is_empty() {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// **ST-954** — ghi thẳng một trường vào buffer, giữ điều kiện cần quote và escaping cũ.
fn quote_into(f: &str, delim: char, out: &mut String) {
    if f.contains([delim, '"', '\r', '\n']) {
        out.push('"');
        for ch in f.chars() {
            if ch == '"' {
                out.push_str("\"\"");
            } else {
                out.push(ch);
            }
        }
        out.push('"');
    } else {
        out.push_str(f);
    }
}

fn encode(rows: &[Vec<String>]) -> String {
    encode_with(rows, ',')
}

fn encode_with(rows: &[Vec<String>], delim: char) -> String {
    let mut total = 0usize;
    for r in rows {
        for f in r {
            total = total.saturating_add(f.len() + 2);
        }
        total = total.saturating_add(r.len() + 1);
    }
    let mut out = String::with_capacity(total);
    for (ri, r) in rows.iter().enumerate() {
        if ri > 0 {
            out.push_str("\r\n");
        }
        for (fi, f) in r.iter().enumerate() {
            if fi > 0 {
                out.push(delim);
            }
            quote_into(f, delim, &mut out);
        }
    }
    out
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::CsvParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            match parse(s) {
                Ok(rows) => Ok(Value::ok(Value::list(
                    rows.into_iter()
                        .map(|r| Value::list(r.into_iter().map(Value::Str).collect::<Vec<_>>()))
                        .collect::<Vec<_>>(),
                ))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        StdId::CsvEncode => {
            let out = hang(name, &args[0], span)?;
            Ok(Value::Str(encode(&out)))
        }
        StdId::CsvParseWith => {
            let s = chuoi(name, &args[0], 0, span)?;
            let delim = match ky_tu(name, &args[1], 1, span) {
                Ok(c) => c,
                Err(e) => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: {e}"),
                        None,
                    )))
                }
            };
            match parse_with(s, delim) {
                Ok(rows) => Ok(Value::ok(Value::list(
                    rows.into_iter()
                        .map(|r| Value::list(r.into_iter().map(Value::Str).collect::<Vec<_>>()))
                        .collect::<Vec<_>>(),
                ))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        StdId::CsvEncodeWith => {
            let out = match hang_kq(name, &args[0], span)? {
                Ok(o) => o,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let delim = match ky_tu(name, &args[1], 1, span) {
                Ok(c) => c,
                Err(e) => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: {e}"),
                        None,
                    )))
                }
            };
            Ok(Value::ok(Value::Str(encode_with(&out, delim))))
        }
        // **ST-583 (VD-654)**: tìm chỉ số cột theo tên (trim + lower hai phía), trùng ⇒ đầu tiên.
        StdId::CsvColumnIndex => {
            let header = danh_sach(name, &args[0], 0, span)?;
            let ten = chuoi(name, &args[1], 1, span)?;
            let ten = ten.trim().to_lowercase();
            for (i, c) in header.iter().enumerate() {
                let Value::Str(c) = c else {
                    return Err(loi(
                        format!("`{name}`: phần tử {i} cần `str`, được `{}`", c.show()),
                        span,
                    ));
                };
                if c.trim().to_lowercase() == ten {
                    return Ok(Value::opt(Some(Value::Int(i as i64))));
                }
            }
            Ok(Value::none())
        }
        // **ST-594 (VD-663) + ST-1202**: trích một cột; `idx < 0` ⇒ `Err` dữ liệu (không trap);
        // hàng ngắn ⇒ `""`; bảng rỗng ⇒ `Ok([])`.
        StdId::CsvColumn => {
            let rows = match hang_kq(name, &args[0], span)? {
                Ok(o) => o,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let idx = so(name, &args[1], 1, span)?;
            if idx < 0 {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chỉ số cột phải ≥ 0, được {idx}"),
                    None,
                )));
            }
            let idx = usize::try_from(idx).unwrap_or(usize::MAX);
            let out: Vec<Value> = rows
                .iter()
                .map(|r| Value::Str(r.get(idx).cloned().unwrap_or_default()))
                .collect();
            Ok(Value::ok(Value::list(out)))
        }
        // **ST-607 (VD-674)**: CSV có dòng tiêu đề → `list[map[str, str]]`. Khoá **nguyên văn**
        // (không trim/lowercase); header trùng ⇒ **last-wins tại vị trí đầu** (giống
        // `csv.DictReader`/`VisMap::insert`); hàng ngắn pad `""`, cột thừa bỏ; `[]`/chỉ-header ⇒ `[]`.
        StdId::CsvRecords => {
            let rows = hang(name, &args[0], span)?;
            let Some(header) = rows.first() else {
                return Ok(Value::list(Vec::new()));
            };
            let mut out = Vec::with_capacity(rows.len().saturating_sub(1));
            for row in rows.iter().skip(1) {
                let pairs: Vec<(Value, Value)> = header
                    .iter()
                    .enumerate()
                    .map(|(i, cot)| {
                        (
                            Value::Str(cot.clone()),
                            Value::Str(row.get(i).cloned().unwrap_or_default()),
                        )
                    })
                    .collect();
                out.push(Value::map(pairs));
            }
            Ok(Value::list(out))
        }
        // **ST-609 (VD-676)**: chiều ngược `csv.records` — `list[map[str, str]]` + `cols` schema
        // → CSV có header. `cols` rỗng ⇒ `Err`; thiếu khoá ⇒ `""`; thừa khoá bỏ; trùng cột ghi lặp;
        // `recs` rỗng ⇒ chỉ header. Dùng chung `encode` (CRLF giữa hàng, không CRLF cuối).
        StdId::CsvEncodeRecords => {
            let recs = danh_sach(name, &args[0], 0, span)?;
            let cot = danh_sach(name, &args[1], 1, span)?;
            let mut cols: Vec<String> = Vec::with_capacity(cot.len());
            for v in cot {
                match v {
                    Value::Str(s) => cols.push(s.clone()),
                    other => {
                        return Ok(Value::err(Value::ban_ghi_error(
                            format!("`{name}`: cols phải là `list[str]`, gặp `{}`", other.show()),
                            None,
                        )))
                    }
                }
            }
            if cols.is_empty() {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: cols rỗng"),
                    None,
                )));
            }
            let mut rows: Vec<Vec<String>> = Vec::with_capacity(recs.len() + 1);
            rows.push(cols.clone());
            for r in recs {
                let Value::Map(m) = r else {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!(
                            "`{name}`: mỗi bản ghi phải là `map[str, str]`, được `{}`",
                            r.show()
                        ),
                        None,
                    )));
                };
                let mut row = Vec::with_capacity(cols.len());
                for c in &cols {
                    match m.get_str(c) {
                        None => row.push(String::new()),
                        Some(Value::Str(s)) => row.push(s.clone()),
                        Some(other) => {
                            return Ok(Value::err(Value::ban_ghi_error(
                                format!(
                                    "`{name}`: giá trị cột `{c}` phải là `str`, gặp `{}`",
                                    other.show()
                                ),
                                None,
                            )));
                        }
                    }
                }
                rows.push(row);
            }
            Ok(Value::ok(Value::Str(encode(&rows))))
        }
        _ => unreachable!("dispatch::csv::goi chỉ nhận StdId::Csv*"),
    }
}

fn ky_tu(name: &str, v: &Value, _i: usize, _span: Span) -> Result<char, String> {
    let Value::Str(s) = v else {
        return Err(format!("`{name}`: delimiter phải là `str`"));
    };
    let mut it = s.chars();
    let c = it.next().ok_or_else(|| "delimiter rỗng".to_string())?;
    if it.next().is_some() {
        return Err("delimiter phải là đúng một ký tự".to_string());
    }
    if c == '"' || c == '\r' || c == '\n' || c == '\0' {
        return Err(format!("delimiter `{c}` không hợp lệ"));
    }
    Ok(c)
}

/// **ST-1245** — như [`hang`] nhưng dành cho hàm `Result`: sai kiểu **cả đối số** vẫn là
/// bất biến kiểu (`loi_dich` như cũ), còn hàng/field sai kiểu trả chuỗi để `csv.column`/
/// `csv.encode_with` phát `Err(Error)` dữ liệu thay vì trap `VS0501`.
fn hang_kq(name: &str, v: &Value, span: Span) -> Result<Result<Vec<Vec<String>>, String>, Abort> {
    let Value::List(rows) = v else {
        return Err(loi_dich(
            format!("`{name}`: đối số 1 cần `list[list[str]]`"),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                "1".to_string(),
                "list[list[str]]".to_string(),
                v.show(),
            ],
        ));
    };
    let mut out: Vec<Vec<String>> = Vec::with_capacity(rows.len());
    for r in rows.iter() {
        let Value::List(fs) = r else {
            return Ok(Err(format!("`{name}`: mỗi hàng phải là `list[str]`")));
        };
        let mut cap = Vec::with_capacity(fs.len());
        for f in fs.iter() {
            let Value::Str(s) = f else {
                return Ok(Err(format!("`{name}`: field phải là `str`")));
            };
            cap.push(s.clone());
        }
        out.push(cap);
    }
    Ok(Ok(out))
}

fn hang(name: &str, v: &Value, span: Span) -> Result<Vec<Vec<String>>, Abort> {
    let Value::List(rows) = v else {
        return Err(loi_dich(
            format!("`{name}`: đối số 1 cần `list[list[str]]`"),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                "1".to_string(),
                "list[list[str]]".to_string(),
                v.show(),
            ],
        ));
    };
    let mut out: Vec<Vec<String>> = Vec::with_capacity(rows.len());
    for r in rows.iter() {
        let Value::List(fs) = r else {
            return Err(loi_dich(
                format!("`{name}`: mỗi hàng phải là `list[str]`"),
                span,
                vis_diag::MsgId::ArgTypeMismatch,
                [
                    name.to_string(),
                    "1".to_string(),
                    "list[str]".to_string(),
                    r.show(),
                ],
            ));
        };
        let mut cap = Vec::with_capacity(fs.len());
        for f in fs.iter() {
            let Value::Str(s) = f else {
                return Err(loi_dich(
                    format!("`{name}`: field phải là `str`"),
                    span,
                    vis_diag::MsgId::ArgTypeMismatch,
                    [
                        name.to_string(),
                        "1".to_string(),
                        "str".to_string(),
                        f.show(),
                    ],
                ));
            };
            cap.push(s.clone());
        }
        out.push(cap);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bien_rfc4180() {
        assert_eq!(
            parse("a,b\r\nc,d\n").unwrap(),
            vec![vec!["a", "b"], vec!["c", "d"]]
        );
        assert_eq!(parse("").unwrap(), Vec::<Vec<String>>::new());
        assert_eq!(parse("a,").unwrap(), vec![vec!["a", ""]]);
        assert_eq!(
            parse("\"a,b\",\"x\"\"y\"\r\n\"dòng\nmới\",z").unwrap(),
            vec![
                vec!["a,b".to_string(), "x\"y".to_string()],
                vec!["dòng\nmới".to_string(), "z".to_string()]
            ]
        );
        assert!(parse("\"chưa đóng").is_err());
        assert!(parse("a\"b\"").is_err());
        assert!(parse("\"a\"b").is_err());
    }

    #[test]
    fn delimiter_tuy_chinh() {
        assert_eq!(
            parse_with("a\tb\r\n1\t2", '\t').unwrap(),
            vec![vec!["a", "b"], vec!["1", "2"]]
        );
        assert_eq!(
            parse_with("x;\"y;z\"\n", ';').unwrap(),
            vec![vec!["x", "y;z"]]
        );
        assert_eq!(
            encode_with(&[vec!["a".to_string(), "b\tc".to_string()]], '\t'),
            "a\t\"b\tc\""
        );
        assert!(parse_with("a\tb", '\t').is_ok());
        assert!(parse_with("a,b", ';').unwrap()[0].len() == 1);
    }

    #[test]
    fn st954_encode_bien_quote_cuoi_va_truong_rong() {
        assert_eq!(encode_with(&[vec!["a\"".to_string()]], ','), "\"a\"\"\"");
        assert_eq!(
            encode(&[vec!["a".to_string(), String::new(), "c".to_string()]]),
            "a,,c"
        );
        assert_eq!(encode(&[vec![]]), "");
        assert_eq!(encode(&[vec![], vec![]]), "\r\n");
    }

    #[test]
    fn st1091_tran_tong_truong_csv() {
        assert!(parse_with_gioi_han("a,b,c", ',', 3).is_ok());
        assert!(parse_with_gioi_han("a,b,c,d", ',', 3).is_err());
        assert!(parse_with_gioi_han("1;2;3\r\n4;5", ';', 5).is_ok());
        assert!(parse_with_gioi_han("1;2;3\r\n4;5;6", ';', 5).is_err());
    }

    #[test]
    fn encode_roundtrip() {
        let rows = vec![
            vec!["a".to_string(), "b,c".to_string()],
            vec!["x\"y".to_string(), "dòng\nmới".to_string()],
        ];
        let s = encode(&rows);
        assert_eq!(s, "a,\"b,c\"\r\n\"x\"\"y\",\"dòng\nmới\"");
        assert_eq!(parse(&s).unwrap(), rows);
        assert_eq!(encode(&[]), "");
    }
    #[test]
    fn st1189_encode_records_cols_va_ban_ghi_sai_kieu_la_err() {
        for (args, needle) in [
            (
                vec![
                    Value::list(vec![Value::map(vec![])]),
                    Value::list(vec![Value::Int(1)]),
                ],
                "cols phải là",
            ),
            (
                vec![
                    Value::list(vec![Value::Int(1)]),
                    Value::list(vec![Value::Str("a".into())]),
                ],
                "mỗi bản ghi phải là",
            ),
        ] {
            let v = goi(StdId::CsvEncodeRecords, &args, Span::default()).unwrap();
            match v {
                Value::Enum(e) if e.variant == "Err" => {
                    let msg = e.args[0].show();
                    assert!(msg.contains(needle), "{msg} không chứa {needle}");
                }
                other => panic!("cần Err, được {other:?}"),
            }
        }
    }
}

#[cfg(test)]
mod tests_st1245 {
    use super::*;

    #[test]
    fn st1245_encode_with_va_column_hang_hong_la_err() {
        let cases = [
            (
                StdId::CsvEncodeWith,
                vec![
                    Value::list(vec![Value::list(vec![Value::Int(1)])]),
                    Value::Str(",".into()),
                ],
                "field phải là `str`",
            ),
            (
                StdId::CsvColumn,
                vec![Value::list(vec![Value::Int(1)]), Value::Int(0)],
                "mỗi hàng phải là `list[str]`",
            ),
        ];
        for (id, args, needle) in cases {
            let v = goi(id, &args, Span::default()).unwrap();
            match v {
                Value::Enum(e) if e.variant == "Err" => {
                    let msg = e.args[0].show();
                    assert!(msg.contains(needle), "{msg} không chứa {needle}");
                }
                other => panic!("{id:?} phải trả Err dữ liệu, được {other:?}"),
            }
        }
    }
}
