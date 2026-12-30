// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1706 (v0.91.0, VD-1207)** — `std/decimal`: số thập phân **chính xác** cho tiền tệ/kế toán.
//!
//! Giá trị là bản ghi dựng sẵn `Decimal { mantissa: int, scale: int }` biểu diễn
//! `mantissa / 10^scale` với `scale ∈ 0..=18` và bất biến **đã chuẩn hoá** (không có số 0 thừa
//! ở phần thập phân; `0` luôn là `mantissa = 0, scale = 0`). Mọi hàm đều nhận cả bản ghi do
//! người dùng dựng tay và chuẩn hoá lại; tràn `int`/quá 18 chữ số thập phân/chia 0 ⇒
//! `Err(Error)` dữ liệu, không trap/panic. Làm tròn **nửa ra xa 0** (half-away-from-zero).
//!
//! Giới hạn trung thực: không phải số thập phân tuỳ ý vô hạn — mantissa là `int` 64-bit nên
//! tối đa ~19 chữ số có nghĩa và scale `0..=18`; không hỗ trợ `NaN`/`Infinity`, không tự động
//! băm/chuyển JSON (`Decimal` là bản ghi thường, `json.encode` sẽ báo lỗi kiểu bản ghi).

use super::super::*;

const MAX_SCALE: i32 = 18;

fn pow10_i128(n: u32) -> Option<i128> {
    if n > 38 {
        return None;
    }
    let mut x = 1i128;
    for _ in 0..n {
        x = x.checked_mul(10)?;
    }
    Some(x)
}

/// Chuẩn hoá `(mantissa, scale)`; scale phải trong `0..=18`, bỏ số 0 thừa bên phải.
fn chuan_hoa(mut m: i64, mut s: i32) -> Result<(i64, i32), String> {
    if !(0..=MAX_SCALE).contains(&s) {
        return Err(format!("scale phải trong 0..={MAX_SCALE}, được {s}"));
    }
    while s > 0 && m % 10 == 0 {
        m /= 10;
        s -= 1;
    }
    Ok((m, s))
}

fn tu_i128(mut m: i128, mut s: i32) -> Result<(i64, i32), String> {
    if !(0..=MAX_SCALE).contains(&s) && m != 0 {
        return Err(format!(
            "kết quả cần scale {s} ngoài 0..={MAX_SCALE} chữ số thập phân"
        ));
    }
    if m == 0 {
        return Ok((0, 0));
    }
    while s > 0 && m % 10 == 0 {
        m /= 10;
        s -= 1;
    }
    if !(0..=MAX_SCALE).contains(&s) {
        return Err(format!(
            "kết quả cần scale {s} ngoài 0..={MAX_SCALE} chữ số thập phân"
        ));
    }
    let v =
        i64::try_from(m).map_err(|_| "tràn số thập phân (mantissa vượt int 64-bit)".to_string())?;
    Ok((v, s))
}

fn dec_record(m: i64, s: i32) -> Value {
    Value::record(
        "Decimal",
        vec![
            ("mantissa".into(), Value::Int(m)),
            ("scale".into(), Value::Int(i64::from(s))),
        ],
    )
}

fn doc_dec(v: &Value) -> Result<(i64, i32), String> {
    let Some(rec) = v.as_record() else {
        return Err("giá trị không phải `Decimal`".to_string());
    };
    if rec.name != "Decimal" {
        return Err(format!(
            "giá trị không phải `Decimal` (được `{}`)",
            rec.name
        ));
    }
    let mut m: Option<i64> = None;
    let mut s: Option<i64> = None;
    for (k, v) in &rec.fields {
        match k.as_str() {
            "mantissa" => {
                if let Value::Int(x) = v {
                    m = Some(*x);
                }
            }
            "scale" => {
                if let Value::Int(x) = v {
                    s = Some(*x);
                }
            }
            _ => {}
        }
    }
    let m = m.ok_or_else(|| "Decimal thiếu trường `mantissa: int`".to_string())?;
    let s = s.ok_or_else(|| "Decimal thiếu trường `scale: int`".to_string())?;
    let s = i32::try_from(s).map_err(|_| "Decimal.scale vượt int 32-bit".to_string())?;
    chuan_hoa(m, s)
}

fn parse_dec(s: &str) -> Result<(i64, i32), String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("chuỗi thập phân rỗng".to_string());
    }
    let (neg, rest) = match s.as_bytes()[0] {
        b'-' => (true, &s[1..]),
        b'+' => (false, &s[1..]),
        _ => (false, s),
    };
    if rest.is_empty() {
        return Err("thiếu chữ số".to_string());
    }
    let (phan_so, exp) = match rest.find(['e', 'E']) {
        Some(i) => {
            let e = &rest[i + 1..];
            if e.is_empty() || rest[i + 1..].contains(['e', 'E']) {
                return Err("số mũ không hợp lệ".to_string());
            }
            let exp: i32 = e
                .parse()
                .map_err(|_| format!("số mũ không hợp lệ: `{e}`"))?;
            if !(-100..=100).contains(&exp) {
                return Err("số mũ ngoài -100..=100".to_string());
            }
            (&rest[..i], exp)
        }
        None => (rest, 0),
    };
    let (int_part, frac_part) = match phan_so.split_once('.') {
        Some((a, b)) => {
            if b.contains('.') {
                return Err("nhiều hơn một dấu chấm thập phân".to_string());
            }
            (a, b)
        }
        None => (phan_so, ""),
    };
    if int_part.is_empty() && frac_part.is_empty() {
        return Err("thiếu chữ số".to_string());
    }
    if !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("ký tự không phải chữ số thập phân".to_string());
    }
    let mut digits = String::with_capacity(int_part.len() + frac_part.len());
    digits.push_str(int_part);
    digits.push_str(frac_part);
    // Bỏ số 0 đứng đầu để tránh tràn i128 do chuỗi dài vô nghĩa.
    let digits = digits.trim_start_matches('0');
    let mut mag: i128 = 0;
    for b in digits.bytes() {
        mag = mag
            .checked_mul(10)
            .and_then(|x| x.checked_add(i128::from(b - b'0')))
            .ok_or_else(|| "tràn số thập phân".to_string())?;
        if mag > i128::from(i64::MAX) && (frac_part.len() as i32 - exp) <= 0 {
            return Err("tràn số thập phân".to_string());
        }
    }
    let mut scale = frac_part.len() as i32 - exp;
    if scale < 0 {
        let mul = pow10_i128((-scale) as u32).ok_or_else(|| "tràn số thập phân".to_string())?;
        mag = mag
            .checked_mul(mul)
            .ok_or_else(|| "tràn số thập phân".to_string())?;
        scale = 0;
    }
    // Giảm số 0 thừa trước khi kiểm trần scale để `1.500e-1` vẫn khớp `0.15`.
    while scale > 0 && mag != 0 && mag % 10 == 0 {
        mag /= 10;
        scale -= 1;
    }
    if mag != 0 && scale > MAX_SCALE {
        return Err(format!(
            "số thập phân cần scale {scale} ngoài 0..={MAX_SCALE} chữ số thập phân"
        ));
    }
    if mag > i128::from(i64::MAX) {
        return Err("tràn số thập phân (mantissa vượt int 64-bit)".to_string());
    }
    let m = if neg { -(mag as i64) } else { mag as i64 };
    let (m, s) = chuan_hoa(m, scale)?;
    Ok((m, s))
}

fn to_str_dec(m: i64, s: i32) -> String {
    let neg = m < 0;
    let digits = (m as i128).unsigned_abs().to_string();
    let body = if s == 0 {
        digits
    } else {
        let s = s as usize;
        if digits.len() <= s {
            format!("0.{}{}", "0".repeat(s - digits.len()), digits)
        } else {
            let cut = digits.len() - s;
            format!("{}.{}", &digits[..cut], &digits[cut..])
        }
    };
    if neg && m != 0 {
        format!("-{body}")
    } else {
        body
    }
}

fn align(a: (i64, i32), b: (i64, i32)) -> Result<(i128, i128, i32), String> {
    let s = a.1.max(b.1);
    let da = (s - a.1) as u32;
    let db = (s - b.1) as u32;
    let ma = i128::from(a.0)
        .checked_mul(pow10_i128(da).ok_or_else(|| "tràn số thập phân".to_string())?)
        .ok_or_else(|| "tràn số thập phân".to_string())?;
    let mb = i128::from(b.0)
        .checked_mul(pow10_i128(db).ok_or_else(|| "tràn số thập phân".to_string())?)
        .ok_or_else(|| "tràn số thập phân".to_string())?;
    Ok((ma, mb, s))
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn round_div(num: i128, den: i128) -> i128 {
    // den > 0; làm tròn nửa ra xa 0.
    let neg = num < 0;
    let a = num.unsigned_abs();
    let d = den as u128;
    let q = a / d;
    let r = a % d;
    let mut q = q;
    if r * 2 >= d {
        q += 1;
    }
    if neg {
        -(q as i128)
    } else {
        q as i128
    }
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    let dec_arg = |i: usize| -> Result<(i64, i32), String> {
        doc_dec(&args[i]).map_err(|e| format!("`{name}`: đối số {} {e}", i + 1))
    };
    match id {
        StdId::DecimalParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            match parse_dec(s) {
                Ok((m, sc)) => Ok(Value::ok(dec_record(m, sc))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::DecimalFromInt => {
            let m = so(name, &args[0], 0, span)?;
            Ok(dec_record(m, 0))
        }
        StdId::DecimalFromParts => {
            let m = so(name, &args[0], 0, span)?;
            let s = so(name, &args[1], 1, span)?;
            let s = match i32::try_from(s) {
                Ok(v) => v,
                Err(_) => return Ok(err_std(name, "`decimal.from_parts`: scale vượt int 32-bit")),
            };
            match chuan_hoa(m, s) {
                Ok((m, s)) => Ok(Value::ok(dec_record(m, s))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::DecimalToStr => match dec_arg(0) {
            Ok((m, s)) => Ok(Value::Str(to_str_dec(m, s))),
            Err(e) => Ok(err_std(name, e)),
        },
        StdId::DecimalToFloat => match dec_arg(0) {
            Ok((m, s)) => {
                let d = 10f64.powi(s);
                Ok(Value::Float(m as f64 / d))
            }
            Err(e) => Ok(err_std(name, e)),
        },
        StdId::DecimalAdd | StdId::DecimalSub => {
            let a = match dec_arg(0) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let b = match dec_arg(1) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let (ma, mb, s) = match align(a, b) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, format!("`{name}`: {e}"))),
            };
            let r = if id == StdId::DecimalAdd {
                ma.checked_add(mb)
            } else {
                ma.checked_sub(mb)
            };
            match r
                .ok_or_else(|| "tràn số thập phân".to_string())
                .and_then(|v| tu_i128(v, s))
            {
                Ok((m, s)) => Ok(Value::ok(dec_record(m, s))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::DecimalMul => {
            let a = match dec_arg(0) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let b = match dec_arg(1) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let r = i128::from(a.0)
                .checked_mul(i128::from(b.0))
                .ok_or_else(|| "tràn số thập phân".to_string())
                .and_then(|v| tu_i128(v, a.1 + b.1));
            match r {
                Ok((m, s)) => Ok(Value::ok(dec_record(m, s))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::DecimalDiv => {
            let a = match dec_arg(0) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let b = match dec_arg(1) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let scale = so(name, &args[2], 2, span)?;
            if !(0..=i64::from(MAX_SCALE)).contains(&scale) {
                return Ok(err_std(
                    name,
                    format!("`{name}`: scale phải trong 0..={MAX_SCALE}, được {scale}"),
                ));
            }
            if b.0 == 0 {
                return Ok(err_std(name, format!("`{name}`: chia cho 0")));
            }
            let scale = scale as i32;
            let mut num = i128::from(a.0);
            let mut den = i128::from(b.0);
            let g = gcd(num, den);
            if g != 0 {
                num /= g;
                den /= g;
            }
            if den < 0 {
                num = -num;
                den = -den;
            }
            let e = scale + b.1 - a.1;
            let r = if e >= 0 {
                pow10_i128(e as u32)
                    .ok_or_else(|| "tràn số thập phân".to_string())
                    .and_then(|p| {
                        num.checked_mul(p)
                            .ok_or_else(|| "tràn số thập phân".to_string())
                    })
                    .and_then(|n| tu_i128(round_div(n, den), scale))
            } else {
                pow10_i128((-e) as u32)
                    .ok_or_else(|| "tràn số thập phân".to_string())
                    .and_then(|p| {
                        den.checked_mul(p)
                            .ok_or_else(|| "tràn số thập phân".to_string())
                    })
                    .and_then(|d| tu_i128(round_div(num, d), scale))
            };
            match r {
                Ok((m, sc)) => Ok(Value::ok(dec_record(m, sc))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::DecimalRound => {
            let a = match dec_arg(0) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let places = so(name, &args[1], 1, span)?;
            if !(0..=i64::from(MAX_SCALE)).contains(&places) {
                return Ok(err_std(
                    name,
                    format!("`{name}`: places phải trong 0..={MAX_SCALE}, được {places}"),
                ));
            }
            let places = places as i32;
            let r = if places >= a.1 {
                Ok(a)
            } else {
                let diff = (a.1 - places) as u32;
                pow10_i128(diff)
                    .ok_or_else(|| "tràn số thập phân".to_string())
                    .and_then(|p| tu_i128(round_div(i128::from(a.0), p), places))
            };
            match r {
                Ok((m, s)) => Ok(Value::ok(dec_record(m, s))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::DecimalNeg => match dec_arg(0) {
            Ok((m, s)) => match m.checked_neg() {
                Some(n) => Ok(Value::ok(dec_record(n, s))),
                None => Ok(err_std(
                    name,
                    format!("`{name}`: tràn số thập phân khi đổi dấu"),
                )),
            },
            Err(e) => Ok(err_std(name, e)),
        },
        StdId::DecimalAbs => match dec_arg(0) {
            Ok((m, s)) => match m.checked_abs() {
                Some(n) => Ok(Value::ok(dec_record(n, s))),
                None => Ok(err_std(
                    name,
                    format!("`{name}`: tràn số thập phân khi lấy abs"),
                )),
            },
            Err(e) => Ok(err_std(name, e)),
        },
        StdId::DecimalCmp => {
            let a = match dec_arg(0) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let b = match dec_arg(1) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, e)),
            };
            let (ma, mb, _) = match align(a, b) {
                Ok(v) => v,
                Err(e) => return Ok(err_std(name, format!("`{name}`: {e}"))),
            };
            Ok(Value::Int(match ma.cmp(&mb) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }))
        }
        StdId::DecimalIsZero => match dec_arg(0) {
            Ok((m, _)) => Ok(Value::Bool(m == 0)),
            Err(e) => Ok(err_std(name, e)),
        },
        StdId::DecimalScale => match dec_arg(0) {
            Ok((_, s)) => Ok(Value::Int(i64::from(s))),
            Err(e) => Ok(err_std(name, e)),
        },
        StdId::DecimalMantissa => match dec_arg(0) {
            Ok((m, _)) => Ok(Value::Int(m)),
            Err(e) => Ok(err_std(name, e)),
        },
        _ => unreachable!("dispatch::decimal::goi nhận nhầm `{name}`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_va_chuan_hoa() {
        assert_eq!(parse_dec("0").unwrap(), (0, 0));
        assert_eq!(parse_dec("-0.00").unwrap(), (0, 0));
        assert_eq!(parse_dec("1.2300").unwrap(), (123, 2));
        assert_eq!(parse_dec("+15").unwrap(), (15, 0));
        assert_eq!(parse_dec(".5").unwrap(), (5, 1));
        assert_eq!(parse_dec("1.5e-2").unwrap(), (15, 3));
        assert_eq!(parse_dec("1.50e1").unwrap(), (15, 0));
        assert!(parse_dec("").is_err());
        assert!(parse_dec("abc").is_err());
        assert!(parse_dec("1e100").is_err());
        assert!(parse_dec("0.0000000000000000001").is_err());
        assert_eq!(to_str_dec(123, 2), "1.23");
        assert_eq!(to_str_dec(-5, 2), "-0.05");
        assert_eq!(to_str_dec(0, 0), "0");
    }

    #[test]
    fn cong_tru_nhan_chia_tron() {
        let rec = |m, s| {
            Value::record(
                "Decimal",
                vec![
                    ("mantissa".into(), Value::Int(m)),
                    ("scale".into(), Value::Int(s)),
                ],
            )
        };
        let ok_dec = |v: Value| match v {
            Value::Enum(e) if e.variant == "Ok" => {
                let Value::Record(r) = &e.args[0] else {
                    panic!("Ok phải chứa record")
                };
                let m = match &r.fields[0].1 {
                    Value::Int(x) => *x,
                    _ => panic!(),
                };
                let s = match &r.fields[1].1 {
                    Value::Int(x) => *x,
                    _ => panic!(),
                };
                (m, s)
            }
            other => panic!("phải Ok, được {:?}", other),
        };
        let p = Span::new(0, 0);
        let a = rec(123, 2); // 1.23
        let b = rec(7, 1); // 0.7
        assert_eq!(
            ok_dec(goi(StdId::DecimalAdd, &[a.clone(), b.clone()], p).unwrap()),
            (193, 2)
        );
        assert_eq!(
            ok_dec(goi(StdId::DecimalSub, &[a.clone(), b.clone()], p).unwrap()),
            (53, 2)
        );
        assert_eq!(
            ok_dec(goi(StdId::DecimalMul, &[a.clone(), b], p).unwrap()),
            (861, 3)
        );
        assert_eq!(
            ok_dec(goi(StdId::DecimalDiv, &[rec(1, 0), rec(4, 0), Value::Int(3)], p).unwrap()),
            (25, 2)
        );
        assert_eq!(
            ok_dec(goi(StdId::DecimalRound, &[rec(125, 2), Value::Int(1)], p).unwrap()),
            (13, 1)
        );
        // chia cho 0 ⇒ Err, không trap
        match goi(StdId::DecimalDiv, &[a, rec(0, 0), Value::Int(2)], p).unwrap() {
            Value::Enum(e) => assert_eq!(e.variant, "Err"),
            other => panic!("phải Err, được {other:?}"),
        }
    }
}
