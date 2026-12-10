// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318h (VD-298)** — helper thuần của frame: dựng work khối/if, khớp pattern,
//! truy cập trường/chỉ số, tên kiểu, lấy đối số khỏi `vals`.
//!
//! Tách **nguyên văn** từ `frame.rs` (R0, 0 đổi hành vi); dùng chung qua `super::*`.

use super::*;

/// Trả work của một khối theo **thứ tự thực thi**: ResetLast rồi Exec cho mỗi câu.
/// `append_work` chạy theo đúng thứ tự phần tử trong vec (phần tử đầu chạy trước).
pub(super) fn block_works<'a>(body: &'a [HStmt]) -> Vec<Work<'a>> {
    let mut w = Vec::with_capacity(body.len() * 2);
    for s in body.iter() {
        w.push(Work::ResetLast);
        w.push(Work::Exec(s));
    }
    w
}

/// Vec work **sẵn sàng gán trực tiếp** vào `cf.work` (LIFO — đảo thứ tự thực thi).
pub(super) fn initial_work<'a>(body: &'a [HStmt]) -> Vec<Work<'a>> {
    let mut w = block_works(body);
    w.reverse();
    w
}

/// Nối `works` vào đỉnh `cf.work` sao cho chạy theo thứ tự trong `works`.
pub(super) fn append_work<'a>(cf: &mut CallFrame<'a>, mut works: Vec<Work<'a>>) {
    while let Some(w) = works.pop() {
        cf.work.push(w);
    }
}

/// Khớp pattern và ghi binding vào `env` — **một nguồn** với `Interp` (`VD-571`).
pub(super) fn bind_pat_env(pat: &HPat, v: &Value, env: &Env) -> bool {
    crate::pat::khop_pat(pat, v, env)
}

/// Truy cập trường — **một nguồn** với `Interp`/VM qua [`crate::gan::doc_truong`].
///
/// **Sóng 164 (VD-562)**: bản cũ chép tay logic nhưng thiếu nhánh đối số enum (`e.0`) và tối ưu
/// `Rc::try_unwrap` của bản chung ⇒ đường frame/async lệch non-frame/VM ở ngữ nghĩa biên.
pub(super) fn field_of(b: Value, name: &str, span: Span) -> R<Value> {
    crate::gan::doc_truong(b, name, span)
}

/// Chỉ số (mirror `Interp::index_of`).
pub(super) fn index_of(b: Value, i: Value, span: Span) -> R<Value> {
    match (b, i) {
        (Value::List(xs), Value::Int(n)) => {
            let len = xs.len() as i64;
            if n < 0 {
                return Err(Abort::Trap(Trap::new(
                    crate::interp::IDX,
                    format!("chỉ số âm `{n}` (dùng `.last()` hoặc `xs[i]?`)"),
                    span,
                )));
            }
            xs.get(n as usize).cloned().ok_or_else(|| {
                Abort::Trap(Trap::new(
                    crate::interp::IDX,
                    format!("chỉ số {n} ngoài phạm vi (độ dài {len})"),
                    span,
                ))
            })
        }
        (Value::Map(kv), k) => kv.get(&k).cloned().ok_or_else(|| {
            Abort::Trap(Trap::new(
                crate::interp::IDX,
                format!("khoá `{}` không có trong map", k.show()),
                span,
            ))
        }),
        (Value::Bytes(bs), Value::Int(n)) => {
            let len = bs.len() as i64;
            if n < 0 || n >= len {
                return Err(Abort::Trap(Trap::new(
                    crate::interp::IDX,
                    format!("chỉ số {n} ngoài phạm vi (độ dài {len})"),
                    span,
                )));
            }
            Ok(Value::Int(bs[n as usize] as i64))
        }
        (other, idx) => Err(Abort::Trap(Trap::new(
            RT,
            format!("không chỉ số được `{}` bằng `{}`", other.show(), idx.show()),
            span,
        ))),
    }
}

/// Tên kiểu record/enum từ `TypeTable` (mirror `Interp::type_name`).
pub(super) fn type_name(it: &Interp<'_>, ty: &vis_hir::Type) -> String {
    match ty {
        vis_hir::Type::Record(id) => it
            .types
            .rec(*id)
            .and_then(|r| r.name.clone())
            .unwrap_or_default(),
        vis_hir::Type::Enum(id) => it
            .types
            .enum_def(*id)
            .map(|e| e.name.clone())
            .unwrap_or_default(),
        _ => String::new(),
    }
}
/// Dựng danh sách work cho if/elif/else (dùng cho cả stmt lẫn expr).
pub(super) fn if_work<'a>(
    cond: &'a HCond,
    then: &'a [HStmt],
    elifs: &'a [(HCond, Vec<HStmt>)],
    else_: Option<&'a [HStmt]>,
    span: Span,
    stmt_mode: bool,
) -> Vec<Work<'a>> {
    let branch = |body: &'a [HStmt]| -> Vec<Work<'a>> {
        if stmt_mode {
            block_works(body)
        } else {
            vec![Work::EvalBlock(body)]
        }
    };
    let mut on_false: Vec<Work<'a>> = match else_ {
        Some(b) => branch(b),
        None => {
            if stmt_mode {
                vec![Work::ResetLast]
            } else {
                vec![Work::PushLast] // else rỗng ⇒ Unit
            }
        }
    };
    for (c, body) in elifs.iter().rev() {
        let on_true = branch(body);
        on_false = vec![Work::EvalCond {
            cond: c,
            on_true,
            on_false,
            span,
        }];
    }
    let on_true = branch(then);
    vec![Work::EvalCond {
        cond,
        on_true,
        on_false,
        span,
    }]
}

pub(super) fn args_works<'a>(
    args: &'a [HExpr],
    named: &'a [(String, HExpr)],
    span: Span,
    cont: Vec<Work<'a>>,
) -> Work<'a> {
    Work::EvalArgsCont {
        args,
        named,
        idx: 0,
        span,
        cont,
    }
}
pub(super) fn run_arm_body<'a>(frame: &mut IFrame<'a>, arm: &'a HArm, stmt_mode: bool) {
    if stmt_mode {
        append_work(frame.cur(), block_works(&arm.body));
    } else {
        frame.cur().work.push(Work::EvalBlock(&arm.body));
    }
}

pub(super) fn pop_n(frame: &mut IFrame<'_>, n: usize) -> R<Vec<Value>> {
    let mut vs = Vec::with_capacity(n);
    for _ in 0..n {
        vs.push(frame.pop_val()?);
    }
    Ok(vs)
}

/// Lấy `(pos, named)` đã eval từ `vals` theo thứ tự nguồn; `names` là tên đối số theo thứ tự.
#[allow(clippy::type_complexity)]
pub(super) fn take_call_args_names(
    frame: &mut IFrame<'_>,
    npos: usize,
    names: &[String],
) -> R<(Vec<Value>, Vec<(String, Value)>)> {
    let mut all = Vec::with_capacity(npos + names.len());
    for _ in 0..(npos + names.len()) {
        all.push(frame.pop_val()?);
    }
    all.reverse();
    let pos = all[..npos].to_vec();
    let named = all[npos..]
        .iter()
        .cloned()
        .zip(names.iter().cloned())
        .map(|(v, n)| (n, v))
        .collect();
    Ok((pos, named))
}

pub(super) fn underflow() -> Abort {
    Abort::Trap(Trap::new(
        RT,
        "frame test: ngăn xếp giá trị rỗng",
        Span::new(0, 0),
    ))
}
