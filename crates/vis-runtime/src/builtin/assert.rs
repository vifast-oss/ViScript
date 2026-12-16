// SPDX-License-Identifier: MIT OR Apache-2.0
//! **R20a (VD-178)**: `assert cond, "thông điệp"` — tách khỏi `builtin.rs` để giữ luật R1.

use crate::builtin::trap_dich;
use crate::codes::RT;
use vis_core::trap::Abort;
use vis_core::trap::R;
use vis_core::value::Value;
use vis_syntax::Span;

/// **ST-1241** — trap arity kèm `MsgId::Arity` cho các pre-check của họ assert.
fn trap_arity(ten: &str, want: &str, got: usize, msg: impl Into<String>, span: Span) -> Abort {
    Abort::Trap(vis_core::trap::Trap::new(RT, msg, span).dich(
        vis_diag::MsgId::Arity,
        [ten.to_string(), want.to_string(), got.to_string()],
    ))
}

/// **ST-1241** — trap sai kiểu kèm `MsgId::ArgTypeMismatch`.
#[allow(clippy::too_many_arguments)]
fn trap_argtype(
    ten: &str,
    pos: usize,
    want: &str,
    shown: String,
    msg: impl Into<String>,
    span: Span,
) -> Abort {
    Abort::Trap(vis_core::trap::Trap::new(RT, msg, span).dich(
        vis_diag::MsgId::ArgTypeMismatch,
        [ten.to_string(), pos.to_string(), want.to_string(), shown],
    ))
}

/// `assert cond[, "thông điệp"]` — 1 hoặc 2 đối số; sai ⇒ trap `VS0501`.
pub fn assert_builtin(args: &[Value], span: Span) -> R<Value> {
    if args.is_empty() || args.len() > 2 {
        return Err(trap_arity(
            "assert",
            "1 or 2",
            args.len(),
            "`assert` cần 1 hoặc 2 đối số",
            span,
        ));
    }
    let (msg, chi_tiet) = match args.get(1) {
        Some(Value::Str(m)) => (format!("assert thất bại: {m}"), m.clone()),
        Some(v) => {
            return Err(trap_argtype(
                "assert",
                2,
                "str",
                v.show(),
                format!("`assert` thông điệp phải là `str`, được `{}`", v.show()),
                span,
            ))
        }
        None => ("assert thất bại".to_string(), String::new()),
    };
    match &args[0] {
        Value::Bool(true) => Ok(Value::Unit),
        Value::Bool(false) => Err(trap_dich(
            RT,
            &msg,
            span,
            vis_diag::MsgId::AssertFailed,
            ["assert".to_string(), chi_tiet, String::new()],
        )),
        v => Err(trap_argtype(
            "assert",
            1,
            "bool",
            v.show(),
            format!("`assert` cần `bool`, được `{}`", v.show()),
            span,
        )),
    }
}

/// **ST-878 (VD-904)** — diff cấu trúc cho `assert_eq`/`assert_ne`: đường dẫn tới chỗ lệch đầu
/// tiên (tối đa 8 mục), dùng chung `eq_value` để nhất quán với `==`.
/// **ST-1234 (Slice B bước 1)**: sinh bản ghi có cấu trúc [`DiffEntry`]; câu tiếng Việt dựng
/// qua [`DiffEntry::vi_line`] tái tạo **nguyên văn** các dòng legacy (khoá ở `st878`).
#[derive(Debug, Clone, PartialEq, Eq)]
enum DiffEntry {
    LenMismatch {
        path: String,
        left_len: usize,
        right_len: usize,
    },
    OnlyLeft {
        path: String,
        shown: String,
    },
    OnlyRight {
        path: String,
        shown: String,
    },
    MissingRight {
        path: String,
        shown: String,
    },
    MissingLeft {
        path: String,
        shown: String,
    },
    BytesDiffer {
        path: String,
        pos: usize,
        left: String,
        right: String,
    },
    ValueMismatch {
        path: String,
        left: String,
        right: String,
    },
}

impl DiffEntry {
    fn vi_line(&self) -> String {
        match self {
            DiffEntry::LenMismatch {
                path,
                left_len,
                right_len,
            } => format!("  tại {path}: độ dài trái {left_len} ≠ phải {right_len}"),
            DiffEntry::OnlyLeft { path, shown } => {
                format!("  tại {path}: chỉ có ở trái = {shown}")
            }
            DiffEntry::OnlyRight { path, shown } => {
                format!("  tại {path}: chỉ có ở phải = {shown}")
            }
            DiffEntry::MissingRight { path, shown } => {
                format!("  tại {path}: thiếu ở phải (trái = {shown})")
            }
            DiffEntry::MissingLeft { path, shown } => {
                format!("  tại {path}: thiếu ở trái (phải = {shown})")
            }
            DiffEntry::BytesDiffer {
                path,
                pos,
                left,
                right,
            } => {
                format!("  tại {path}: bytes khác từ vị trí {pos} (trái = {left}, phải = {right})")
            }
            DiffEntry::ValueMismatch { path, left, right } => {
                format!("  tại {path}: trái = {left}, phải = {right}")
            }
        }
    }
}

fn diff_gt(a: &Value, b: &Value, path: &str, out: &mut Vec<DiffEntry>, truncated: &mut bool) {
    const MAX_DIFF: usize = 8;
    if *truncated || a.eq_value(b) {
        return;
    }
    if out.len() >= MAX_DIFF {
        *truncated = true;
        return;
    }
    match (a, b) {
        (Value::List(xs), Value::List(ys)) => {
            if xs.len() != ys.len() {
                out.push(DiffEntry::LenMismatch {
                    path: path.to_string(),
                    left_len: xs.len(),
                    right_len: ys.len(),
                });
            }
            let n = xs.len().max(ys.len());
            for i in 0..n {
                if *truncated || out.len() >= MAX_DIFF {
                    *truncated = true;
                    break;
                }
                let p = format!("{path}[{i}]");
                match (xs.get(i), ys.get(i)) {
                    (Some(x), Some(y)) => diff_gt(x, y, &p, out, truncated),
                    (Some(x), None) => out.push(DiffEntry::OnlyLeft {
                        path: p,
                        shown: x.show(),
                    }),
                    (None, Some(y)) => out.push(DiffEntry::OnlyRight {
                        path: p,
                        shown: y.show(),
                    }),
                    _ => {}
                }
            }
        }
        (Value::Map(xs), Value::Map(ys)) => {
            // Khoá gộp theo `eq_value` (không chỉ `show()`): hai khoá khác kiểu có thể
            // cùng chuỗi `show` nhưng vẫn là hai mục riêng; sắp theo `show` rồi thứ tự gốc.
            let mut keys: Vec<Value> = Vec::new();
            for (k, _) in xs.iter().chain(ys.iter()) {
                if !keys.iter().any(|c| c.eq_value(k)) {
                    keys.push(k.clone());
                }
            }
            keys.sort_by_key(|a| a.show());
            for k in keys {
                if *truncated || out.len() >= MAX_DIFF {
                    *truncated = true;
                    break;
                }
                let shown = k.show();
                let p = format!("{path}[\"{shown}\"]");
                match (xs.get(&k), ys.get(&k)) {
                    (Some(x), Some(y)) => diff_gt(x, y, &p, out, truncated),
                    (Some(x), None) => out.push(DiffEntry::MissingRight {
                        path: p,
                        shown: x.show(),
                    }),
                    (None, Some(y)) => out.push(DiffEntry::MissingLeft {
                        path: p,
                        shown: y.show(),
                    }),
                    _ => {}
                }
            }
        }
        (Value::Record(xr), Value::Record(yr)) => {
            let mut keys: Vec<&str> = xr
                .fields
                .iter()
                .map(|(k, _)| k.as_str())
                .chain(yr.fields.iter().map(|(k, _)| k.as_str()))
                .collect();
            keys.sort_unstable();
            keys.dedup();
            for k in keys {
                if *truncated || out.len() >= MAX_DIFF {
                    *truncated = true;
                    break;
                }
                let p = format!("{path}.{k}");
                let x = xr.fields.iter().find(|(n, _)| n == k).map(|(_, v)| v);
                let y = yr.fields.iter().find(|(n, _)| n == k).map(|(_, v)| v);
                match (x, y) {
                    (Some(x), Some(y)) => diff_gt(x, y, &p, out, truncated),
                    (Some(x), None) => out.push(DiffEntry::MissingRight {
                        path: p,
                        shown: x.show(),
                    }),
                    (None, Some(y)) => out.push(DiffEntry::MissingLeft {
                        path: p,
                        shown: y.show(),
                    }),
                    _ => {}
                }
            }
        }
        (Value::Enum(xe), Value::Enum(ye))
            if xe.enum_name == ye.enum_name && xe.variant == ye.variant =>
        {
            let n = xe.args.len().max(ye.args.len());
            for i in 0..n {
                if *truncated || out.len() >= MAX_DIFF {
                    *truncated = true;
                    break;
                }
                let p = format!("{path}::{}.{i}", xe.variant);
                match (xe.args.get(i), ye.args.get(i)) {
                    (Some(x), Some(y)) => diff_gt(x, y, &p, out, truncated),
                    (Some(x), None) => out.push(DiffEntry::OnlyLeft {
                        path: p,
                        shown: x.show(),
                    }),
                    (None, Some(y)) => out.push(DiffEntry::OnlyRight {
                        path: p,
                        shown: y.show(),
                    }),
                    _ => {}
                }
            }
        }
        (Value::Bytes(x), Value::Bytes(y)) => {
            let i = x
                .iter()
                .zip(y.iter())
                .position(|(a, b)| a != b)
                .unwrap_or(x.len().min(y.len()));
            let trai = x
                .get(i)
                .map(|b| b.to_string())
                .unwrap_or_else(|| "EOF".into());
            let phai = y
                .get(i)
                .map(|b| b.to_string())
                .unwrap_or_else(|| "EOF".into());
            out.push(DiffEntry::BytesDiffer {
                path: path.to_string(),
                pos: i,
                left: trai,
                right: phai,
            });
        }
        _ => out.push(DiffEntry::ValueMismatch {
            path: path.to_string(),
            left: a.show(),
            right: b.show(),
        }),
    }
}

fn msg_tuy_chon<'a>(
    args: &'a [Value],
    i: usize,
    ten: &str,
    span: Span,
) -> Result<Option<&'a str>, vis_core::trap::Abort> {
    match args.get(i) {
        None => Ok(None),
        Some(Value::Str(s)) => Ok(Some(s.as_str())),
        Some(v) => Err(trap_argtype(
            ten,
            i + 1,
            "str",
            v.show(),
            format!("`{ten}` thông điệp phải là `str`, được `{}`", v.show()),
            span,
        )),
    }
}

fn thong_diep_diff(ten: &str, ds: &[DiffEntry], truncated: bool, msg: Option<&str>) -> String {
    let mut s = format!("{ten} thất bại");
    if let Some(m) = msg {
        s.push_str(&format!(": {m}"));
    }
    s.push_str(": trái ≠ phải");
    for d in ds {
        s.push('\n');
        s.push_str(&d.vi_line());
    }
    if truncated {
        s.push_str("\n  … (còn khác biệt khác)");
    }
    s
}

/// **ST-1234**: đóng gói phẳng args cho `MsgId::AssertDiff` (stride 5/mục, xem hợp đồng variant).
fn diff_args(
    kind: &str,
    detail: &str,
    shown: &str,
    ds: &[DiffEntry],
    truncated: bool,
) -> Vec<String> {
    let mut out: Vec<String> = vec![
        kind.to_string(),
        detail.to_string(),
        shown.to_string(),
        if truncated {
            "1".to_string()
        } else {
            "0".to_string()
        },
        ds.len().to_string(),
    ];
    for d in ds {
        let (token, left, right, extra) = match d {
            DiffEntry::LenMismatch {
                path: _,
                left_len,
                right_len,
            } => (
                "len",
                left_len.to_string(),
                right_len.to_string(),
                String::new(),
            ),
            DiffEntry::OnlyLeft { shown, .. } => {
                ("only_left", shown.clone(), String::new(), String::new())
            }
            DiffEntry::OnlyRight { shown, .. } => {
                ("only_right", String::new(), shown.clone(), String::new())
            }
            DiffEntry::MissingRight { shown, .. } => {
                ("missing_right", shown.clone(), String::new(), String::new())
            }
            DiffEntry::MissingLeft { shown, .. } => {
                ("missing_left", String::new(), shown.clone(), String::new())
            }
            DiffEntry::BytesDiffer {
                pos, left, right, ..
            } => ("bytes", left.clone(), right.clone(), pos.to_string()),
            DiffEntry::ValueMismatch { left, right, .. } => {
                ("value", left.clone(), right.clone(), String::new())
            }
        };
        let path = match d {
            DiffEntry::LenMismatch { path, .. }
            | DiffEntry::OnlyLeft { path, .. }
            | DiffEntry::OnlyRight { path, .. }
            | DiffEntry::MissingRight { path, .. }
            | DiffEntry::MissingLeft { path, .. }
            | DiffEntry::BytesDiffer { path, .. }
            | DiffEntry::ValueMismatch { path, .. } => path.clone(),
        };
        out.extend([token.to_string(), path, left, right, extra]);
    }
    out
}

/// **ST-878 (VD-904)** — `assert_eq(a, b[, msg])`: so ngữ nghĩa `eq_value`, sai ⇒ trap `VS0501`
/// kèm diff cấu trúc theo đường dẫn.
pub fn assert_eq_builtin(args: &[Value], span: Span) -> R<Value> {
    if !(2..=3).contains(&args.len()) {
        return Err(trap_arity(
            "assert_eq",
            "2 or 3",
            args.len(),
            "`assert_eq` cần 2 hoặc 3 đối số",
            span,
        ));
    }
    let msg = msg_tuy_chon(args, 2, "assert_eq", span)?;
    if args[0].eq_value(&args[1]) {
        Ok(Value::Unit)
    } else {
        let mut ds = Vec::new();
        let mut truncated = false;
        diff_gt(&args[0], &args[1], "$", &mut ds, &mut truncated);
        let vi_msg = thong_diep_diff("assert_eq", &ds, truncated, msg);
        Err(trap_dich(
            RT,
            vi_msg,
            span,
            vis_diag::MsgId::AssertDiff,
            diff_args("assert_eq", msg.unwrap_or(""), "", &ds, truncated),
        ))
    }
}

/// **ST-878 (VD-904)** — `assert_ne(a, b[, msg])`: trái `==` phải ⇒ trap `VS0501`.
pub fn assert_ne_builtin(args: &[Value], span: Span) -> R<Value> {
    if !(2..=3).contains(&args.len()) {
        return Err(trap_arity(
            "assert_ne",
            "2 or 3",
            args.len(),
            "`assert_ne` cần 2 hoặc 3 đối số",
            span,
        ));
    }
    let msg = msg_tuy_chon(args, 2, "assert_ne", span)?;
    if !args[0].eq_value(&args[1]) {
        Ok(Value::Unit)
    } else {
        let mut s = "assert_ne thất bại".to_string();
        if let Some(m) = msg {
            s.push_str(&format!(": {m}"));
        }
        s.push_str(&format!(": trái == phải = {}", args[0].show()));
        Err(trap_dich(
            RT,
            s,
            span,
            vis_diag::MsgId::AssertDiff,
            diff_args("assert_ne", msg.unwrap_or(""), &args[0].show(), &[], false),
        ))
    }
}

/// **ST-878 (VD-904)** — `assert_err(result[, msg])`: chỉ chấp nhận `Result::Err`; `Ok`/không
/// phải `Result` ⇒ trap `VS0501` nêu giá trị thật.
pub fn assert_err_builtin(args: &[Value], span: Span) -> R<Value> {
    if !(1..=2).contains(&args.len()) {
        return Err(trap_arity(
            "assert_err",
            "1 or 2",
            args.len(),
            "`assert_err` cần 1 hoặc 2 đối số",
            span,
        ));
    }
    let msg = msg_tuy_chon(args, 1, "assert_err", span)?;
    let suffix = msg.map(|m| format!(": {m}")).unwrap_or_default();
    match args[0].as_enum() {
        Some((en, var, ag)) if en == "Result" && var == "Err" && ag.len() == 1 => Ok(Value::Unit),
        Some((en, var, ag)) if en == "Result" && var == "Ok" && ag.len() == 1 => Err(trap_dich(
            RT,
            format!("assert_err thất bại{suffix}: nhận Ok({})", ag[0].show()),
            span,
            vis_diag::MsgId::AssertFailed,
            [
                "assert_err".to_string(),
                msg.unwrap_or("").to_string(),
                ag[0].show(),
            ],
        )),
        _ => Err(trap_argtype(
            "assert_err",
            1,
            "Result",
            args[0].show(),
            format!("assert_err cần Result, được {}{suffix}", args[0].show()),
            span,
        )),
    }
}
