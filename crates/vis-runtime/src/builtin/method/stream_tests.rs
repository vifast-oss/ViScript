// SPDX-License-Identifier: MIT OR Apache-2.0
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
        Err(loi_thu("goi_than không hỗ trợ trong test", span))
    }

    fn spawn_task(
        &mut self,
        _: u32,
        _: Vec<Value>,
        _: String,
        span: Span,
    ) -> vis_core::trap::R<Value> {
        Err(loi_thu("spawn_task không hỗ trợ trong test", span))
    }

    fn await_task(
        &mut self,
        _: &std::rc::Rc<crate::rt::Task>,
        span: Span,
    ) -> vis_core::trap::R<Value> {
        Err(loi_thu("await_task không hỗ trợ trong test", span))
    }

    fn join_tasks(&mut self) -> vis_core::trap::R<()> {
        Ok(())
    }
}

fn loi_thu(msg: &str, span: Span) -> vis_core::trap::Abort {
    trap(RT, msg, span)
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
    let s =
        goi(&mut h, s, "chain", vec![Value::list(vec![Value::Int(9)])]).expect("chain-after-take0");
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

    // **ST-1409**: zip không kéo thừa phía dài khi ước lượng được (list/range): map bên dài
    // chỉ được gọi đúng số cặp, dù map ở vế trái hay vế phải.
    let s = goi(&mut h, nguon(vec![1, 2, 3]), "map", vec![builtin("double")]).expect("map");
    let s = goi(&mut h, s, "zip", vec![nguon(vec![7, 8])]).expect("zip");
    h.calls = 0;
    assert_eq!(
        goi(&mut h, s, "collect", vec![]).expect("collect").show(),
        "[[2, 7], [4, 8]]"
    );
    assert_eq!(h.calls, 2, "zip không kéo thừa map bên trái dài");

    let phai = goi(&mut h, nguon(vec![1, 2, 3]), "map", vec![builtin("double")]).expect("map");
    let s = goi(&mut h, nguon(vec![7, 8]), "zip", vec![phai]).expect("zip");
    h.calls = 0;
    assert_eq!(
        goi(&mut h, s, "collect", vec![]).expect("collect").show(),
        "[[7, 2], [8, 4]]"
    );
    assert_eq!(h.calls, 2, "zip không kéo thừa map bên phải dài");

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

fn nguon_result(xs: Vec<Result<i64, &str>>) -> Value {
    let items: Vec<Value> = xs
        .into_iter()
        .map(|r| match r {
            Ok(v) => Value::ok(Value::Int(v)),
            Err(e) => Value::err(Value::Str(e.to_string())),
        })
        .collect();
    stream_from_value(Value::list(items), sp()).expect("tạo stream Result")
}

/// **ST-1415 (0.15-1B)** — `try_collect`/`try_for_each` gom/gọi `Ok`, dừng sớm ở `Err` (đánh
/// dấu `done`, không kéo tiếp), giữ payload `Err` nguyên vẹn; phần tử không phải `Result` trap.
#[test]
fn try_collect_try_for_each_dung_som() {
    let mut h = HostGia::new();
    let s = goi(
        &mut h,
        nguon_result(vec![Ok(1), Ok(2)]),
        "try_collect",
        vec![],
    )
    .expect("try_collect ok");
    assert_eq!(s.show(), "Ok([1, 2])");

    let s = nguon_result(vec![Ok(1), Ok(2), Err("boom"), Ok(3)]);
    let rc = match &s {
        Value::Stream(rc) => rc.clone(),
        _ => panic!("stream"),
    };
    let out = goi(&mut h, s, "try_collect", vec![]).expect("try_collect err");
    assert_eq!(out.show(), "Err(boom)");
    assert!(
        rc.borrow().done,
        "Err phải đánh dấu stream done (không kéo tiếp)"
    );
    assert_eq!(
        goi(&mut h, Value::Stream(rc), "try_collect", vec![])
            .expect("đã done")
            .show(),
        "Ok([])",
        "stream đã done không kéo thêm"
    );

    h.calls = 0;
    let s = goi(
        &mut h,
        nguon_result(vec![Ok(1), Ok(2)]),
        "try_for_each",
        vec![builtin("double")],
    )
    .expect("try_for_each ok");
    assert_eq!(s.show(), "Ok(())");
    assert_eq!(h.calls, 2);

    h.calls = 0;
    let s = goi(
        &mut h,
        nguon_result(vec![Ok(1), Err("dừng"), Ok(2)]),
        "try_for_each",
        vec![builtin("double")],
    )
    .expect("try_for_each err");
    assert_eq!(s.show(), "Err(dừng)");
    assert_eq!(h.calls, 1, "không gọi callback sau Err");

    let (ma, msg) = trap_msg(goi(&mut h, nguon(vec![1]), "try_collect", vec![]));
    assert_eq!(ma, "VS0501");
    assert!(msg.contains("phần tử phải `Result`"), "{msg}");

    let (ma, _) = trap_msg(goi(
        &mut h,
        nguon_result(vec![Ok(1)]),
        "try_collect",
        vec![Value::Int(1)],
    ));
    assert_eq!(ma, "VS0501");
    let (ma, _) = trap_msg(goi(
        &mut h,
        nguon_result(vec![Ok(1)]),
        "try_for_each",
        vec![],
    ));
    assert_eq!(ma, "VS0501");
}
