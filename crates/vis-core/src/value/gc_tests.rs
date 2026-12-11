// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use crate::value::{Closure, Value, VisRecord};
use vis_hir::hir::HBody;

fn mk_env() -> Env {
    Rc::new(RefCell::new(HashMap::new()))
}

fn mk_closure(env: Env) -> Value {
    let c = Closure {
        name: "cl".into(),
        params: Vec::new(),
        param_depths: Vec::new(),
        body: HBody::Stmts(vec![]),
        env,
        ret_depth: 0,
        frame_body: std::cell::OnceCell::new(),
    };
    Value::Fn(Rc::new(c))
}

#[test]
fn collect_cycle_env_closure() {
    reset_for_test();
    let a = mk_env();
    let b = mk_env();
    let ca = mk_closure(Rc::clone(&b));
    let cb = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, ca);
    b.borrow_mut().insert(2, cb);
    track_env(&a);
    track_env(&b);
    drop(a);
    drop(b);
    let st = collect();
    assert_eq!(st.live_after, 0);
    assert!(st.collected >= 2);
}

#[test]
fn stress_10k_env_cycles_live_after_zero() {
    reset_for_test();
    for i in 0..10_000u32 {
        let a = mk_env();
        let b = mk_env();
        let ca = mk_closure(Rc::clone(&b));
        let cb = mk_closure(Rc::clone(&a));
        a.borrow_mut().insert(i, ca);
        b.borrow_mut().insert(i + 1, cb);
        track_env(&a);
        track_env(&b);
        // drop both -> cycle rác
    }
    let st = collect();
    assert_eq!(st.live_after, 0, "live_after phải 0, got {:?}", st);
}

#[test]
fn stress_10k_chan_cycles_live_after_zero() {
    reset_for_test();
    for i in 0..10_000u32 {
        let c1 = Rc::new(RefCell::new(Chan {
            id: i,
            cap: 1,
            buf: std::collections::VecDeque::new(),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        let c2 = Rc::new(RefCell::new(Chan {
            id: i + 10_000_000,
            cap: 1,
            buf: std::collections::VecDeque::new(),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        c1.borrow_mut().buf.push_back(Value::Chan(Rc::clone(&c2)));
        c2.borrow_mut().buf.push_back(Value::Chan(Rc::clone(&c1)));
        track_chan(&c1);
        track_chan(&c2);
        drop(c1);
        drop(c2);
    }
    let st = collect();
    assert_eq!(st.live_after, 0, "live_after phải 0, got {:?}", st);
}

#[test]
fn soundness_closure_chia_se_khong_bi_xoa_nham() {
    reset_for_test();
    // cl sống bên ngoài, env_cl của cl phải còn nguyên.
    let env_cl = mk_env();
    env_cl.borrow_mut().insert(99, Value::Int(42));
    let cl = mk_closure(Rc::clone(&env_cl));
    // Env A: chu trình chết + giữ clone của cl (shared)
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a)); // tạo chu trình A -> closure -> A
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, cl.clone()); // clone cl còn sống ngoài
    track_env(&a);
    track_env(&env_cl);
    drop(a); // A chết (chỉ còn chu trình), nhưng cl còn sống ngoài
    drop(env_cl); // bắt buộc: chỉ còn cl giữ env_cl
    let _ = collect();
    // cl.env (env_cl) vẫn phải đọc được
    match &cl {
        Value::Fn(c) => {
            let got = c.env.borrow().get(&99).cloned();
            match got {
                Some(Value::Int(42)) => {}
                other => panic!("env của closure chia sẻ bị xoá nhầm: {:?}", other),
            }
        }
        _ => panic!("không phải closure"),
    }
    drop(cl);
    collect();
}

#[test]
fn soundness_list_chan_chia_se_khong_bi_xoa_nham() {
    reset_for_test();
    let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
        id: 7,
        cap: 1,
        buf: std::collections::VecDeque::new(),
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }));
    c.borrow_mut().buf.push_back(Value::Int(123));
    let list = Value::list(vec![Value::Chan(Rc::clone(&c))]);
    // Env A chết giữ clone của list (list còn sống ngoài)
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, list.clone());
    track_env(&a);
    track_chan(&c);
    drop(a);
    drop(c); // bắt buộc: chỉ còn list giữ c
    let _ = collect();
    // đọc qua list (không giữ c cục bộ)
    match &list {
        Value::List(xs) => match xs.first() {
            Some(Value::Chan(ch)) => {
                assert_eq!(ch.borrow().buf.len(), 1, "buf của chan chia sẻ bị xoá nhầm");
                match ch.borrow().buf.front().cloned() {
                    Some(Value::Int(123)) => {}
                    other => panic!("buf giá trị sai: {:?}", other),
                }
            }
            other => panic!("shape sai: {:?}", other),
        },
        _ => panic!("không phải list"),
    }
    drop(list);
    collect();
}

#[test]
fn soundness_enum_chan_chia_se_khong_bi_xoa_nham() {
    reset_for_test();
    let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
        id: 11,
        cap: 1,
        buf: std::collections::VecDeque::new(),
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }));
    c.borrow_mut().buf.push_back(Value::Int(77));
    let some_v = Value::some(Value::Chan(Rc::clone(&c)));
    // Env A chết giữ clone của some_v (some_v còn sống ngoài)
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, some_v.clone());
    track_env(&a);
    track_chan(&c);
    drop(a);
    drop(c); // bắt buộc: chỉ còn some_v giữ c
    let _ = collect();
    // c.buf không được bị xoá
    match &some_v {
        Value::Enum(e) => {
            let inner = e.args.first().cloned();
            match inner {
                Some(Value::Chan(ch)) => {
                    assert_eq!(
                        ch.borrow().buf.len(),
                        1,
                        "buf của chan trong enum chia sẻ bị xoá nhầm"
                    );
                }
                other => panic!("shape sai: {:?}", other),
            }
        }
        _ => panic!("không phải enum"),
    }
    drop(some_v);
    collect();
}

#[test]
fn cycle_qua_enum_noi_bo_duoc_thu() {
    reset_for_test();
    // Enum(Some(chan)) nằm trong chu trình env; không còn tham chiếu ngoài => phải thu được.
    let a = mk_env();
    let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
        id: 99,
        cap: 1,
        buf: std::collections::VecDeque::new(),
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }));
    let e = Value::some(Value::Chan(Rc::clone(&c)));
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, e);
    track_env(&a);
    track_chan(&c);
    drop(a);
    drop(c);
    let st = collect();
    assert_eq!(st.live_after, 0, "chu trình qua Enum phải được thu: {st:?}");
}

#[test]
fn soundness_stream_chia_se_list_chan_khong_bi_xoa_nham() {
    reset_for_test();
    // xs (list Rc) còn sống ngoài; stream giữ xs và nằm trong chu trình chết.
    let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
        id: 77,
        cap: 1,
        buf: std::collections::VecDeque::from([Value::Int(42)]),
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }));
    let xs: Rc<Vec<Value>> = Rc::new(vec![Value::Chan(Rc::clone(&c))]);
    let st = Value::Stream(Rc::new(RefCell::new(super::super::VisStream {
        src: super::super::stream::StreamSrc::List {
            items: Rc::clone(&xs),
            idx: 0,
        },
        ops: Vec::new(),
        done: false,
    })));
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, st);
    track_env(&a);
    track_chan(&c);
    drop(a);
    drop(c); // chỉ xs (ngoài) giữ chan
    let _ = collect();
    // xs còn sống => phần tử chan phải còn nguyên.
    match &xs[0] {
        Value::Chan(ch) => {
            let got = ch.borrow().buf.front().cloned();
            match got {
                Some(Value::Int(42)) => {}
                other => panic!("chan trong list chia sẻ bị xoá nhầm: {other:?}"),
            }
        }
        other => panic!("phần tử list bị hỏng: {other:?}"),
    }
}

#[test]
fn cycle_qua_stream_map_closure_duoc_thu() {
    reset_for_test();
    // env -> stream([1]).map(closure_to_env) tạo chu trình qua op closure.
    let a = mk_env();
    let cl = mk_closure(Rc::clone(&a));
    let st = Value::Stream(Rc::new(RefCell::new(super::super::VisStream {
        src: super::super::stream::StreamSrc::List {
            items: Rc::new(vec![Value::Int(1)]),
            idx: 0,
        },
        ops: vec![super::super::stream::StreamOp::Map(cl)],
        done: false,
    })));
    a.borrow_mut().insert(1, st);
    track_env(&a);
    drop(a);
    let stt = collect();
    assert_eq!(
        stt.live_after, 0,
        "chu trình qua stream.map(closure) phải được thu: {stt:?}"
    );
}

#[test]
fn cycle_mot_env_hai_bien_cung_chan_ve_env() {
    reset_for_test();
    let a = mk_env();
    let ch = Rc::new(RefCell::new(crate::value::runtime::Chan {
        id: 9,
        cap: 1,
        buf: std::collections::VecDeque::new(),
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }));
    // chan trỏ ngược về env qua closure
    let cl = mk_closure(Rc::clone(&a));
    ch.borrow_mut().buf.push_back(cl);
    // env giữ 2 biến cùng trỏ tới 1 chan
    a.borrow_mut().insert(1, Value::Chan(Rc::clone(&ch)));
    a.borrow_mut().insert(2, Value::Chan(Rc::clone(&ch)));
    track_env(&a);
    track_chan(&ch);
    drop(a);
    drop(ch);
    let st = collect();
    assert_eq!(
        st.live_after, 0,
        "chu trình 1 env + 2 ref tới 1 chan phải thu được: {:?}",
        st
    );
}

#[test]
fn cycle_qua_record_duoc_thu() {
    reset_for_test();
    let a = mk_env();
    let cl = mk_closure(Rc::clone(&a));
    // env -> Record(closure -> env) tạo chu trình qua Value::Record
    let rec = Rc::new(VisRecord {
        name: "D".into(),
        fields: vec![("x".into(), cl)],
    });
    a.borrow_mut().insert(1, Value::Record(rec));
    track_env(&a);
    drop(a);
    let st = collect();
    assert_eq!(
        st.live_after, 0,
        "chu trình qua Record phải thu được: {:?}",
        st
    );
}

#[test]
fn soundness_record_chia_se_khong_bi_xoa_nham() {
    reset_for_test();
    let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
        id: 99,
        cap: 2,
        buf: std::collections::VecDeque::new(),
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }));
    c.borrow_mut().buf.push_back(Value::Int(123));
    let rec = Rc::new(VisRecord {
        name: "D".into(),
        fields: vec![("x".into(), Value::Chan(Rc::clone(&c)))],
    });
    // Env A chết giữ clone của rec (rec còn sống ngoài, rec giữ chan).
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, Value::Record(Rc::clone(&rec)));
    track_env(&a);
    track_chan(&c);
    drop(a);
    drop(c); // chỉ còn rec (ngoài) giữ chan
    let _st = collect();
    // env tạm đã bị thu, nhưng chan vẫn sống vì rec (ngoài) còn giữ.
    match &rec.fields[0].1 {
        Value::Chan(ch) => {
            assert_eq!(
                ch.borrow().buf.len(),
                1,
                "buf của chan trong Record bị xoá nhầm"
            );
            match ch.borrow().buf.front().cloned() {
                Some(Value::Int(123)) => {}
                other => panic!("buf giá trị sai: {:?}", other),
            }
        }
        _ => panic!("Record.x phải là Chan"),
    }
}

/// **ST-418a (VD-499)**: Bẫy 4 — StreamSrc::Set chia sẻ không được bị GC xoá nhầm.
#[test]
fn bay4_stream_set_chia_se_khong_xoa_nham() {
    reset_for_test();
    let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
        id: 78,
        cap: 1,
        buf: std::collections::VecDeque::from([Value::Int(99)]),
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }));
    let xs: Rc<crate::value::VisSet> =
        Rc::new(crate::value::VisSet::from_items(vec![Value::Chan(
            Rc::clone(&c),
        )]));
    let st = Value::Stream(Rc::new(RefCell::new(super::super::VisStream {
        src: super::super::stream::StreamSrc::Set {
            items: Rc::clone(&xs),
            idx: 0,
        },
        ops: Vec::new(),
        done: false,
    })));
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, st);
    track_env(&a);
    track_chan(&c);
    drop(a);
    drop(c); // chỉ xs (ngoài) giữ chan
    let _ = collect();
    match xs.as_slice().first() {
        Some(Value::Chan(ch)) => {
            let got = ch.borrow().buf.front().cloned();
            match got {
                Some(Value::Int(99)) => {}
                other => panic!("chan trong set chia sẻ bị xoá nhầm: {other:?}"),
            }
        }
        other => panic!("set bị hỏng: {other:?}"),
    }
}
