// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use crate::value::{Closure, Value, VisList, VisRecord};
use vis_hir::hir::HBody;

fn mk_env() -> Env {
    Rc::new(RefCell::new(super::EnvMap::default()))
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
    let xs: Rc<VisList> = Rc::new(VisList::new(vec![Value::Chan(Rc::clone(&c))]));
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
            items: Rc::new(VisList::new(vec![Value::Int(1)])),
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

/// **ST-966 Pha 1A** — oracle: bản đếm cây-con cũ (không cache) để đối chiếu.
fn dem_stream_ops_cu(
    st: &super::super::stream::VisStream,
    seen: &mut HashMap<usize, (usize, usize)>,
) {
    for op in &st.ops {
        match op {
            super::super::stream::StreamOp::Map(f)
            | super::super::stream::StreamOp::FilterMap(f)
            | super::super::stream::StreamOp::Filter(f)
            | super::super::stream::StreamOp::TakeWhile { f, .. }
            | super::super::stream::StreamOp::DropWhile { f, .. } => dem_cu(f, seen),
            super::super::stream::StreamOp::FlatMap { f, cur, .. } => {
                dem_cu(f, seen);
                let ip = Rc::as_ptr(cur) as usize;
                seen.entry(ip).or_insert((0, Rc::strong_count(cur))).0 += 1;
                for it in cur.iter() {
                    dem_cu(it, seen);
                }
            }
            super::super::stream::StreamOp::Chain { other, .. }
            | super::super::stream::StreamOp::Zip { other, .. } => {
                match &other.src {
                    super::super::stream::StreamSrc::List { items, .. } => {
                        let ip = Rc::as_ptr(items) as usize;
                        seen.entry(ip).or_insert((0, Rc::strong_count(items))).0 += 1;
                        for it in items.iter() {
                            dem_cu(it, seen);
                        }
                    }
                    super::super::stream::StreamSrc::Set { items, .. } => {
                        let ip = Rc::as_ptr(items) as usize;
                        seen.entry(ip).or_insert((0, Rc::strong_count(items))).0 += 1;
                        for it in items.iter() {
                            dem_cu(it, seen);
                        }
                    }
                    _ => {}
                }
                dem_stream_ops_cu(other, seen);
            }
            super::super::stream::StreamOp::Take { .. }
            | super::super::stream::StreamOp::Skip { .. }
            | super::super::stream::StreamOp::Enumerate { .. } => {}
        }
    }
}

fn dem_cu(v: &Value, seen: &mut HashMap<usize, (usize, usize)>) {
    match v {
        Value::Fn(c) => {
            let p = Rc::as_ptr(c) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(c)));
            e.0 += 1;
        }
        Value::Vm(c) => {
            let p = Rc::as_ptr(c) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(c)));
            e.0 += 1;
            for it in c.captured.iter() {
                dem_cu(it, seen);
            }
        }
        Value::Chan(_) => {}
        Value::List(xs) => {
            let p = Rc::as_ptr(xs) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(xs)));
            e.0 += 1;
            for it in xs.iter() {
                dem_cu(it, seen);
            }
        }
        Value::Set(xs) => {
            let p = Rc::as_ptr(xs) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(xs)));
            e.0 += 1;
            for it in xs.iter() {
                dem_cu(it, seen);
            }
        }
        Value::Map(m) => {
            let p = Rc::as_ptr(m) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(m)));
            e.0 += 1;
            for (k, vv) in m.iter() {
                dem_cu(k, seen);
                dem_cu(vv, seen);
            }
        }
        Value::Record(r) => {
            let p = Rc::as_ptr(r) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(r)));
            e.0 += 1;
            for (_, vv) in &r.fields {
                dem_cu(vv, seen);
            }
        }
        Value::Enum(e) => {
            let p = Rc::as_ptr(e) as usize;
            let en = seen.entry(p).or_insert((0, Rc::strong_count(e)));
            en.0 += 1;
            for vv in e.args.iter() {
                dem_cu(vv, seen);
            }
        }
        Value::Stream(s) => {
            let p = Rc::as_ptr(s) as usize;
            let en = seen.entry(p).or_insert((0, Rc::strong_count(s)));
            en.0 += 1;
            if let Ok(st) = s.try_borrow() {
                match &st.src {
                    super::super::stream::StreamSrc::List { items, .. } => {
                        let ip = Rc::as_ptr(items) as usize;
                        let ien = seen.entry(ip).or_insert((0, Rc::strong_count(items)));
                        ien.0 += 1;
                        for it in items.iter() {
                            dem_cu(it, seen);
                        }
                    }
                    super::super::stream::StreamSrc::Set { items, .. } => {
                        let ip = Rc::as_ptr(items) as usize;
                        let ien = seen.entry(ip).or_insert((0, Rc::strong_count(items)));
                        ien.0 += 1;
                        for it in items.iter() {
                            dem_cu(it, seen);
                        }
                    }
                    _ => {}
                }
                dem_stream_ops_cu(&st, seen);
            }
        }
        _ => {}
    }
}

fn doi_chieu_dem(goc: &[Value]) -> HashMap<usize, (usize, usize)> {
    let mut cu = HashMap::new();
    for v in goc {
        dem_cu(v, &mut cu);
    }
    let mut moi = HashMap::new();
    let mut cache = DemCache::new();
    for v in goc {
        dem_container(v, &mut moi, &mut cache);
    }
    assert_eq!(moi, cu, "Pha 1A cache lệch oracle cây-con");
    moi
}

#[test]
fn st966_pha1a_dag_list_sau_khop_oracle() {
    for do_sau in 0..=12usize {
        let mut cur = Value::Int(7);
        for _ in 0..do_sau {
            let c = cur.clone();
            cur = Value::list(vec![c.clone(), c]);
        }
        let m = doi_chieu_dem(&[cur]);
        if do_sau > 0 {
            assert!(!m.is_empty());
        }
    }
}

#[test]
fn st966_pha1a_chia_se_record_enum_map_set_khop_oracle() {
    let la: Rc<VisList> = Rc::new(VisList::new(vec![Value::Int(1), Value::Int(2)]));
    let list = Value::list_rc(Rc::clone(&la));
    let rec = Value::record(
        "R",
        vec![("a".into(), list.clone()), ("b".into(), list.clone())],
    );
    let en = Value::enum_val("E", "V", vec![rec.clone(), list.clone(), rec.clone()]);
    let set = Value::set(vec![list.clone(), Value::Int(9)]);
    let map = Value::Map(Rc::new(crate::value::VisMap::from_pairs(vec![
        (Value::Str("k".into()), en.clone()),
        (list.clone(), Value::Int(3)),
    ])));
    let st = Value::Stream(Rc::new(RefCell::new(super::super::VisStream {
        src: super::super::stream::StreamSrc::List {
            items: Rc::clone(&la),
            idx: 0,
        },
        ops: Vec::new(),
        done: false,
    })));
    let m = doi_chieu_dem(&[list, rec, en, set, map, st]);
    assert!(m.len() >= 5);
}

#[test]
fn st966_pha1a_stream_borrow_fail_khong_bi_dong_bang_cache() {
    let items: Rc<VisList> = Rc::new(VisList::new(vec![Value::Int(1)]));
    let st = Value::Stream(Rc::new(RefCell::new(super::super::VisStream {
        src: super::super::stream::StreamSrc::List {
            items: Rc::clone(&items),
            idx: 0,
        },
        ops: Vec::new(),
        done: false,
    })));
    let sp = match &st {
        Value::Stream(s) => Rc::as_ptr(s) as usize,
        _ => unreachable!(),
    };
    let ip = Rc::as_ptr(&items) as usize;
    let mut cache = DemCache::new();
    let mut seen = HashMap::new();
    dem_container(&st, &mut seen, &mut cache);
    assert_eq!(seen.get(&sp).map(|x| x.0), Some(1));
    assert_eq!(seen.get(&ip).map(|x| x.0), Some(1));
    // Giữ borrow trong lúc gọi lại: stream chỉ đóng góp chính nó, items không được tái dùng cache.
    let giu = match &st {
        Value::Stream(s) => s.borrow_mut(),
        _ => unreachable!(),
    };
    let mut seen2 = HashMap::new();
    dem_container(&st, &mut seen2, &mut cache);
    assert_eq!(seen2.get(&sp).map(|x| x.0), Some(1));
    assert!(
        !seen2.contains_key(&ip),
        "stream borrow-fail không được dùng cache cũ"
    );
    drop(giu);
}

fn mk_chan_st966(id: u32, mark: Option<i64>) -> Rc<RefCell<crate::value::runtime::Chan>> {
    let mut buf = std::collections::VecDeque::new();
    if let Some(v) = mark {
        buf.push_back(Value::Int(v));
    }
    Rc::new(RefCell::new(crate::value::runtime::Chan {
        id,
        cap: 4,
        buf,
        closed: false,
        shared: None,
        send_waiters: std::collections::VecDeque::new(),
        recv_waiters: std::collections::VecDeque::new(),
        recv_values: HashMap::new(),
    }))
}

/// **ST-966 Pha 1B** — env chết giữ chuỗi list sâu 12 đáy là closure trỏ về env:
/// cắt lặp theo gốc vẫn phát hiện cạnh biên và thu sạch chu trình.
#[test]
fn st966_gom1b_chuoi_chet_duoc_thu() {
    reset_for_test();
    let a = mk_env();
    let mut v = mk_closure(Rc::clone(&a));
    for _ in 0..12 {
        v = Value::list(vec![v]);
    }
    a.borrow_mut().insert(1, v);
    track_env(&a);
    drop(a);
    let st = collect();
    assert_eq!(
        st.live_after, 0,
        "chuỗi chu trình chết phải thu sạch: {st:?}"
    );
    assert!(st.collected >= 1);
}

/// **ST-966 Pha 1B** — container chia sẻ trên cùng một gốc (list chứa hai bản closure
/// cùng trỏ về env): lần bung thứ hai bị cắt nhưng chu trình vẫn được thu sạch.
#[test]
fn st966_gom1b_chia_se_cung_goc_van_thu() {
    reset_for_test();
    let a = mk_env();
    let cl = mk_closure(Rc::clone(&a));
    let shared = Value::list(vec![cl.clone(), cl]);
    a.borrow_mut().insert(1, shared);
    track_env(&a);
    drop(a);
    let st = collect();
    assert_eq!(st.live_after, 0, "chu trình chia sẻ phải thu sạch: {st:?}");
}

/// **ST-966 Pha 1A** — chuỗi lồng sâu 300 vượt trần cache: đường fallback không cache
/// vẫn cho bản đồ đếm khớp oracle.
#[test]
fn st966_pha1a_chuoi_sau_vuot_nguong_khop_oracle() {
    let mut cur = Value::Int(1);
    for _ in 0..300 {
        cur = Value::list(vec![cur]);
    }
    let m = doi_chieu_dem(&[cur]);
    assert_eq!(m.len(), 300);
}

/// **ST-966 Pha 1B** — DAG chia sẻ còn sống ngoài (đáy là Chan có đánh dấu) nằm trong
/// env chết: `collect` không được xoá nhầm chan.
#[test]
fn st966_gom1b_dag_chia_se_giu_song() {
    reset_for_test();
    let c = mk_chan_st966(70, Some(42));
    let mut root = Value::Chan(Rc::clone(&c));
    for _ in 0..8 {
        let r = root.clone();
        root = Value::list(vec![r.clone(), r]);
    }
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, root.clone());
    track_env(&a);
    track_chan(&c);
    drop(a);
    drop(c);
    let _ = collect();
    let mut cur = root.clone();
    while let Value::List(xs) = cur {
        cur = xs[0].clone();
    }
    match cur {
        Value::Chan(ch) => {
            assert!(matches!(ch.borrow().buf.front(), Some(Value::Int(42))));
        }
        other => panic!("đáy DAG phải là chan, được {other:?}"),
    }
}

/// **ST-966 Pha 1B** — hai gốc cùng trỏ container chia sẻ X (X chứa Chan E): gốc chết A
/// trừ ext của E về 0, gốc sống B phải vẫn ghi cạnh B→E (cắt lặp phải theo gốc).
#[test]
fn st966_gom1b_hai_goc_cung_dag() {
    reset_for_test();
    let e = mk_chan_st966(71, Some(99));
    let x: Rc<VisList> = Rc::new(VisList::new(vec![Value::Chan(Rc::clone(&e))]));
    let a = mk_env();
    let self_cl = mk_closure(Rc::clone(&a));
    a.borrow_mut().insert(1, self_cl);
    a.borrow_mut().insert(2, Value::list_rc(Rc::clone(&x)));
    let b = mk_env();
    b.borrow_mut().insert(1, Value::list_rc(Rc::clone(&x)));
    let keep_b = Rc::clone(&b);
    track_env(&a);
    track_env(&b);
    track_chan(&e);
    drop(a);
    drop(b);
    drop(e);
    drop(x);
    let st = collect();
    let got = match &keep_b.borrow()[&1] {
        Value::List(xs) => match &xs[0] {
            Value::Chan(ch) => ch.borrow().buf.front().cloned(),
            other => panic!("X[0] phải là chan: {other:?}"),
        },
        other => panic!("B[1] phải là list: {other:?}"),
    };
    assert!(
        matches!(got, Some(Value::Int(99))),
        "Chan E bị xoá nhầm: {st:?}"
    );
}

/// **ST-966 Pha 1B** — env có hai ô cùng trỏ một container chia sẻ, container chứa chan,
/// chan chứa closure trỏ lại env: thu sạch, không trừ thiếu/thừa ext_rc.
#[test]
fn st966_gom1b_chan_hai_o_cung_goc() {
    reset_for_test();
    let a = mk_env();
    let ch = mk_chan_st966(72, None);
    let cl = mk_closure(Rc::clone(&a));
    ch.borrow_mut().buf.push_back(cl);
    let shared = Value::list(vec![Value::Chan(Rc::clone(&ch))]);
    a.borrow_mut().insert(1, shared.clone());
    a.borrow_mut().insert(2, shared);
    track_env(&a);
    track_chan(&ch);
    drop(a);
    drop(ch);
    let st = collect();
    assert_eq!(st.live_after, 0, "chu trình phải thu sạch: {st:?}");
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

/// **ST-1425 (VD-1022)** — chu trình `ref` tự trỏ được thu; `weak` không giữ sống.
#[test]
fn collect_cycle_ref_self_va_hai_nut() {
    reset_for_test();
    let r = Value::new_ref(Value::Int(1));
    let Value::Ref(rc) = &r else {
        panic!("new_ref phải trả Value::Ref");
    };
    *rc.borrow_mut() = r.clone();
    drop(r);
    let st = collect();
    assert_eq!(st.live_after, 0, "self-cycle ref phải được thu: {st:?}");
    assert!(st.collected >= 1);

    reset_for_test();
    for _ in 0..100u32 {
        let a = Value::new_ref(Value::Unit);
        let b = Value::new_ref(Value::Unit);
        let (Value::Ref(ra), Value::Ref(rb)) = (&a, &b) else {
            unreachable!()
        };
        *ra.borrow_mut() = b.clone();
        *rb.borrow_mut() = a.clone();
    }
    let st2 = collect();
    assert_eq!(st2.live_after, 0, "vòng ref hai nút phải được thu: {st2:?}");
}

/// **ST-1425** — âm thanh: ref được giữ từ ngoài (hoặc trỏ tới từ vòng còn sống) không bị xoá.
#[test]
fn soundness_ref_chia_se_khong_bi_xoa_nham() {
    reset_for_test();
    let a = Value::new_ref(Value::Unit);
    let b = Value::new_ref(Value::Int(42));
    let (Value::Ref(ra), Value::Ref(rb)) = (&a, &b) else {
        unreachable!()
    };
    *ra.borrow_mut() = b.clone();
    *rb.borrow_mut() = a.clone();
    // Chỉ giữ `b` từ ngoài; `a` chỉ sống vì `b` trỏ tới và ngược lại.
    drop(a);
    let st = collect();
    assert!(st.live_after >= 1, "b còn sống ngoài: {st:?}");
    match &b {
        Value::Ref(rc) => match &*rc.borrow() {
            Value::Ref(ra2) => match &*ra2.borrow() {
                Value::Ref(rb2) => assert!(
                    Rc::ptr_eq(rb, rb2),
                    "b phải còn trỏ a và a còn trỏ lại đúng b"
                ),
                other => panic!("a phải còn trỏ b, được {}", other.show()),
            },
            other => panic!("b phải còn trỏ a, được {}", other.show()),
        },
        _ => unreachable!(),
    }
    drop(b);
    let st2 = collect();
    assert_eq!(
        st2.live_after, 0,
        "thả nốt gốc ngoài thì chu trình ref phải thu: {st2:?}"
    );
    // Ref ngoài không bị xoá dù nằm trong vòng bị thu: `b2` giữ 42 còn sống ngoài.
    let b2 = Value::new_ref(Value::Int(42));
    {
        let a2 = Value::new_ref(Value::Unit);
        let c2 = Value::new_ref(Value::Unit);
        let (Value::Ref(ra2), Value::Ref(rc2)) = (&a2, &c2) else {
            unreachable!()
        };
        *ra2.borrow_mut() = Value::list(vec![c2.clone(), b2.clone()]);
        *rc2.borrow_mut() = a2.clone();
        drop(a2);
        drop(c2);
    }
    let st3 = collect();
    assert_eq!(st3.live_after, 1, "chỉ b2 còn sống ngoài: {st3:?}");
    match &b2 {
        Value::Ref(rc) => assert_eq!(rc.borrow().show(), "42", "b2 không bị xoá nhầm"),
        _ => unreachable!(),
    }
    drop(b2);
    let st4 = collect();
    assert_eq!(st4.live_after, 0, "hết gốc ngoài phải sạch: {st4:?}");
}

/// **ST-1425** — 10k vòng `ref` hai nút đều thu sạch (`live_after == 0`).
#[test]
fn stress_10k_ref_cycles_live_after_zero() {
    reset_for_test();
    for _ in 0..10_000u32 {
        let a = Value::new_ref(Value::Unit);
        let b = Value::new_ref(Value::Unit);
        let (Value::Ref(ra), Value::Ref(rb)) = (&a, &b) else {
            unreachable!()
        };
        *ra.borrow_mut() = b.clone();
        *rb.borrow_mut() = a.clone();
        // thả cả hai: chỉ còn vòng rác
    }
    let st = collect();
    assert_eq!(st.live_after, 0, "live_after phải 0, got {st:?}");
    assert!(st.collected >= 2);
}
