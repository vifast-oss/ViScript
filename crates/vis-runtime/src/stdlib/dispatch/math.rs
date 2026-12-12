// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 117 (VD-514)** — `std.math` thuần `f64`/`i64`, không host, không dep.
//!
//! Miền số thực theo IEEE-754: `sqrt(-1)`/`ln(-1)` trả `NaN` (không trap); `math.abs_int`
//! là ngoại lệ có kiểm tràn (`i64::MIN` ⇒ `VS0507`, VD-582). `math.clamp` không panic khi `lo > hi`.

use super::super::*;

fn f(args: &[Value], i: usize) -> f64 {
    match &args[i] {
        Value::Float(x) => *x,
        _ => unreachable!("kiem_by_id đã kiểm float"),
    }
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    match id {
        StdId::MathAbs => Ok(Value::Float(f(args, 0).abs())),
        StdId::MathAbsInt => {
            let Value::Int(x) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            let Some(v) = x.checked_abs() else {
                use crate::codes::OVERFLOW;
                return Err(Abort::Trap(Trap::new(
                    OVERFLOW,
                    "`math.abs_int`: tràn số (i64::MIN)",
                    span,
                )));
            };
            Ok(Value::Int(v))
        }
        // **Sóng 147 (VD-545)** — gcd/lcm/is_prime; lcm tràn hoặc gcd vượt i64 ⇒ trap
        // (**Sóng 185 (VD-582)**: đổi sang `VS0507` cho đồng nhất với tràn số học khác).
        StdId::MathGcd | StdId::MathLcm => {
            let name = id.as_str();
            let a = so(name, &args[0], 0, span)?;
            let b = so(name, &args[1], 1, span)?;
            let r = if name == "math.gcd" {
                vis_core::mathint::gcd(a, b)
            } else {
                vis_core::mathint::lcm(a, b)
            };
            r.map(Value::Int).map_err(|m| {
                use crate::codes::OVERFLOW;
                Abort::Trap(Trap::new(OVERFLOW, m, span))
            })
        }
        StdId::MathIsPrime => {
            let Value::Int(n) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            Ok(Value::Bool(vis_core::mathint::is_prime(*n)))
        }
        StdId::MathMin => Ok(Value::Float(f(args, 0).min(f(args, 1)))),
        StdId::MathMax => Ok(Value::Float(f(args, 0).max(f(args, 1)))),
        StdId::MathClamp => {
            let x = f(args, 0);
            let lo = f(args, 1);
            let hi = f(args, 2);
            // `f64::clamp` panic khi lo > hi; giữ ngữ nghĩa "kẹp" không panic.
            Ok(Value::Float(if x < lo {
                lo
            } else if x > hi {
                hi
            } else {
                x
            }))
        }
        StdId::MathFloor => Ok(Value::Float(f(args, 0).floor())),
        StdId::MathCeil => Ok(Value::Float(f(args, 0).ceil())),
        StdId::MathRound => Ok(Value::Float(f(args, 0).round())),
        StdId::MathTrunc => Ok(Value::Float(f(args, 0).trunc())),
        StdId::MathSqrt => Ok(Value::Float(f(args, 0).sqrt())),
        StdId::MathPow => Ok(Value::Float(f(args, 0).powf(f(args, 1)))),
        StdId::MathExp => Ok(Value::Float(f(args, 0).exp())),
        StdId::MathLn => Ok(Value::Float(f(args, 0).ln())),
        StdId::MathLog10 => Ok(Value::Float(f(args, 0).log10())),
        StdId::MathLog2 => Ok(Value::Float(f(args, 0).log2())),
        StdId::MathSin => Ok(Value::Float(f(args, 0).sin())),
        StdId::MathCos => Ok(Value::Float(f(args, 0).cos())),
        StdId::MathTan => Ok(Value::Float(f(args, 0).tan())),
        StdId::MathAsin => Ok(Value::Float(f(args, 0).asin())),
        StdId::MathAcos => Ok(Value::Float(f(args, 0).acos())),
        StdId::MathAtan => Ok(Value::Float(f(args, 0).atan())),
        StdId::MathAtan2 => Ok(Value::Float(f(args, 0).atan2(f(args, 1)))),
        StdId::MathCbrt => Ok(Value::Float(f(args, 0).cbrt())),
        StdId::MathTanh => Ok(Value::Float(f(args, 0).tanh())),
        // **ST-536 (VD-627)**: hyperbolic + exp2 — IEEE như Rust, không trap.
        StdId::MathSinh => Ok(Value::Float(f(args, 0).sinh())),
        StdId::MathCosh => Ok(Value::Float(f(args, 0).cosh())),
        StdId::MathAsinh => Ok(Value::Float(f(args, 0).asinh())),
        StdId::MathAcosh => Ok(Value::Float(f(args, 0).acosh())),
        StdId::MathAtanh => Ok(Value::Float(f(args, 0).atanh())),
        StdId::MathExp2 => Ok(Value::Float(f(args, 0).exp2())),
        StdId::MathHypot => Ok(Value::Float(f(args, 0).hypot(f(args, 1)))),
        StdId::MathIsNan => Ok(Value::Bool(f(args, 0).is_nan())),
        StdId::MathIsInf => Ok(Value::Bool(f(args, 0).is_infinite())),
        StdId::MathIsFinite => Ok(Value::Bool(f(args, 0).is_finite())),
        // **VD-619 (ST-525a)**: `signum` giữ `±0.0` (trả lại chính `x`), khác
        // `f64::signum` vốn cho `±0.0 ⇒ ±1.0`; NaN ⇒ NaN, ±inf ⇒ ±1.
        // **ST-575 (VD-650)**: bản `int` — không trap, kẹp `lo > hi` giữ đối xứng float.
        StdId::MathMinInt => {
            let Value::Int(a) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            let Value::Int(b) = &args[1] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            Ok(Value::Int(*a.min(b)))
        }
        StdId::MathMaxInt => {
            let Value::Int(a) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            let Value::Int(b) = &args[1] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            Ok(Value::Int(*a.max(b)))
        }
        StdId::MathClampInt => {
            let Value::Int(x) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            let Value::Int(lo) = &args[1] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            let Value::Int(hi) = &args[2] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            // Cùng chính sách `math.clamp` float: `lo > hi` không panic, kẹp theo `lo` trước.
            Ok(Value::Int(if x < lo {
                *lo
            } else if x > hi {
                *hi
            } else {
                *x
            }))
        }
        StdId::MathSignumInt => {
            let Value::Int(x) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm int")
            };
            Ok(Value::Int(x.signum()))
        }
        StdId::MathSignum => {
            let x = f(args, 0);
            let s = if x == 0.0 {
                x
            } else if x.is_nan() {
                f64::NAN
            } else if x > 0.0 {
                1.0
            } else {
                -1.0
            };
            Ok(Value::Float(s))
        }
        StdId::MathPi => Ok(Value::Float(std::f64::consts::PI)),
        StdId::MathE => Ok(Value::Float(std::f64::consts::E)),
        _ => unreachable!("dispatch::math::goi chỉ nhận StdId::Math*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goi1(id: StdId, x: f64) -> f64 {
        match goi(id, &[Value::Float(x)], Span::new(0, 0)).unwrap() {
            Value::Float(v) => v,
            _ => panic!("phải trả float"),
        }
    }

    #[test]
    fn luong_giac_va_lam_tron() {
        assert_eq!(goi1(StdId::MathAbs, -2.5), 2.5);
        assert_eq!(goi1(StdId::MathFloor, 2.9), 2.0);
        assert_eq!(goi1(StdId::MathCeil, 2.1), 3.0);
        assert_eq!(goi1(StdId::MathTrunc, -2.9), -2.0);
        assert_eq!(goi1(StdId::MathRound, 2.5), 3.0);
        assert!((goi1(StdId::MathSqrt, 9.0) - 3.0).abs() < 1e-12);
        assert!((goi1(StdId::MathSin, std::f64::consts::FRAC_PI_2) - 1.0).abs() < 1e-12);
        assert!((goi1(StdId::MathLog2, 8.0) - 3.0).abs() < 1e-12);
    }

    #[test]
    fn min_max_clamp_va_hang_so() {
        let hai = |a: f64, b: f64| [Value::Float(a), Value::Float(b)];
        match goi(StdId::MathMin, &hai(3.0, 1.0), Span::new(0, 0)).unwrap() {
            Value::Float(v) => assert_eq!(v, 1.0),
            _ => panic!(),
        }
        match goi(StdId::MathMax, &hai(3.0, 1.0), Span::new(0, 0)).unwrap() {
            Value::Float(v) => assert_eq!(v, 3.0),
            _ => panic!(),
        }
        let ba = [Value::Float(5.0), Value::Float(1.0), Value::Float(3.0)];
        match goi(StdId::MathClamp, &ba, Span::new(0, 0)).unwrap() {
            Value::Float(v) => assert_eq!(v, 3.0),
            _ => panic!(),
        }
        // **VD-594 (G2)**: NaN — `min`/`max` theo minNum, `clamp`/`abs` lan NaN.
        for (id, a, b) in [
            (StdId::MathMin, f64::NAN, 1.0),
            (StdId::MathMin, 1.0, f64::NAN),
        ] {
            match goi(id, &hai(a, b), Span::new(0, 0)).unwrap() {
                Value::Float(v) => assert_eq!(v, 1.0),
                _ => panic!(),
            }
        }
        match goi(StdId::MathMax, &hai(f64::NAN, 1.0), Span::new(0, 0)).unwrap() {
            Value::Float(v) => assert_eq!(v, 1.0),
            _ => panic!(),
        }
        let nan3 = [Value::Float(f64::NAN), Value::Float(1.0), Value::Float(3.0)];
        match goi(StdId::MathClamp, &nan3, Span::new(0, 0)).unwrap() {
            Value::Float(v) => assert!(v.is_nan()),
            _ => panic!(),
        }
        assert!(goi1(StdId::MathAbs, f64::NAN).is_nan());
        match goi(StdId::MathPi, &[], Span::new(0, 0)).unwrap() {
            Value::Float(v) => assert!((v - std::f64::consts::PI).abs() < 1e-15),
            _ => panic!(),
        }
    }

    #[test]
    fn signum_va_is_finite() {
        assert_eq!(goi1(StdId::MathSignum, 3.5), 1.0);
        assert_eq!(goi1(StdId::MathSignum, -3.5), -1.0);
        assert_eq!(goi1(StdId::MathSignum, f64::INFINITY), 1.0);
        assert_eq!(goi1(StdId::MathSignum, f64::NEG_INFINITY), -1.0);
        assert!(goi1(StdId::MathSignum, f64::NAN).is_nan());
        let duong = goi1(StdId::MathSignum, 0.0);
        assert_eq!(duong, 0.0);
        assert!(!duong.is_sign_negative());
        let am = goi1(StdId::MathSignum, -0.0);
        assert_eq!(am, 0.0);
        assert!(am.is_sign_negative(), "signum(-0.0) phải giữ dấu âm");
        for (x, mong) in [
            (0.0, true),
            (-0.0, true),
            (1.5, true),
            (f64::NAN, false),
            (f64::INFINITY, false),
            (f64::NEG_INFINITY, false),
        ] {
            match goi(StdId::MathIsFinite, &[Value::Float(x)], Span::new(0, 0)).unwrap() {
                Value::Bool(b) => assert_eq!(b, mong, "is_finite({x})"),
                _ => panic!("phải trả bool"),
            }
        }
    }

    #[test]
    fn abs_int_tran_va_nan_inf() {
        match goi(StdId::MathAbsInt, &[Value::Int(i64::MIN)], Span::new(0, 0)) {
            Err(Abort::Trap(t)) => assert_eq!(t.code.short, "VS0507"),
            other => panic!("i64::MIN phải trap VS0507: {other:?}"),
        }
        assert!(matches!(
            goi(StdId::MathIsNan, &[Value::Float(f64::NAN)], Span::new(0, 0)).unwrap(),
            Value::Bool(true)
        ));
        assert!(matches!(
            goi(
                StdId::MathIsInf,
                &[Value::Float(f64::INFINITY)],
                Span::new(0, 0)
            )
            .unwrap(),
            Value::Bool(true)
        ));
    }
}
