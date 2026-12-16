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

/// **ST-935 (F8)** — trần đầu ra của các hàm regex tích luỹ kết quả: sàn tuyệt đối
/// 16 MiB và trần tương đối 8× đầu vào cho đầu vào lớn (saturating chống tràn).
use vis_core::limits::REGEX_OUTPUT_FLOOR_BYTES as TRAN_REGEX_CUOI;

fn tran_regex(input_len: usize) -> usize {
    TRAN_REGEX_CUOI.max(input_len.saturating_mul(8))
}

fn loi_tran(name: &str, tran: usize) -> Value {
    Value::err(Value::ban_ghi_error(
        format!("`{name}`: đầu ra vượt trần {tran} byte"),
        None,
    ))
}

/// **ST-935 (F8)** — giải một tham chiếu nhóm `$ref`/`${ref}` đúng luật
/// `regex-lite::interpolate`: trả `(giá trị, số byte đã tiêu thụ từ `$`)`.
fn parse_cap_ref(rest: &str, caps: &regex_lite::Captures<'_>) -> Option<(String, usize)> {
    let bytes = rest.as_bytes();
    if bytes.len() <= 1 || bytes[0] != b'$' {
        return None;
    }
    let lay = |cap: &str| -> String {
        match cap.parse::<usize>() {
            Ok(n) => caps
                .get(n)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default(),
            Err(_) => caps
                .name(cap)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default(),
        }
    };
    if bytes[1] == b'{' {
        let mut i = 2;
        while i < bytes.len() && bytes[i] != b'}' {
            i += 1;
        }
        if i >= bytes.len() {
            return None;
        }
        return Some((lay(&rest[2..i]), i + 1));
    }
    let mut cap_end = 1;
    while bytes
        .get(cap_end)
        .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
    {
        cap_end += 1;
    }
    if cap_end == 1 {
        return None;
    }
    Some((lay(&rest[1..cap_end]), cap_end))
}

/// **ST-935 (F8)** — nối một mảnh vào `out` theo lát ≤8 KiB cắt tại mốc ký tự,
/// dừng ngay khi vượt `tran`.
fn noi_co_tran(out: &mut String, piece: &str, tran: usize) -> bool {
    let mut rest = piece;
    while !rest.is_empty() {
        let mut cut = 8192.min(rest.len());
        while cut > 0 && !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        if out.len().saturating_add(cut) > tran {
            return false;
        }
        out.push_str(&rest[..cut]);
        rest = &rest[cut..];
    }
    true
}

/// **ST-935 (F8)** — mở rộng `rep` cho một khớp vào `out`, kiểm trần theo từng mảnh
/// (không dùng `Captures::expand` nguyên khối vì một lần mở rộng có thể tự phình).
fn mo_rong_co_tran(
    caps: &regex_lite::Captures<'_>,
    rep: &str,
    out: &mut String,
    tran: usize,
) -> bool {
    let mut rest = rep;
    loop {
        let Some(i) = rest.find('$') else {
            return noi_co_tran(out, rest, tran);
        };
        if !noi_co_tran(out, &rest[..i], tran) {
            return false;
        }
        rest = &rest[i..];
        if rest.as_bytes().get(1) == Some(&b'$') {
            if !noi_co_tran(out, "$", tran) {
                return false;
            }
            rest = &rest[2..];
            continue;
        }
        match parse_cap_ref(rest, caps) {
            Some((val, consumed)) => {
                if !noi_co_tran(out, &val, tran) {
                    return false;
                }
                rest = &rest[consumed..];
            }
            None => {
                if !noi_co_tran(out, "$", tran) {
                    return false;
                }
                rest = &rest[1..];
            }
        }
    }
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
                StdId::RegexFindAll => {
                    let tran = tran_regex(s.len());
                    let mut tong = 0usize;
                    let mut out = Vec::new();
                    for m in re.find_iter(s) {
                        tong = tong.saturating_add(m.as_str().len() + 32);
                        if tong > tran {
                            return Ok(loi_tran(name, tran));
                        }
                        out.push(Value::Str(m.as_str().to_string()));
                    }
                    Ok(Value::ok(Value::list(out)))
                }
                StdId::RegexSplit => {
                    let tran = tran_regex(s.len());
                    let mut tong = 0usize;
                    let mut out = Vec::new();
                    for p in re.split(s) {
                        tong = tong.saturating_add(p.len() + 32);
                        if tong > tran {
                            return Ok(loi_tran(name, tran));
                        }
                        out.push(Value::Str(p.to_string()));
                    }
                    Ok(Value::ok(Value::list(out)))
                }
                StdId::RegexCaptures => Ok(Value::ok(match re.captures(s) {
                    Some(c) => Value::list(nhom(&c)),
                    None => Value::list(Vec::new()),
                })),
                StdId::RegexCapturesAll => {
                    let tran = tran_regex(s.len());
                    let mut tong = 0usize;
                    let mut out = Vec::new();
                    for c in re.captures_iter(s) {
                        let ns = nhom(&c);
                        for v in &ns {
                            let them = match v {
                                Value::Enum(e) if e.variant == "Some" => match e.args.first() {
                                    Some(Value::Str(x)) => x.len() + 32,
                                    _ => 32,
                                },
                                _ => 32,
                            };
                            tong = tong.saturating_add(them);
                        }
                        if tong > tran {
                            return Ok(loi_tran(name, tran));
                        }
                        out.push(Value::list(ns));
                    }
                    Ok(Value::ok(Value::list(out)))
                }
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
            let tran = tran_regex(s.len());
            let out = if id == StdId::RegexReplaceFirst {
                match re.captures(s) {
                    None => s.to_string(),
                    Some(caps) => {
                        let m = caps.get(0).expect("nhóm 0 luôn có khi khớp");
                        let mut o = String::with_capacity(s.len());
                        o.push_str(&s[..m.start()]);
                        if !mo_rong_co_tran(&caps, rep, &mut o, tran) {
                            return Ok(loi_tran(name, tran));
                        }
                        let duoi = &s[m.end()..];
                        if o.len().saturating_add(duoi.len()) > tran {
                            return Ok(loi_tran(name, tran));
                        }
                        o.push_str(duoi);
                        o
                    }
                }
            } else {
                let mut o = String::new();
                let mut last = 0usize;
                for caps in re.captures_iter(s) {
                    let m = caps.get(0).expect("nhóm 0 luôn có khi khớp");
                    let giua = &s[last..m.start()];
                    if o.len().saturating_add(giua.len()) > tran {
                        return Ok(loi_tran(name, tran));
                    }
                    o.push_str(giua);
                    if !mo_rong_co_tran(&caps, rep, &mut o, tran) {
                        return Ok(loi_tran(name, tran));
                    }
                    last = m.end();
                }
                let duoi = &s[last..];
                if o.len().saturating_add(duoi.len()) > tran {
                    return Ok(loi_tran(name, tran));
                }
                o.push_str(duoi);
                o
            };
            Ok(Value::ok(Value::Str(out)))
        }
        // **ST-583/ST-1189 (VD-927 #5)**: `group(pat, s, idx)` — nhóm 0 = toàn khớp; không khớp/
        // nhóm vắng/quá biên ⇒ `Ok(None)`; mẫu hỏng hoặc `idx < 0` ⇒ `Err` dữ liệu (không trap).
        StdId::RegexGroup => {
            let pat = chuoi(name, &args[0], 0, span)?;
            let s = chuoi(name, &args[1], 1, span)?;
            let idx = so(name, &args[2], 2, span)?;
            if idx < 0 {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chỉ số nhóm phải ≥ 0, được {idx}"),
                    None,
                )));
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

    fn la_err_tran(v: &Value) -> bool {
        let Value::Enum(e) = v else {
            return false;
        };
        if e.variant != "Err" {
            return false;
        }
        let s = format!("{:?}", e.args);
        s.contains("vượt trần")
    }

    #[test]
    fn replace_khuech_dai_vuot_tran_bi_chan() {
        let v = goi1(
            StdId::RegexReplaceAll,
            &[
                Value::Str("(a)".into()),
                Value::Str("a".repeat(50_000)),
                Value::Str("$1".repeat(500)),
            ],
        );
        assert!(la_err_tran(&v), "replace_all phải Err vượt trần: {v:?}");
        let v = goi1(
            StdId::RegexReplaceFirst,
            &[
                Value::Str("(a+)".into()),
                Value::Str("a".repeat(20_000)),
                Value::Str("$1".repeat(2000)),
            ],
        );
        assert!(la_err_tran(&v), "replace_first phải Err vượt trần: {v:?}");
    }

    #[test]
    fn replace_giu_nguyen_ngu_mo_rong() {
        let ca = |pat: &str, s: &str, rep: &str| -> String {
            match ok(goi1(
                StdId::RegexReplaceAll,
                &[
                    Value::Str(pat.into()),
                    Value::Str(s.into()),
                    Value::Str(rep.into()),
                ],
            )) {
                Value::Str(x) => x,
                other => panic!("cần Str, được {other:?}"),
            }
        };
        assert_eq!(ca("(a)(b)", "ab", "$1-${2}-$$"), "a-b-$");
        assert_eq!(ca("(?<ten>a)", "a", "${ten}x"), "ax");
        assert_eq!(ca("(a)", "a", "[$2][$]"), "[][$]");
        assert_eq!(ca("(a)", "a", "$1abc"), "");
        assert_eq!(ca("(a)(b)", "ab", "$1_$2"), "b");
        assert_eq!(ca("(a)", "a", "x$"), "x$");
        assert_eq!(ca("(a)", "a", "${1"), "${1");
    }

    #[test]
    fn find_all_pattern_rong_nhieu_phan_tu_bi_chan() {
        let v = goi1(
            StdId::RegexFindAll,
            &[Value::Str(String::new()), Value::Str("a".repeat(2_000_000))],
        );
        assert!(la_err_tran(&v), "find_all phải Err vượt trần: {v:?}");
        let v = goi1(
            StdId::RegexSplit,
            &[Value::Str(String::new()), Value::Str("a".repeat(2_000_000))],
        );
        assert!(la_err_tran(&v), "split phải Err vượt trần: {v:?}");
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
