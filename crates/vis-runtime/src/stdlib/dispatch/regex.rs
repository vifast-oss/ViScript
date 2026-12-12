// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 124 (VD-521)** — `std.regex` qua `regex-lite` (ngoại lệ dependency đã duyệt).
//!
//! Mẫu được biên dịch **mỗi lời gọi**; mẫu hỏng ⇒ `Err(Error)` dữ liệu (trừ `is_valid`
//! trả `false`). `find_all` lấy các khớp **không chồng**; `replace_*` dùng cú pháp thay thế
//! của `regex-lite` (`$1`/`${name}` mở rộng nhóm bắt); `split` giữ đoạn rỗng ở biên.

use regex_lite::Regex;

use super::super::*;

fn loi_mau(name: &str, e: regex_lite::Error) -> Value {
    Value::err(Value::ban_ghi_error(
        format!("`{name}`: mẫu regex không hợp lệ: {e}"),
        None,
    ))
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::RegexIsValid => {
            let pat = chuoi(name, &args[0], 0, span)?;
            Ok(Value::Bool(Regex::new(pat).is_ok()))
        }
        // **VD-612 (ST-519a)** — escape mọi meta của `regex-lite` để dùng literal.
        StdId::RegexEscape => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::Str(regex_lite::escape(s)))
        }
        StdId::RegexIsMatch
        | StdId::RegexFind
        | StdId::RegexFindAll
        | StdId::RegexSplit
        | StdId::RegexCaptures
        | StdId::RegexCapturesAll => {
            let pat = chuoi(name, &args[0], 0, span)?;
            let s = chuoi(name, &args[1], 1, span)?;
            let re = match Regex::new(pat) {
                Ok(re) => re,
                Err(e) => return Ok(loi_mau(name, e)),
            };
            match id {
                StdId::RegexIsMatch => Ok(Value::ok(Value::Bool(re.is_match(s)))),
                StdId::RegexFind => {
                    let opt = match re.find(s) {
                        Some(m) => Value::some(Value::Str(m.as_str().to_string())),
                        None => Value::none(),
                    };
                    Ok(Value::ok(opt))
                }
                StdId::RegexFindAll => Ok(Value::ok(Value::list(
                    re.find_iter(s)
                        .map(|m| Value::Str(m.as_str().to_string()))
                        .collect::<Vec<_>>(),
                ))),
                StdId::RegexSplit => Ok(Value::ok(Value::list(
                    re.split(s)
                        .map(|p| Value::Str(p.to_string()))
                        .collect::<Vec<_>>(),
                ))),
                StdId::RegexCaptures => Ok(Value::ok(match re.captures(s) {
                    Some(c) => Value::list(nhom(&c)),
                    None => Value::list(Vec::new()),
                })),
                StdId::RegexCapturesAll => Ok(Value::ok(Value::list(
                    re.captures_iter(s)
                        .map(|c| Value::list(nhom(&c)))
                        .collect::<Vec<_>>(),
                ))),
                _ => unreachable!(),
            }
        }
        StdId::RegexReplaceFirst | StdId::RegexReplaceAll => {
            let pat = chuoi(name, &args[0], 0, span)?;
            let s = chuoi(name, &args[1], 1, span)?;
            let rep = chuoi(name, &args[2], 2, span)?;
            let re = match Regex::new(pat) {
                Ok(re) => re,
                Err(e) => return Ok(loi_mau(name, e)),
            };
            let out = if id == StdId::RegexReplaceFirst {
                re.replace(s, rep).into_owned()
            } else {
                re.replace_all(s, rep).into_owned()
            };
            Ok(Value::ok(Value::Str(out)))
        }
        // **ST-583 (VD-654)**: `group(pat, s, idx)` — nhóm 0 = toàn khớp; không khớp/
        // nhóm vắng/quá biên ⇒ `Ok(None)`; mẫu hỏng ⇒ `Err`; `idx < 0` trap `VS0501`.
        StdId::RegexGroup => {
            let pat = chuoi(name, &args[0], 0, span)?;
            let s = chuoi(name, &args[1], 1, span)?;
            let idx = so(name, &args[2], 2, span)?;
            if idx < 0 {
                return Err(loi(
                    format!("`{name}`: chỉ số nhóm phải ≥ 0, được {idx}"),
                    span,
                ));
            }
            let re = match Regex::new(pat) {
                Ok(re) => re,
                Err(e) => return Ok(loi_mau(name, e)),
            };
            let Some(c) = re.captures(s) else {
                return Ok(Value::ok(Value::none()));
            };
            let Ok(idx) = usize::try_from(idx) else {
                return Ok(Value::ok(Value::none()));
            };
            match c.get(idx) {
                Some(m) => Ok(Value::ok(Value::some(Value::Str(m.as_str().to_string())))),
                None => Ok(Value::ok(Value::none())),
            }
        }
        _ => unreachable!("dispatch::regex::goi chỉ nhận StdId::Regex*"),
    }
}

/// Nhóm 0..n của một khớp: nhóm không tham gia ⇒ `None`; giữ cả nhóm 0 (toàn khớp).
fn nhom(c: &regex_lite::Captures<'_>) -> Vec<Value> {
    (0..c.len())
        .map(|i| match c.get(i) {
            Some(m) => Value::some(Value::Str(m.as_str().to_string())),
            None => Value::none(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goi1(id: StdId, args: &[Value]) -> Value {
        goi(id, args, Span::default()).unwrap()
    }

    fn ok(v: Value) -> Value {
        match v {
            Value::Enum(e) if e.variant == "Ok" => e.args[0].clone(),
            other => panic!("cần Ok, được {other:?}"),
        }
    }

    #[test]
    fn mau_hop_le_va_hong() {
        assert!(matches!(
            goi1(StdId::RegexIsValid, &[Value::Str(r"\d+".into())]),
            Value::Bool(true)
        ));
        assert!(matches!(
            goi1(StdId::RegexIsValid, &[Value::Str("(".into())]),
            Value::Bool(false)
        ));
        // Mẫu hỏng ở các hàm khác ⇒ Err dữ liệu (không trap).
        for (id, args) in [
            (
                StdId::RegexIsMatch,
                vec![Value::Str("(".into()), Value::Str("x".into())],
            ),
            (
                StdId::RegexFind,
                vec![Value::Str("(".into()), Value::Str("x".into())],
            ),
            (
                StdId::RegexFindAll,
                vec![Value::Str("(".into()), Value::Str("x".into())],
            ),
            (
                StdId::RegexSplit,
                vec![Value::Str("(".into()), Value::Str("x".into())],
            ),
            (
                StdId::RegexReplaceAll,
                vec![
                    Value::Str("(".into()),
                    Value::Str("x".into()),
                    Value::Str("-".into()),
                ],
            ),
            (
                StdId::RegexCaptures,
                vec![Value::Str("(".into()), Value::Str("x".into())],
            ),
            (
                StdId::RegexCapturesAll,
                vec![Value::Str("(".into()), Value::Str("x".into())],
            ),
        ] {
            let v = goi1(id, &args);
            assert!(
                matches!(&v, Value::Enum(e) if e.variant == "Err"),
                "{} phải trả Err",
                id.as_str()
            );
        }
    }

    fn nhom_str(v: &Value) -> Vec<String> {
        let Value::List(xs) = v else {
            panic!("cần list, được {v:?}");
        };
        xs.iter()
            .map(|x| match x {
                Value::Enum(e) if e.variant == "Some" => match &e.args[0] {
                    Value::Str(s) => s.clone(),
                    other => panic!("Some cần str, được {other:?}"),
                },
                Value::Enum(e) if e.variant == "None" => "<none>".to_string(),
                other => panic!("cần Some/None, được {other:?}"),
            })
            .collect()
    }

    #[test]
    fn captures_nhom_va_khong_khop() {
        let c = ok(goi1(
            StdId::RegexCaptures,
            &[
                Value::Str(r"(\w+)-(\d+)".into()),
                Value::Str("abc-12 xyz-34".into()),
            ],
        ));
        assert_eq!(nhom_str(&c), vec!["abc-12", "abc", "12"]);
        let opt = ok(goi1(
            StdId::RegexCaptures,
            &[Value::Str("(a)?b".into()), Value::Str("b".into())],
        ));
        assert_eq!(nhom_str(&opt), vec!["b", "<none>"]);
        let khong = ok(goi1(
            StdId::RegexCaptures,
            &[Value::Str("z+".into()), Value::Str("abc".into())],
        ));
        assert!(matches!(khong, Value::List(xs) if xs.is_empty()));
        let all = ok(goi1(
            StdId::RegexCapturesAll,
            &[
                Value::Str(r"(\w+)-(\d+)".into()),
                Value::Str("abc-12 xyz-34".into()),
            ],
        ));
        let Value::List(xs) = all else {
            panic!("cần list");
        };
        assert_eq!(xs.len(), 2);
        assert_eq!(nhom_str(&xs[1]), vec!["xyz-34", "xyz", "34"]);
    }

    #[test]
    fn find_find_all_thay_the_split() {
        let find = goi1(
            StdId::RegexFind,
            &[Value::Str(r"\d+".into()), Value::Str("a12b345".into())],
        );
        assert!(matches!(
            ok(find),
            Value::Enum(e) if e.variant == "Some" && matches!(&e.args[0], Value::Str(s) if s == "12")
        ));
        let none = goi1(
            StdId::RegexFind,
            &[Value::Str(r"\d+".into()), Value::Str("abc".into())],
        );
        assert!(matches!(
            ok(none),
            Value::Enum(e) if e.variant == "None"
        ));
        let all = goi1(
            StdId::RegexFindAll,
            &[Value::Str("[a-z]+".into()), Value::Str("ab 12 cd".into())],
        );
        assert!(matches!(
            ok(all),
            Value::List(xs) if xs.len() == 2
                && matches!(&xs[0], Value::Str(s) if s == "ab")
                && matches!(&xs[1], Value::Str(s) if s == "cd")
        ));
        let rep1 = goi1(
            StdId::RegexReplaceFirst,
            &[
                Value::Str(r"\s+".into()),
                Value::Str("a  b\tc".into()),
                Value::Str("-".into()),
            ],
        );
        assert!(matches!(ok(rep1), Value::Str(s) if s == "a-b\tc"));
        let rep_all = goi1(
            StdId::RegexReplaceAll,
            &[
                Value::Str(r"\s+".into()),
                Value::Str("a  b\tc".into()),
                Value::Str("-".into()),
            ],
        );
        assert!(matches!(ok(rep_all), Value::Str(s) if s == "a-b-c"));
        let split = goi1(
            StdId::RegexSplit,
            &[Value::Str("[,;]".into()), Value::Str("a,b;c".into())],
        );
        assert!(matches!(ok(split), Value::List(xs) if xs.len() == 3));
    }
}
