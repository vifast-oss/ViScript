// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1376 (0.13-5d nền, ADR-039)** — `std/testing`: helper kiểm thử **thuần**, không cần
//! framework ngoài. Mọi hàm trả `Result[(), Error]`: đạt ⇒ `Ok(())`; không đạt ⇒
//! `Err(Error { message, source: None, span: None })` **dữ liệu**, không panic/trap.
//!
//! - `assert_eq(a, b)`: so bằng `Value::eq_value` (cùng `==` của ngôn ngữ).
//! - `assert_ne(a, b)`: phủ định `assert_eq`.
//! - `assert_true(cond)` / `assert_false(cond)`: kiểm `bool`.
//! - `assert_ok(r)` / `assert_err(r)`: kiểm biến thể `Result[T, Error]`.
//!
//! Thông điệp in giá trị **an toàn**: bộ định dạng riêng cắt theo độ sâu và số byte
//! (`MAX_DO_SAU`/`MAX_KY_TU`), không đệ quy vô hạn/không dựng chuỗi khổng lồ cho cấu trúc lớn.

use super::super::*;

const MAX_DO_SAU: usize = 6;
const MAX_KY_TU: usize = 240;

fn them(out: &mut String, s: &str) {
    if out.len() >= MAX_KY_TU {
        return;
    }
    let con = MAX_KY_TU - out.len();
    if s.len() <= con {
        out.push_str(s);
        return;
    }
    let mut cat = con.saturating_sub(3);
    while cat > 0 && !s.is_char_boundary(cat) {
        cat -= 1;
    }
    out.push_str(&s[..cat]);
    if out.len() + '…'.len_utf8() <= MAX_KY_TU {
        out.push('…');
    }
}

fn viet_gon(out: &mut String, v: &Value, sau: usize) {
    if out.len() >= MAX_KY_TU {
        return;
    }
    match v {
        Value::Str(s) | Value::Path(s) => {
            them(out, "\"");
            for ch in s.chars() {
                // Chừa chỗ cho 1 scalar tối đa 4 byte + dấu cắt `…` (3) + nháy đóng.
                if out.len() + 8 > MAX_KY_TU {
                    them(out, "…");
                    break;
                }
                for c in ch.escape_debug() {
                    let mut buf = [0u8; 4];
                    them(out, c.encode_utf8(&mut buf));
                }
            }
            if out.len() < MAX_KY_TU {
                out.push('"');
            }
        }
        Value::Bytes(bs) => {
            them(out, "bytes[");
            for (i, b) in bs.iter().enumerate() {
                if out.len() >= MAX_KY_TU {
                    break;
                }
                if i > 0 {
                    them(out, ", ");
                }
                them(out, &b.to_string());
            }
            them(out, "]");
        }
        Value::List(xs) => {
            if sau >= MAX_DO_SAU {
                them(out, "[…]");
                return;
            }
            them(out, "[");
            for (i, x) in xs.iter().enumerate() {
                if out.len() >= MAX_KY_TU {
                    break;
                }
                if i > 0 {
                    them(out, ", ");
                }
                viet_gon(out, x, sau + 1);
            }
            them(out, "]");
        }
        Value::Set(xs) => {
            if sau >= MAX_DO_SAU {
                them(out, "set{…}");
                return;
            }
            them(out, "set{");
            for (i, x) in xs.iter().enumerate() {
                if out.len() >= MAX_KY_TU {
                    break;
                }
                if i > 0 {
                    them(out, ", ");
                }
                viet_gon(out, x, sau + 1);
            }
            them(out, "}");
        }
        Value::Map(kv) => {
            if sau >= MAX_DO_SAU {
                them(out, "{…}");
                return;
            }
            them(out, "{");
            for (i, (k, val)) in kv.iter().enumerate() {
                if out.len() >= MAX_KY_TU {
                    break;
                }
                if i > 0 {
                    them(out, ", ");
                }
                viet_gon(out, k, sau + 1);
                them(out, ": ");
                viet_gon(out, val, sau + 1);
            }
            them(out, "}");
        }
        Value::Record(r) => {
            if sau >= MAX_DO_SAU {
                them(out, "{…}");
                return;
            }
            let ten = vis_core::value::ten_hien_thi(&r.name);
            if ten == "Error" {
                if let Some((_, msg)) = r.fields.iter().find(|(n, _)| n == "message") {
                    viet_gon(out, msg, sau + 1);
                } else {
                    them(out, "{unknown Error}");
                }
                return;
            }
            them(out, ten);
            them(out, if ten.is_empty() { "{" } else { "(" });
            for (i, (n, val)) in r.fields.iter().enumerate() {
                if out.len() >= MAX_KY_TU {
                    break;
                }
                if i > 0 {
                    them(out, ", ");
                }
                them(out, n);
                them(out, ": ");
                viet_gon(out, val, sau + 1);
            }
            them(out, if ten.is_empty() { "}" } else { ")" });
        }
        Value::Enum(e) => {
            if sau >= MAX_DO_SAU {
                them(out, "…");
                return;
            }
            them(out, &e.variant);
            let args = e.args.as_slice();
            if !args.is_empty() {
                them(out, "(");
                for (i, x) in args.iter().enumerate() {
                    if out.len() >= MAX_KY_TU {
                        break;
                    }
                    if i > 0 {
                        them(out, ", ");
                    }
                    viet_gon(out, x, sau + 1);
                }
                them(out, ")");
            }
        }
        // Vô hướng/handle: `show()` hằng thời gian và không đệ quy cấu trúc.
        _ => them(out, &v.show()),
    }
}

/// Biểu diễn gọn, an toàn (có trần độ sâu + độ dài) cho thông điệp assertion.
fn in_an_toan(v: &Value) -> String {
    let mut out = String::new();
    viet_gon(&mut out, v, 0);
    out
}

fn loi_assert(name: &str, msg: String) -> Value {
    err_std(name, msg)
}

fn dat() -> Value {
    Value::ok(Value::Unit)
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::TestingAssertEq => {
            if args[0].eq_value(&args[1]) {
                Ok(dat())
            } else {
                Ok(loi_assert(
                    name,
                    format!(
                        "assert_eq thất bại: trái = {}, phải = {}",
                        in_an_toan(&args[0]),
                        in_an_toan(&args[1])
                    ),
                ))
            }
        }
        StdId::TestingAssertNe => {
            if !args[0].eq_value(&args[1]) {
                Ok(dat())
            } else {
                Ok(loi_assert(
                    name,
                    format!(
                        "assert_ne thất bại: trái == phải = {}",
                        in_an_toan(&args[0])
                    ),
                ))
            }
        }
        StdId::TestingAssertTrue => match &args[0] {
            Value::Bool(true) => Ok(dat()),
            Value::Bool(false) => Ok(loi_assert(name, "assert_true thất bại: nhận false".into())),
            other => Err(loi(
                format!("`{name}`: đối số 1 cần `bool`, được `{}`", other.show()),
                span,
            )),
        },
        StdId::TestingAssertFalse => match &args[0] {
            Value::Bool(false) => Ok(dat()),
            Value::Bool(true) => Ok(loi_assert(name, "assert_false thất bại: nhận true".into())),
            other => Err(loi(
                format!("`{name}`: đối số 1 cần `bool`, được `{}`", other.show()),
                span,
            )),
        },
        StdId::TestingAssertOk | StdId::TestingAssertErr => {
            let Some((en, var, ag)) = args[0].as_enum() else {
                return Err(loi(
                    format!(
                        "`{name}`: đối số 1 cần `Result[T, Error]`, được `{}`",
                        args[0].show()
                    ),
                    span,
                ));
            };
            if en.as_str() != "Result" || ag.len() != 1 {
                return Err(loi(
                    format!(
                        "`{name}`: đối số 1 cần `Result[T, Error]`, được `{}`",
                        args[0].show()
                    ),
                    span,
                ));
            }
            let la_ok = var.as_str() == "Ok";
            let la_err = var.as_str() == "Err";
            if !la_ok && !la_err {
                return Err(loi(
                    format!(
                        "`{name}`: đối số 1 cần `Result[T, Error]`, được `{}`",
                        args[0].show()
                    ),
                    span,
                ));
            }
            match id {
                StdId::TestingAssertOk => {
                    if la_ok {
                        Ok(dat())
                    } else {
                        Ok(loi_assert(
                            name,
                            format!("assert_ok thất bại: nhận Err({})", in_an_toan(&ag[0])),
                        ))
                    }
                }
                _ => {
                    if la_err {
                        Ok(dat())
                    } else {
                        Ok(loi_assert(
                            name,
                            format!("assert_err thất bại: nhận Ok({})", in_an_toan(&ag[0])),
                        ))
                    }
                }
            }
        }
        _ => unreachable!("dispatch::testing::goi chỉ nhận StdId::Testing*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn la_ok(v: &Value) -> bool {
        matches!(v.as_enum(), Some((e, var, _)) if e == "Result" && var == "Ok")
    }

    fn la_err(v: &Value) -> bool {
        matches!(v.as_enum(), Some((e, var, _)) if e == "Result" && var == "Err")
    }

    #[test]
    fn assert_eq_ne_dung_va_sai() {
        let ok = goi(
            StdId::TestingAssertEq,
            &[Value::Int(1), Value::Float(1.0)],
            Span::default(),
        )
        .expect("không trap");
        assert!(
            la_ok(&ok),
            "Int(1) == Float(1.0) theo eq_value: {}",
            ok.show()
        );
        let err = goi(
            StdId::TestingAssertEq,
            &[Value::Int(1), Value::Str("1".into())],
            Span::default(),
        )
        .expect("không trap");
        assert!(la_err(&err));
        let msg = err.show();
        assert!(msg.contains("assert_eq thất bại"), "{msg}");
        assert!(msg.contains("trái = 1"), "{msg}");
        assert!(msg.contains("phải = \"1\""), "{msg}");
        let ne_ok = goi(
            StdId::TestingAssertNe,
            &[Value::Int(1), Value::Int(2)],
            Span::default(),
        )
        .unwrap();
        assert!(la_ok(&ne_ok));
        let ne_err = goi(
            StdId::TestingAssertNe,
            &[Value::Int(2), Value::Int(2)],
            Span::default(),
        )
        .unwrap();
        assert!(la_err(&ne_err));
        assert!(ne_err.show().contains("assert_ne thất bại"));
        // NaN != NaN theo eq_value ⇒ assert_eq đỏ, assert_ne xanh.
        let nan = Value::Float(f64::NAN);
        assert!(la_err(
            &goi(
                StdId::TestingAssertEq,
                &[nan.clone(), nan.clone()],
                Span::default()
            )
            .unwrap()
        ));
        assert!(la_ok(
            &goi(
                StdId::TestingAssertNe,
                &[nan.clone(), nan.clone()],
                Span::default()
            )
            .unwrap()
        ));
    }

    #[test]
    fn assert_true_false_va_kieu_sai_trap() {
        assert!(la_ok(
            &goi(
                StdId::TestingAssertTrue,
                &[Value::Bool(true)],
                Span::default()
            )
            .unwrap()
        ));
        let e = goi(
            StdId::TestingAssertTrue,
            &[Value::Bool(false)],
            Span::default(),
        )
        .unwrap();
        assert!(la_err(&e));
        assert!(e.show().contains("assert_true thất bại"));
        assert!(la_ok(
            &goi(
                StdId::TestingAssertFalse,
                &[Value::Bool(false)],
                Span::default()
            )
            .unwrap()
        ));
        let e = goi(
            StdId::TestingAssertFalse,
            &[Value::Bool(true)],
            Span::default(),
        )
        .unwrap();
        assert!(la_err(&e));
        assert!(e.show().contains("assert_false thất bại"));
        // Sai kiểu ở đường không qua `kiem_by_id` vẫn là trap `VS0501`, không panic.
        assert!(goi(StdId::TestingAssertTrue, &[Value::Int(1)], Span::default()).is_err());
    }

    #[test]
    fn assert_ok_err_va_khong_phai_result() {
        let ok = Value::ok(Value::Int(7));
        let err = err_std("testing.assert_eq", "lỗi");
        assert!(la_ok(
            &goi(
                StdId::TestingAssertOk,
                std::slice::from_ref(&ok),
                Span::default()
            )
            .unwrap()
        ));
        let e = goi(
            StdId::TestingAssertOk,
            std::slice::from_ref(&err),
            Span::default(),
        )
        .unwrap();
        assert!(la_err(&e));
        assert!(
            e.show().contains("assert_ok thất bại: nhận Err(\"lỗi\")"),
            "{}",
            e.show()
        );
        assert!(la_ok(
            &goi(
                StdId::TestingAssertErr,
                std::slice::from_ref(&err),
                Span::default()
            )
            .unwrap()
        ));
        let e = goi(StdId::TestingAssertErr, &[ok], Span::default()).unwrap();
        assert!(la_err(&e));
        assert!(
            e.show().contains("assert_err thất bại: nhận Ok(7)"),
            "{}",
            e.show()
        );
        assert!(goi(StdId::TestingAssertOk, &[Value::Int(1)], Span::default()).is_err());
    }

    #[test]
    fn in_gia_tri_an_toan_khong_no_va_khong_tran_kien_truc() {
        // Chuỗi rất dài bị cắt, vẫn là UTF-8 hợp lệ và có dấu cắt.
        let dai = "á".repeat(10_000);
        let s = in_an_toan(&Value::Str(dai));
        assert!(s.len() <= MAX_KY_TU + 8, "độ dài {} vượt trần", s.len());
        assert!(s.contains('…'), "phải có dấu cắt: {s:?}");
        assert!(s.starts_with('"') && s.ends_with('"'));
        // Danh sách lồng rất sâu dừng theo trần độ sâu, không đệ quy vô hạn.
        let mut v = Value::Int(1);
        for _ in 0..5_000 {
            v = Value::list(vec![v]);
        }
        let s = in_an_toan(&v);
        assert!(s.contains('…'), "lồng sâu phải cắt: {s:?}");
        assert!(s.len() <= MAX_KY_TU + 8);
        // Tháo lặp từng lớp trước khi drop để không phụ thuộc drop đệ quy sâu
        // (stack test thread Windows 1 MiB: drop 5.000 `Rc<Vec<Value>>` lồng nhau tràn stack).
        let mut cur = v;
        loop {
            let next = match &cur {
                Value::List(xs) => xs.first().cloned(),
                _ => None,
            };
            match next {
                Some(inner) => cur = inner,
                None => break,
            }
        }
        assert!(matches!(cur, Value::Int(1)));
        // Danh sách rộng bị cắt theo byte, không dựng khổng lồ.
        let rong = Value::list((0..100_000).map(Value::Int).collect());
        let s = in_an_toan(&rong);
        assert!(s.len() <= MAX_KY_TU + 8, "{}", s.len());
    }
}
