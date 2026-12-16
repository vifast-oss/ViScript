// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Bảng ngữ nghĩa dùng chung** (ST-20, VD-54 #4): toán tử, 11 tên dựng sẵn, bộ phương thức lõi.
//!
//! `vis-interp` và `vis-vm` **gọi** các hàm ở đây — **không** chép ngữ nghĩa. Hàm nào cần tác dụng
//! phụ thì nhận [`Host`] (ghi `stdout`, gọi closure cho `map/filter/each`).
//!
//! Tập phương thức đã khoá (tối thiểu để chạy VS0): `list`: `len get first last push map filter each
//! sum join`; `str`: `len upper lower split chars contains`; `map`: `len get has keys values`. Ngoài
//! tập này ⇒ **`VS0501` "chưa hỗ trợ ở VS0"** (không panic).

use vis_syntax::Span;

use crate::codes::RT;

pub(crate) use vis_core::host::DbHost;

mod goi;
mod host;
mod method;
mod stream_pull;
mod toan_tu;

pub use method::*;

/// **ST-311d (VD-286)** — 6 tệp phẳng `builtin_*.rs` gom về `builtin/` (giữ đăng ký/API).
pub mod assert;
pub mod list;
pub(crate) mod ls;
pub mod panic;
pub(crate) mod sig;
pub(crate) mod task;
pub(crate) mod value;
pub(crate) use method::{overflow, pct_moi, pct_nhan_f64};

pub(crate) use self::ls::{chuoi_quyen, thoi_gian_utc};

pub use self::goi::call;
pub use self::host::Host;
pub use self::toan_tu::{bin, un};

use vis_core::trap::{Abort, Trap};
use vis_core::value::Value;

/// Lỗi runtime kèm `span` (cùng cấu trúc với `Interp::trap`).
pub(crate) fn trap(code: &'static vis_diag::Code, msg: impl Into<String>, span: Span) -> Abort {
    Abort::Trap(Trap::new(code, msg, span))
}

/// **ST-1247** — trap arity kèm `MsgId::Arity` dùng chung cho builtin/method (câu Vi giữ nguyên).
pub(crate) fn trap_arity(
    ten: &str,
    want: &str,
    got: usize,
    msg: impl Into<String>,
    span: Span,
) -> Abort {
    Abort::Trap(Trap::new(RT, msg, span).dich(
        vis_diag::MsgId::Arity,
        [ten.to_string(), want.to_string(), got.to_string()],
    ))
}

/// **ST-1247** — trap sai kiểu kèm `MsgId::ArgTypeMismatch` dùng chung.
#[allow(clippy::too_many_arguments)]
pub(crate) fn trap_argtype(
    ten: &str,
    pos: usize,
    want: &str,
    shown: String,
    msg: impl Into<String>,
    span: Span,
) -> Abort {
    Abort::Trap(Trap::new(RT, msg, span).dich(
        vis_diag::MsgId::ArgTypeMismatch,
        [ten.to_string(), pos.to_string(), want.to_string(), shown],
    ))
}

/// **ST-955** — trap kèm `MsgId` + args cho bản địa hoá.
pub(crate) fn trap_dich(
    code: &'static vis_diag::Code,
    msg: impl Into<String>,
    span: Span,
    id: vis_diag::MsgId,
    args: impl IntoIterator<Item = String>,
) -> Abort {
    Abort::Trap(Trap::new(code, msg, span).dich(id, args))
}

/// **VD-267** — bảng chữ ký tách sang `builtin/sig.rs` (R1); giữ nguyên đường dẫn công khai
/// `crate::builtin::{SIGS, sig, builtin_name, BuiltinSig}`.
pub use self::sig::{builtin_name, sig, BuiltinSig, SIGS};

/// **ST-53**: lõi **so sánh khoá dùng chung** cho shell `sort_by` và `std.list.sort_by`.
/// Khoá tính **một lần**/phần tử; sắp xếp **ổn định**; `desc` chỉ đảo comparator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KieuKhoa {
    /// `std.list.sort_by` **ST-56**: `int` **hoặc** `str`, nhưng **một** kiểu trong cả lần gọi
    /// (trộn ⇒ `VS0501` nêu **cả hai** kiểu thật). Cùng comparator `cmp_value` với shell ⇒ thứ tự
    /// chuỗi **nhất quán** shell `sort_by` (byte UTF-8).
    ChiIntStrFloat,
    /// Shell `sort_by`: `int/float/size/duration/percent/str` (bool/không so được ⇒ lỗi).
    Moi,
}

/// **ST-428d** — khoá đã tách theo kiểu để sort không cần `Value` cho từng phần tử.
/// `ChiIntStrFloat` không cho trộn kiểu, nên `Int`/`Str`/`Float` là ba vector chuyên biệt; `Moi`
/// (shell `sort_by`) vẫn giữ `Value` để bảo toàn mọi kiểu so sánh được.
enum KhoaVec {
    Int(Vec<(i64, usize)>),
    Str(Vec<(String, usize)>),
    Float(Vec<(f64, usize)>),
    Khac(Vec<(Value, usize)>),
}

pub(crate) fn sap_xep_theo_khoa(
    host: &mut dyn Host,
    xs: &[Value],
    f: &Value,
    desc: bool,
    kieu: KieuKhoa,
    ten: &str,
    span: Span,
) -> vis_core::trap::R<Value> {
    let so_phan = xs.len();
    let mut cap: Option<KhoaVec> = None;
    for (i, x) in xs.iter().enumerate() {
        let k = host.call_1(f, x.clone(), span)?;
        match kieu {
            KieuKhoa::ChiIntStrFloat => match k {
                Value::Int(n) => {
                    if cap.is_none() {
                        cap = Some(KhoaVec::Int(Vec::with_capacity(so_phan)));
                    }
                    match cap.as_mut().expect("vừa khởi tạo") {
                        KhoaVec::Int(v) => v.push((n, i)),
                        KhoaVec::Str(_) => {
                            return Err(trap(
                                RT,
                                format!(
                                    "`{ten}`: khoá trộn kiểu trong một lần gọi (`str` và `int`)"
                                ),
                                span,
                            ))
                        }
                        KhoaVec::Float(_) => {
                            return Err(trap(
                                RT,
                                format!(
                                    "`{ten}`: khoá trộn kiểu trong một lần gọi (`int` và `float`)"
                                ),
                                span,
                            ))
                        }
                        KhoaVec::Khac(_) => unreachable!("ChiIntStrFloat không tạo KhoaVec::Khac"),
                    }
                }
                Value::Str(s) => {
                    if cap.is_none() {
                        cap = Some(KhoaVec::Str(Vec::with_capacity(so_phan)));
                    }
                    match cap.as_mut().expect("vừa khởi tạo") {
                        KhoaVec::Str(v) => v.push((s, i)),
                        KhoaVec::Int(_) => {
                            return Err(trap(
                                RT,
                                format!(
                                    "`{ten}`: khoá trộn kiểu trong một lần gọi (`int` và `str`)"
                                ),
                                span,
                            ))
                        }
                        KhoaVec::Float(_) => {
                            return Err(trap(
                                RT,
                                format!(
                                    "`{ten}`: khoá trộn kiểu trong một lần gọi (`float` và `str`)"
                                ),
                                span,
                            ))
                        }
                        KhoaVec::Khac(_) => unreachable!("ChiIntStrFloat không tạo KhoaVec::Khac"),
                    }
                }
                Value::Float(f) => {
                    if f.is_nan() {
                        return Err(trap(
                            RT,
                            format!("`{ten}`: khoá float không so được (NaN)"),
                            span,
                        ));
                    }
                    if cap.is_none() {
                        cap = Some(KhoaVec::Float(Vec::with_capacity(so_phan)));
                    }
                    match cap.as_mut().expect("vừa khởi tạo") {
                        KhoaVec::Float(v) => v.push((f, i)),
                        KhoaVec::Int(_) => {
                            return Err(trap(
                                RT,
                                format!(
                                    "`{ten}`: khoá trộn kiểu trong một lần gọi (`int` và `float`)"
                                ),
                                span,
                            ))
                        }
                        _ => {
                            return Err(trap(
                                RT,
                                format!(
                                    "`{ten}`: khoá trộn kiểu trong một lần gọi (`float` và `str`)"
                                ),
                                span,
                            ))
                        }
                    }
                }
                other => {
                    return Err(trap(
                        RT,
                        format!(
                            "`{ten}`: khoá phải là `int`/`float` hoặc `str`, được `{}`",
                            other.show()
                        ),
                        span,
                    ))
                }
            },
            KieuKhoa::Moi => {
                if matches!(k, Value::Bool(_)) || k.cmp_value(&k).is_none() {
                    return Err(trap(
                        RT,
                        format!("`{ten}`: khoá không so được: `{}`", k.show()),
                        span,
                    ));
                }
                if cap.is_none() {
                    cap = Some(KhoaVec::Khac(Vec::with_capacity(so_phan)));
                }
                match cap.as_mut().expect("vừa khởi tạo") {
                    KhoaVec::Khac(v) => v.push((k, i)),
                    _ => unreachable!("Moi không tạo KhoaVec::Int/Str"),
                }
            }
        }
    }
    let out = match cap {
        None => Vec::new(),
        Some(KhoaVec::Int(mut v)) => {
            v.sort_by(|a, b| {
                let o = a.0.cmp(&b.0);
                if desc {
                    o.reverse()
                } else {
                    o
                }
            });
            v.into_iter().map(|(_, i)| xs[i].clone()).collect()
        }
        Some(KhoaVec::Str(mut v)) => {
            v.sort_by(|a, b| {
                let o = a.0.cmp(&b.0);
                if desc {
                    o.reverse()
                } else {
                    o
                }
            });
            v.into_iter().map(|(_, i)| xs[i].clone()).collect()
        }
        Some(KhoaVec::Float(mut v)) => {
            v.sort_by(|a, b| {
                let o = a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal);
                if desc {
                    o.reverse()
                } else {
                    o
                }
            });
            v.into_iter().map(|(_, i)| xs[i].clone()).collect()
        }
        Some(KhoaVec::Khac(mut v)) => {
            v.sort_by(|a, b| {
                // **ST-420b (VD-503)**: khoá `int` (nhánh nóng của `sort_records`/`map_lookup`) so
                // trực tiếp, bỏ khớp `Value` + `cmp_value` tổng quát cho mỗi phép so; nhánh còn
                // lại giữ nguyên ngữ nghĩa (`cmp_value`, không so được ⇒ Equal như cũ).
                let o = match (&a.0, &b.0) {
                    (Value::Int(x), Value::Int(y)) => x.cmp(y),
                    _ => a.0.cmp_value(&b.0).unwrap_or(std::cmp::Ordering::Equal),
                };
                if desc {
                    o.reverse()
                } else {
                    o
                }
            });
            v.into_iter().map(|(_, i)| xs[i].clone()).collect()
        }
    };
    Ok(Value::list(out))
}
