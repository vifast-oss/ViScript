// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1247** — phương thức `stream` lõi, tách khỏi `method.rs` (R1-mềm, khuôn `opt.rs`).

use super::*;

pub(super) fn stream_method(
    host: &mut dyn Host,
    s: std::rc::Rc<std::cell::RefCell<vis_core::value::VisStream>>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "map" | "filter_map" | "filter" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    name,
                    "1",
                    args.len(),
                    format!("`{name}` nhận 1 đối số"),
                    span,
                ));
            }
            let mut st = s
                .try_borrow()
                .map_err(|_| {
                    trap_dich(
                        RT,
                        "stream đang được tiêu thụ lồng nhau",
                        span,
                        vis_diag::MsgId::StreamReentry,
                        std::iter::empty::<String>(),
                    )
                })?
                .clone();
            let f = args[0].clone();
            st.ops.push(match name {
                "map" => vis_core::value::StreamOp::Map(f),
                "filter_map" => vis_core::value::StreamOp::FilterMap(f),
                _ => vis_core::value::StreamOp::Filter(f),
            });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "take" | "skip" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    name,
                    "1",
                    args.len(),
                    format!("`{name}` nhận 1 đối số"),
                    span,
                ));
            }
            let n = match &args[0] {
                Value::Int(i) if *i >= 0 => usize::try_from(*i).unwrap_or(usize::MAX),
                _ => {
                    return Err(trap_argtype(
                        name,
                        1,
                        "int >= 0",
                        args[0].show(),
                        format!("`{name}` cần `int >= 0`"),
                        span,
                    ))
                }
            };
            let mut st = s
                .try_borrow()
                .map_err(|_| {
                    trap_dich(
                        RT,
                        "stream đang được tiêu thụ lồng nhau",
                        span,
                        vis_diag::MsgId::StreamReentry,
                        std::iter::empty::<String>(),
                    )
                })?
                .clone();
            // **ST-421b (VD-504)** — `take(0)` đánh dấu kết thúc ngay tại lúc dựng: `stream_next`
            // khỏi phải quét `ops` tìm `Take { left: 0 }` **mỗi** phần tử (O(#ops)/phần tử).
            st.ops.push(match name {
                "take" if n == 0 => {
                    st.done = true;
                    vis_core::value::StreamOp::Take { left: n }
                }
                "take" => vis_core::value::StreamOp::Take { left: n },
                _ => vis_core::value::StreamOp::Skip { left: n },
            });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "collect" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "collect",
                    "0",
                    args.len(),
                    "`collect` nhận 0 đối số",
                    span,
                ));
            }
            let mut st = s.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            let mut out = Vec::new();
            while let Some(v) = stream_next(host, &mut st, span)? {
                if out.len() >= MAX_LIST_ELEMS {
                    return Err(trap_dich(
                        RT,
                        format!("`collect`: kết quả quá lớn (> {MAX_LIST_ELEMS} phần tử)"),
                        span,
                        vis_diag::MsgId::TooManyElements,
                        ["collect".to_string(), MAX_LIST_ELEMS.to_string()],
                    ));
                }
                out.push(v);
            }
            Ok(Value::list(out))
        }
        "count" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "count",
                    "0",
                    args.len(),
                    "`count` nhận 0 đối số",
                    span,
                ));
            }
            let mut st = s.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            let mut n: i64 = 0;
            while stream_next(host, &mut st, span)?.is_some() {
                n += 1;
                if n > MAX_LIST_ELEMS as i64 {
                    return Err(trap_dich(
                        RT,
                        format!("`count`: vượt quá {MAX_LIST_ELEMS} phần tử"),
                        span,
                        vis_diag::MsgId::TooManyElements,
                        ["count".to_string(), MAX_LIST_ELEMS.to_string()],
                    ));
                }
            }
            Ok(Value::Int(n))
        }
        "first" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "first",
                    "0",
                    args.len(),
                    "`first` nhận 0 đối số",
                    span,
                ));
            }
            let mut st = s.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            let v = stream_next(host, &mut st, span)?;
            Ok(Value::opt(v))
        }
        _ => thu_host(
            host,
            Value::Stream(s.clone()),
            name,
            args,
            span,
            format!("`stream` không có phương thức `{name}`"),
        ),
    }
}
