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
                    cur: std::rc::Rc::new(Vec::new()),
                    idx: 0,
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
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct HostGia {
        out: String,
        sched: RefCell<crate::rt::Scheduler>,
        calls: usize,
    }

    impl HostGia {
        fn new() -> Self {
            Self {
                out: String::new(),
                sched: RefCell::new(crate::rt::Scheduler::new()),
                calls: 0,
            }
        }
    }

    impl Host for HostGia {
        fn out(&mut self) -> &mut String {
            &mut self.out
        }

        fn call(&mut self, f: &Value, args: Vec<Value>, span: Span) -> vis_core::trap::R<Value> {
            self.calls += 1;
            let ten = match f {
                Value::Builtin(t) => *t,
                other => {
                    return Err(trap(
                        RT,
                        format!("test host không gọi được `{}`", other.show()),
                        span,
                    ))
                }
            };
            let arg = |i: usize| -> vis_core::trap::R<Value> {
                args.get(i)
                    .cloned()
                    .ok_or_else(|| trap(RT, format!("`{ten}` thiếu đối số {i}"), span))
            };
            match ten {
                "double" => match arg(0)? {
                    Value::Int(x) => Ok(Value::Int(x * 2)),
                    other => Err(trap(
                        RT,
                        format!("double cần int, được {}", other.show()),
                        span,
                    )),
                },
                "pair" => match arg(0)? {
                    Value::Int(x) => Ok(Value::list(vec![Value::Int(x), Value::Int(x * 10)])),
                    other => Err(trap(
                        RT,
                        format!("pair cần int, được {}", other.show()),
                        span,
                    )),
                },
                "bad_ret" => Ok(Value::Int(99)),
                "int_to_str" => match arg(0)? {
                    Value::Int(x) => Ok(Value::Str(x.to_string())),
                    other => Err(trap(
                        RT,
                        format!("int_to_str cần int, được {}", other.show()),
                        span,
                    )),
                },
                "empty" => Ok(Value::list(vec![])),
                "even" => match arg(0)? {
                    Value::Int(x) => Ok(Value::Bool(x % 2 == 0)),
                    other => Err(trap(
                        RT,
                        format!("even cần int, được {}", other.show()),
                        span,
                    )),
                },
                "lt3" => match arg(0)? {
                    Value::Int(x) => Ok(Value::Bool(x < 3)),
                    other => Err(trap(
                        RT,
                        format!("lt3 cần int, được {}", other.show()),
                        span,
                    )),
                },
                "add" => match (arg(0)?, arg(1)?) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                    (a, b) => Err(trap(
                        RT,
                        format!("add cần int,int, được {},{}", a.show(), b.show()),
                        span,
                    )),
                },
                "str_acc" => match (arg(0)?, arg(1)?) {
                    (Value::Str(s), Value::Int(x)) => Ok(Value::Str(format!("{s}{x}"))),
                    (a, b) => Err(trap(
                        RT,
                        format!("str_acc cần str,int, được {},{}", a.show(), b.show()),
                        span,
                    )),
                },
                _ => Err(trap(RT, format!("test host không có hàm `{ten}`"), span)),
            }
        }

        fn sched(&self) -> &RefCell<crate::rt::Scheduler> {
            &self.sched
        }

        fn goi_than(&mut self, _: u32, _: Vec<Value>, span: Span) -> vis_core::trap::R<Value> {
            Err(trap(RT, "goi_than không hỗ trợ trong test", span))
        }

        fn spawn_task(
            &mut self,
            _: u32,
            _: Vec<Value>,
            _: String,
            span: Span,
        ) -> vis_core::trap::R<Value> {
            Err(trap(RT, "spawn_task không hỗ trợ trong test", span))
        }

        fn await_task(
            &mut self,
            _: &std::rc::Rc<crate::rt::Task>,
            span: Span,
        ) -> vis_core::trap::R<Value> {
            Err(trap(RT, "await_task không hỗ trợ trong test", span))
        }

        fn join_tasks(&mut self) -> vis_core::trap::R<()> {
            Ok(())
        }
    }

    fn sp() -> Span {
        Span::new(0, 0)
    }

    fn nguon(xs: Vec<i64>) -> Value {
        let l = Value::list(xs.into_iter().map(Value::Int).collect());
        stream_from_value(l, sp()).expect("tạo stream từ list")
    }

    fn goi(h: &mut HostGia, s: Value, ten: &str, args: Vec<Value>) -> vis_core::trap::R<Value> {
        match s {
            Value::Stream(rc) => stream_method(h, rc, ten, args, sp()),
            other => panic!("không phải stream: {}", other.show()),
        }
    }

    fn builtin(t: &'static str) -> Value {
        Value::Builtin(t)
    }

    fn trap_msg(r: vis_core::trap::R<Value>) -> (String, String) {
        match r {
            Err(vis_core::trap::Abort::Trap(t)) => (t.code.short.to_string(), t.msg),
            other => panic!("mong trap, được {other:?}"),
        }
    }

    #[test]
    fn flat_map_luoi_va_noi_dung() {
        let mut h = HostGia::new();
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3]),
            "flat_map",
            vec![builtin("pair")],
        )
        .expect("flat_map");
        let s = goi(&mut h, s, "take", vec![Value::Int(4)]).expect("take");
        let out = goi(&mut h, s, "collect", vec![]).expect("collect");
        assert_eq!(out.show(), "[1, 10, 2, 20]");
        // take(4) cắt sau 2 phần tử vào: callback chỉ gọi 2 lần (không kéo phần tử 3).
        assert_eq!(h.calls, 2);

        let rong = goi(
            &mut h,
            nguon(vec![1, 2]),
            "flat_map",
            vec![builtin("empty")],
        )
        .expect("flat_map rỗng");
        assert_eq!(
            goi(&mut h, rong, "collect", vec![])
                .expect("collect")
                .show(),
            "[]"
        );
        let bad =
            goi(&mut h, nguon(vec![1]), "flat_map", vec![builtin("bad_ret")]).expect("dựng stream");
        let bad = goi(&mut h, bad, "collect", vec![]);
        let (ma, msg) = trap_msg(bad);
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("`flat_map` cần hàm trả `list`"), "{msg}");
    }

    #[test]
    fn take_while_drop_while_va_thu_tu() {
        let mut h = HostGia::new();
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3, 4]),
            "take_while",
            vec![builtin("lt3")],
        )
        .expect("take_while");
        let out = goi(&mut h, s, "collect", vec![]).expect("collect");
        assert_eq!(out.show(), "[1, 2]");
        // predicate gọi 1,2,3 rồi dừng; phần tử 4 không bị kéo.
        assert_eq!(h.calls, 3);

        h.calls = 0;
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3, 4]),
            "drop_while",
            vec![builtin("lt3")],
        )
        .expect("drop_while");
        let out = goi(&mut h, s, "collect", vec![]).expect("collect");
        assert_eq!(out.show(), "[3, 4]");
        // predicate gọi 1,2,3 (false) rồi tắt; 4 không gọi predicate.
        assert_eq!(h.calls, 3);

        let s = goi(&mut h, nguon(vec![]), "drop_while", vec![builtin("lt3")]).expect("rong");
        assert_eq!(
            goi(&mut h, s, "collect", vec![]).expect("collect").show(),
            "[]"
        );
    }

    #[test]
    fn enumerate_chain_zip_parity_noi_bo() {
        let mut h = HostGia::new();
        let s = goi(&mut h, nguon(vec![10, 20, 30]), "enumerate", vec![]).expect("enum");
        let out = goi(&mut h, s, "collect", vec![]).expect("collect");
        assert_eq!(out.show(), "[[0, 10], [1, 20], [2, 30]]");

        // enumerate sau filter: chỉ số đếm trên phần tử đã lọt.
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3, 4]),
            "filter",
            vec![builtin("even")],
        )
        .expect("filter");
        let s = goi(&mut h, s, "enumerate", vec![]).expect("enum");
        let out = goi(&mut h, s, "collect", vec![]).expect("collect");
        assert_eq!(out.show(), "[[0, 2], [1, 4]]");

        let list = Value::list(vec![Value::Int(3), Value::Int(4)]);
        let s = goi(&mut h, nguon(vec![1, 2]), "chain", vec![list]).expect("chain-list");
        assert_eq!(
            goi(&mut h, s, "collect", vec![]).expect("collect").show(),
            "[1, 2, 3, 4]"
        );

        let other = nguon(vec![3, 4]);
        let s = goi(&mut h, nguon(vec![1, 2]), "chain", vec![other]).expect("chain-stream");
        assert_eq!(
            goi(&mut h, s, "collect", vec![]).expect("collect").show(),
            "[1, 2, 3, 4]"
        );

        // chain từ stream đã take(0) vẫn phát tiếp other.
        let s = goi(&mut h, nguon(vec![1, 2]), "take", vec![Value::Int(0)]).expect("take0");
        let s = goi(&mut h, s, "chain", vec![Value::list(vec![Value::Int(9)])])
            .expect("chain-after-take0");
        assert_eq!(
            goi(&mut h, s, "collect", vec![]).expect("collect").show(),
            "[9]"
        );

        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3]),
            "zip",
            vec![nguon(vec![10, 20])],
        )
        .expect("zip");
        assert_eq!(
            goi(&mut h, s, "collect", vec![]).expect("collect").show(),
            "[[1, 10], [2, 20]]"
        );

        // zip lười: take(2) cắt trước khi chạm phần tử thứ 3 của map.
        let s = goi(&mut h, nguon(vec![1, 2, 3]), "map", vec![builtin("double")]).expect("map");
        let s = goi(&mut h, s, "zip", vec![nguon(vec![7, 8])]).expect("zip");
        let s = goi(&mut h, s, "take", vec![Value::Int(2)]).expect("take");
        h.calls = 0;
        assert_eq!(
            goi(&mut h, s, "collect", vec![]).expect("collect").show(),
            "[[2, 7], [4, 8]]"
        );
        assert_eq!(h.calls, 2);

        // chain/zip từ chối đối số không phải stream/list.
        let (ma, msg) = trap_msg(goi(&mut h, nguon(vec![1]), "chain", vec![Value::Int(3)]));
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("stream` hoặc `list`"), "{msg}");
    }

    #[test]
    fn tieu_thu_fold_any_all_find_last_nth() {
        let mut h = HostGia::new();
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3, 4]),
            "fold",
            vec![Value::Int(0), builtin("add")],
        )
        .expect("fold");
        assert_eq!(s.show(), "10");
        assert_eq!(h.calls, 4);

        // fold rỗng: trả init, không gọi callback.
        h.calls = 0;
        let s = goi(
            &mut h,
            nguon(vec![]),
            "fold",
            vec![Value::Int(42), builtin("add")],
        )
        .expect("fold-rỗng");
        assert_eq!(s.show(), "42");
        assert_eq!(h.calls, 0);

        // U khác T: init str + phần tử int.
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3]),
            "fold",
            vec![Value::Str(String::new()), builtin("str_acc")],
        )
        .expect("fold-str");
        assert_eq!(s.show(), "123");

        // fold trả khác kiểu init ⇒ trap như list.reduce.
        let r = goi(
            &mut h,
            nguon(vec![1]),
            "fold",
            vec![Value::Int(0), builtin("int_to_str")],
        );
        let (ma, msg) = trap_msg(r);
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("cùng kiểu với `init`"), "{msg}");

        h.calls = 0;
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3, 4]),
            "any",
            vec![builtin("even")],
        )
        .expect("any");
        assert_eq!(s.show(), "true");
        assert_eq!(h.calls, 2);

        h.calls = 0;
        let s = goi(&mut h, nguon(vec![1, 2, 3]), "all", vec![builtin("even")]).expect("all");
        assert_eq!(s.show(), "false");
        assert_eq!(h.calls, 1);

        h.calls = 0;
        let s = goi(
            &mut h,
            nguon(vec![1, 2, 3, 4]),
            "find",
            vec![builtin("even")],
        )
        .expect("find");
        assert_eq!(s.show(), "Some(2)");
        assert_eq!(h.calls, 2);

        assert_eq!(
            goi(&mut h, nguon(vec![]), "any", vec![builtin("even")])
                .expect("any-rỗng")
                .show(),
            "false"
        );
        assert_eq!(
            goi(&mut h, nguon(vec![]), "all", vec![builtin("even")])
                .expect("all-rỗng")
                .show(),
            "true"
        );
        assert_eq!(
            goi(&mut h, nguon(vec![]), "find", vec![builtin("even")])
                .expect("find-rỗng")
                .show(),
            "None"
        );

        assert_eq!(
            goi(&mut h, nguon(vec![5, 6, 7]), "last", vec![])
                .expect("last")
                .show(),
            "Some(7)"
        );
        assert_eq!(
            goi(&mut h, nguon(vec![]), "last", vec![])
                .expect("last-rỗng")
                .show(),
            "None"
        );
        assert_eq!(
            goi(&mut h, nguon(vec![5, 6, 7]), "nth", vec![Value::Int(1)])
                .expect("nth")
                .show(),
            "Some(6)"
        );
        assert_eq!(
            goi(&mut h, nguon(vec![5, 6, 7]), "nth", vec![Value::Int(9)])
                .expect("nth-miss")
                .show(),
            "None"
        );
        assert_eq!(
            goi(&mut h, nguon(vec![5, 6, 7]), "nth", vec![Value::Int(-1)])
                .expect("nth-âm")
                .show(),
            "None"
        );
        let (ma, msg) = trap_msg(goi(
            &mut h,
            nguon(vec![1]),
            "nth",
            vec![Value::Str("x".into())],
        ));
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("`nth` cần `int`"), "{msg}");
    }

    #[test]
    fn arity_va_loi_reentry_giu_trap_ro() {
        let mut h = HostGia::new();
        let s = nguon(vec![1]);
        let (ma, msg) = trap_msg(goi(&mut h, s.clone(), "enumerate", vec![Value::Int(1)]));
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("`enumerate` nhận 0 đối số"), "{msg}");

        let (ma, msg) = trap_msg(goi(&mut h, s.clone(), "fold", vec![Value::Int(0)]));
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("`fold` nhận 2 đối số"), "{msg}");

        // Đang tiêu thụ stream (giữ borrow_mut) mà gọi lại phương thức ⇒ StreamReentry, không panic.
        if let Value::Stream(rc) = &s {
            let _giu = rc.borrow_mut();
            let (ma, msg) = trap_msg(stream_method(
                &mut h,
                rc.clone(),
                "map",
                vec![builtin("double")],
                sp(),
            ));
            assert_eq!(ma, "VS0501");
            assert!(msg.contains("tiêu thụ lồng nhau"), "{msg}");
        }
    }
}
