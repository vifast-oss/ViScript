// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1247** — phương thức `stream` lõi, tách khỏi `method.rs` (R1-mềm, khuôn `opt.rs`).
//!
//! **ST-1386 (0.13-3b/ADR-036)** — thêm adapter lười `flat_map`/`take_while`/`drop_while`/
//! `enumerate`/`chain`/`zip` và bộ tiêu thụ `fold`/`any`/`all`/`find`/`last`/`nth`, giữ
//! semantics kéo lười qua `StreamOp` (xem `builtin/stream_pull.rs`).

use super::*;
use vis_core::value::{StreamOp, StreamSrc, VisStream};

fn sao_stream(
    s: &std::rc::Rc<std::cell::RefCell<VisStream>>,
    span: Span,
) -> vis_core::trap::R<VisStream> {
    s.try_borrow().map(|st| st.clone()).map_err(|_| {
        trap_dich(
            RT,
            "stream đang được tiêu thụ lồng nhau",
            span,
            vis_diag::MsgId::StreamReentry,
            std::iter::empty::<String>(),
        )
    })
}

fn stream_tu_gia_tri(name: &str, v: &Value, span: Span) -> vis_core::trap::R<VisStream> {
    match v {
        Value::Stream(rc) => rc.try_borrow().map(|st| st.clone()).map_err(|_| {
            trap_dich(
                RT,
                "stream đang được tiêu thụ lồng nhau",
                span,
                vis_diag::MsgId::StreamReentry,
                std::iter::empty::<String>(),
            )
        }),
        Value::List(items) => Ok(VisStream {
            src: StreamSrc::List {
                items: items.clone(),
                idx: 0,
            },
            ops: Vec::new(),
            done: false,
        }),
        other => Err(trap_argtype(
            name,
            1,
            "stream/list",
            other.show(),
            format!("`{name}` cần `stream` hoặc `list`, được `{}`", other.show()),
            span,
        )),
    }
}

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
            let mut st = sao_stream(&s, span)?;
            let f = args[0].clone();
            st.ops.push(match name {
                "map" => StreamOp::Map(f),
                "filter_map" => StreamOp::FilterMap(f),
                _ => StreamOp::Filter(f),
            });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "flat_map" | "take_while" | "drop_while" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    name,
                    "1",
                    args.len(),
                    format!("`{name}` nhận 1 đối số"),
                    span,
                ));
            }
            let f = args[0].clone();
            let mut st = sao_stream(&s, span)?;
            st.ops.push(match name {
                "flat_map" => StreamOp::FlatMap {
                    f,
                    cur: std::rc::Rc::new(vis_core::value::VisList::new(Vec::new())),
                    idx: 0,
                    inner: None,
                },
                "take_while" => StreamOp::TakeWhile { f, stopped: false },
                _ => StreamOp::DropWhile { f, dropping: true },
            });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "enumerate" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "enumerate",
                    "0",
                    args.len(),
                    "`enumerate` nhận 0 đối số",
                    span,
                ));
            }
            let mut st = sao_stream(&s, span)?;
            st.ops.push(StreamOp::Enumerate { next: 0 });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "chain" | "zip" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    name,
                    "1",
                    args.len(),
                    format!("`{name}` nhận 1 đối số"),
                    span,
                ));
            }
            let other = stream_tu_gia_tri(name, &args[0], span)?;
            let mut st = sao_stream(&s, span)?;
            if name == "chain" {
                // `take(0)`/nguồn đã cạn đánh dấu `done=true`; khi nối thêm `other` thì stream
                // mới vẫn còn `other` để phát nên mở lại cờ, `Chain` tự nhận biết upstream cạn.
                st.done = false;
                st.ops.push(StreamOp::Chain {
                    other: Box::new(other),
                    upstream_done: false,
                });
            } else {
                st.ops.push(StreamOp::Zip {
                    other: Box::new(other),
                    done: false,
                });
            }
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
            let mut st = sao_stream(&s, span)?;
            // **ST-421b (VD-504)** — `take(0)` đánh dấu kết thúc ngay tại lúc dựng: `stream_next`
            // khỏi phải quét `ops` tìm `Take { left: 0 }` **mỗi** phần tử (O(#ops)/phần tử).
            st.ops.push(match name {
                "take" if n == 0 => {
                    st.done = true;
                    StreamOp::Take { left: n }
                }
                "take" => StreamOp::Take { left: n },
                _ => StreamOp::Skip { left: n },
            });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "fold" => {
            if args.len() != 2 {
                return Err(trap_arity(
                    "fold",
                    "2",
                    args.len(),
                    "`fold` nhận 2 đối số",
                    span,
                ));
            }
            let mut it = args.into_iter();
            let mut acc = it.next().unwrap_or(Value::Unit);
            let f = it.next().unwrap_or(Value::Unit);
            let ten_init = ten_kieu(&acc);
            let kieu_acc = std::mem::discriminant(&acc);
            let mut st = s.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            while let Some(x) = stream_next(host, &mut st, span)? {
                let moi = host.call(&f, vec![acc, x], span)?;
                if std::mem::discriminant(&moi) != kieu_acc {
                    return Err(loi(
                        format!(
                            "`fold`: hàm gộp phải trả cùng kiểu với `init` (`{ten_init}`), được `{}`",
                            ten_kieu(&moi)
                        ),
                        span,
                    ));
                }
                acc = moi;
            }
            Ok(acc)
        }
        "any" | "all" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    name,
                    "1",
                    args.len(),
                    format!("`{name}` nhận 1 đối số"),
                    span,
                ));
            }
            let f = args[0].clone();
            let dung_moi = name == "all";
            let mut st = s.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            while let Some(x) = stream_next(host, &mut st, span)? {
                let ok = host.call_1(&f, x, span)?.truthy(span)?;
                if ok != dung_moi {
                    return Ok(Value::Bool(!dung_moi));
                }
            }
            Ok(Value::Bool(dung_moi))
        }
        "find" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "find",
                    "1",
                    args.len(),
                    "`find` nhận 1 đối số",
                    span,
                ));
            }
            let f = args[0].clone();
            let mut st = s.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            while let Some(x) = stream_next(host, &mut st, span)? {
                if host.call_1(&f, x.clone(), span)?.truthy(span)? {
                    return Ok(Value::some(x));
                }
            }
            Ok(Value::none())
        }
        "last" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "last",
                    "0",
                    args.len(),
                    "`last` nhận 0 đối số",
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
            let mut cuoi: Option<Value> = None;
            while let Some(v) = stream_next(host, &mut st, span)? {
                cuoi = Some(v);
            }
            Ok(Value::opt(cuoi))
        }
        "nth" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "nth",
                    "1",
                    args.len(),
                    "`nth` nhận 1 đối số",
                    span,
                ));
            }
            let n = match &args[0] {
                Value::Int(i) => *i,
                other => {
                    return Err(trap_argtype(
                        "nth",
                        1,
                        "int",
                        other.show(),
                        format!("`nth` cần `int`, được `{}`", other.show()),
                        span,
                    ))
                }
            };
            if n < 0 {
                return Ok(Value::none());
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
            let mut i: i64 = 0;
            while let Some(v) = stream_next(host, &mut st, span)? {
                if i == n {
                    return Ok(Value::some(v));
                }
                i += 1;
            }
            Ok(Value::none())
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
        "try_collect" | "try_for_each" => {
            // **ST-1415 (0.15-1B)**: `stream[Result[T, E]]` — `Ok` gom/gọi callback, `Err` dừng
            // sớm ngay (đánh dấu `done` để không kéo tiếp nguồn), trả `Err(payload)` nguyên vẹn.
            let la_collect = name == "try_collect";
            if la_collect && !args.is_empty() {
                return Err(trap_arity(
                    "try_collect",
                    "0",
                    args.len(),
                    "`try_collect` nhận 0 đối số",
                    span,
                ));
            }
            if !la_collect && args.len() != 1 {
                return Err(trap_arity(
                    "try_for_each",
                    "1",
                    args.len(),
                    "`try_for_each` nhận 1 đối số",
                    span,
                ));
            }
            let f = if la_collect {
                Value::Unit
            } else {
                args[0].clone()
            };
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
                let (la_ok, payload) = match &v {
                    Value::Enum(en)
                        if en.enum_name == "Result"
                            && matches!(en.variant.as_str(), "Ok" | "Err")
                            && en.args.as_slice().len() == 1 =>
                    {
                        let payload = en.args.as_slice()[0].clone();
                        (en.variant == "Ok", payload)
                    }
                    other => {
                        return Err(loi(
                            format!("`{name}`: phần tử phải `Result`, được `{}`", other.show()),
                            span,
                        ))
                    }
                };
                if !la_ok {
                    st.done = true;
                    return Ok(Value::err(payload));
                }
                if la_collect {
                    if out.len() >= MAX_LIST_ELEMS {
                        return Err(trap_dich(
                            RT,
                            format!("`try_collect`: kết quả quá lớn (> {MAX_LIST_ELEMS} phần tử)"),
                            span,
                            vis_diag::MsgId::TooManyElements,
                            ["try_collect".to_string(), MAX_LIST_ELEMS.to_string()],
                        ));
                    }
                    out.push(payload);
                } else {
                    host.call_1(&f, payload, span)?;
                }
            }
            Ok(if la_collect {
                Value::ok(Value::list(out))
            } else {
                Value::ok(Value::Unit)
            })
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

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;
