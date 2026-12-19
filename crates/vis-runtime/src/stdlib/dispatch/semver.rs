// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 146 (VD-544)** — `std.semver`: `is_valid` và `compare` (SemVer 2.0.0).
//!
//! Logic thuần nằm ở `vis_core::semver`; `compare` trả `Result[int, Error]` **dữ liệu**
//! (chuỗi không hợp lệ ⇒ `Err`, không trap), `is_valid` không bao giờ trap.

use super::super::*;

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::SemverIsValid => {
            let s = chuoi("semver.is_valid", &args[0], 0, span)?;
            Ok(Value::Bool(vis_core::semver::is_valid(s)))
        }
        StdId::SemverCompare => {
            let a = chuoi("semver.compare", &args[0], 0, span)?;
            let b = chuoi("semver.compare", &args[1], 1, span)?;
            match vis_core::semver::compare(a, b) {
                Ok(n) => Ok(Value::ok(Value::Int(i64::from(n)))),
                Err(m) => Ok(err_std(name, m)),
            }
        }
        _ => unreachable!("dispatch::semver::goi chỉ nhận StdId::Semver*"),
    }
}
