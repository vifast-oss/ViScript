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
        StdId::RegexIsMatch | StdId::RegexFind | StdId::RegexFindAll | StdId::RegexSplit => {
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
        _ => unreachable!("dispatch::regex::goi chỉ nhận StdId::Regex*"),
    }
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
        ] {
            let v = goi1(id, &args);
            assert!(
                matches!(&v, Value::Enum(e) if e.variant == "Err"),
                "{} phải trả Err",
                id.as_str()
            );
        }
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
