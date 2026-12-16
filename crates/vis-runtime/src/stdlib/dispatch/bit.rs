// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-875 (VD-899)** — `std/bit`: 7 phép bit trên `int` 64-bit có dấu (bù hai).
//! `shl/shr/ushr` nhận số đếm `0..=63`; ngoài miền ⇒ `Err` dữ liệu (`Result[int, Error]`,
//! không trap). `shr` số học (giữ dấu), `ushr` logic (`int` âm coi là mẫu `u64`).

use super::super::*;

fn int_arg(args: &[Value], i: usize, ten: &str) -> i64 {
    match &args[i] {
        Value::Int(n) => *n,
        other => unreachable!(
            "`{ten}`: đối số {} đã được kiểm là int, được `{}`",
            i + 1,
            other.show()
        ),
    }
}

pub(crate) fn goi(id: StdId, args: &[Value], _span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::BitBand => Ok(Value::Int(int_arg(args, 0, name) & int_arg(args, 1, name))),
        StdId::BitBor => Ok(Value::Int(int_arg(args, 0, name) | int_arg(args, 1, name))),
        StdId::BitBxor => Ok(Value::Int(int_arg(args, 0, name) ^ int_arg(args, 1, name))),
        StdId::BitBnot => Ok(Value::Int(!int_arg(args, 0, name))),
        StdId::BitShl | StdId::BitShr | StdId::BitUshr => {
            let x = int_arg(args, 0, name);
            let n = int_arg(args, 1, name);
            if !(0..=63).contains(&n) {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: số đếm dịch chuyển phải trong 0..=63, được {n}"),
                    None,
                )));
            }
            let k = n as u32;
            let v = match id {
                StdId::BitShl => (x as u64).wrapping_shl(k) as i64,
                StdId::BitShr => x >> k,
                _ => ((x as u64) >> k) as i64,
            };
            Ok(Value::ok(Value::Int(v)))
        }
        _ => unreachable!("dispatch::bit::goi chỉ nhận StdId::Bit*"),
    }
}
