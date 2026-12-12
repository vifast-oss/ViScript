// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-284 (VD-272)** — test nội bộ của VM (tách khỏi `vm.rs` để giữ tệp lõi ≤ 1.250 dòng).
//! Nguyên văn, cùng module path `vis_vm::vm::tests`, 0 đổi hành vi.

use super::*;

use std::cell::RefCell;
use std::rc::Rc;
use vis_core::value::VmFunc;

fn vm() -> Vm<'static> {
    static M: std::sync::OnceLock<Module> = std::sync::OnceLock::new();
    let m = M.get_or_init(|| Module {
        version: vis_bytecode::VERSION,
        source_hash: [0u8; vis_bytecode::HASH_LEN],
        consts: vec![],
        funcs: vec![vis_bytecode::Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 0,
            max_stack: 1,
            code: vec![Instr::PushUnit, Instr::Return],
            spans: vec![
                vis_bytecode::Span {
                    start: 0,
                    end: 0,
                    file_id: 0
                };
                2
            ],
        }],
        entry: 0,
    });
    Vm::new(m, "")
}

fn trap(e: Abort) -> String {
    match e {
        Abort::Trap(t) => {
            assert_eq!(t.code.short, "VS0501");
            t.msg
        }
        _ => panic!("expected runtime trap"),
    }
}

#[test]
fn capture_local_barrier() {
    let vm = vm();
    let one = vec![Value::Unit];
    assert!(value::eq(
        &vm.doc_local(&one, 0, Span::new(0, 0)).unwrap(),
        &Value::Unit
    ));
    let msg = trap(vm.doc_local(&one, 1, Span::new(0, 0)).unwrap_err());
    assert!(
        msg.contains("biến cục bộ 1 ngoài khung") && msg.contains("1 ô"),
        "{msg}"
    );
    assert!(value::eq(
        &vm.doc_captured(&one, 0, Span::new(0, 0)).unwrap(),
        &Value::Unit
    ));
    for (cap, i, want) in [
        (
            &[] as &[Value],
            0,
            "biến bắt 0 ngoài môi trường capture (0 ô)",
        ),
        (&one[..], 1, "biến bắt 1 ngoài môi trường capture (1 ô)"),
        (&one[..], u16::MAX, "biến bắt 65535 ngoài"),
    ] {
        let msg = trap(vm.doc_captured(cap, i, Span::new(0, 0)).unwrap_err());
        assert!(msg.contains(want), "{msg}");
    }
    let mut slot = vec![Value::Unit];
    vm.ghi_local(&mut slot, 0, Value::Int(7), Span::new(0, 0))
        .unwrap();
    assert!(value::eq(&slot[0], &Value::Int(7)));
    let msg = trap(
        vm.ghi_local(&mut slot, 1, Value::Int(9), Span::new(0, 0))
            .unwrap_err(),
    );
    assert!(msg.contains("ghi biến cục bộ 1 ngoài khung"), "{msg}");
    assert_eq!(slot.len(), 1);
}

#[test]
fn pop_frame_writeback_ngoai_mien_trap() {
    // **ST-311a (#190)**: `pop_frame` không được bỏ qua im lặng khi ô mirror hoặc chỉ số
    // biến bắt ngoài phạm vi — phải trap `VS0501`.
    let m = Module {
        version: vis_bytecode::VERSION,
        source_hash: [0u8; vis_bytecode::HASH_LEN],
        consts: vec![],
        funcs: vec![vis_bytecode::Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 1,
            max_stack: 1,
            code: vec![Instr::PushUnit, Instr::Return],
            spans: vec![
                vis_bytecode::Span {
                    start: 0,
                    end: 0,
                    file_id: 0
                };
                2
            ],
        }],
        entry: 0,
    };
    let cells = Rc::new(RefCell::new(vec![Value::Int(1)]));

    // Ca 1: ô cục bộ `slot = 5` ngoài khung (`locals.len() == 1`).
    let mut th = Th::new(&m, 0, vec![Value::Int(42)], CapturedEnv::Empty);
    if let Some(slot) = th.frames[0].writeback_mut() {
        *slot = Some((cells.clone(), vec![(5, 0)]));
    }
    let msg = trap(match th.pop_frame(Span::new(0, 0)) {
        Err(e) => e,
        Ok(_) => panic!("phải trap"),
    });
    assert!(msg.contains("ô cục bộ 5 ngoài khung"), "{msg}");

    // Ca 2: chỉ số biến bắt `i = 3` ngoài môi trường (`cells.len() == 1`).
    let mut th2 = Th::new(&m, 0, vec![Value::Int(42)], CapturedEnv::Empty);
    if let Some(slot) = th2.frames[0].writeback_mut() {
        *slot = Some((cells.clone(), vec![(0, 3)]));
    }
    let msg2 = trap(match th2.pop_frame(Span::new(0, 0)) {
        Err(e) => e,
        Ok(_) => panic!("phải trap"),
    });
    assert!(msg2.contains("biến bắt 3 ngoài môi trường"), "{msg2}");
}

#[test]
fn iter_init_back_edge_khong_bac_hai_va_deadline() {
    use vis_bytecode::Const;

    // **ST-311a (#195 ca 1)**: bytecode hợp lệ (verify OK) nhảy ngược liên tục về `IterInit`
    // không bao giờ chạm `end_pc` — trước ST-311a gây O(n²) (> 101 phút ở 100M fuel);
    // nay phải trap `VS0501` ngay tại `MAX_ITER_DEPTH` trong < 100 ms.
    let m_backedge = Module {
        version: vis_bytecode::VERSION,
        source_hash: [0u8; vis_bytecode::HASH_LEN],
        consts: vec![Const {
            kind: 0,
            text: "1".into(),
        }],
        funcs: vec![vis_bytecode::Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 1,
            max_stack: 4,
            code: vec![
                Instr::Const(0),
                Instr::MakeList(1),
                Instr::IterInit,
                Instr::IterNext(3),
                Instr::Pop,
                Instr::Jump(-5), // nhảy ngược thẳng về Const(0) -> IterInit!
                Instr::PushUnit,
                Instr::Return,
            ],
            spans: vec![
                vis_bytecode::Span {
                    start: 0,
                    end: 0,
                    file_id: 0
                };
                8
            ],
        }],
        entry: 0,
    };
    vis_bytecode::verify(&m_backedge).expect("module phải verify OK");
    let t0 = std::time::Instant::now();
    let out = run(&m_backedge, "", &[]);
    let dt = t0.elapsed();
    assert_eq!(out.exit, 1, "phải trap VS0501");
    assert!(
        out.diagnostics
            .iter()
            .any(|d| d.code.short == "VS0501" && d.message.contains("lồng quá sâu")),
        "chẩn đoán: {:?}",
        out.diagnostics
    );
    assert!(
        dt < std::time::Duration::from_secs(1),
        "back-edge IterInit phải dừng tức thời, thực tế {dt:?}"
    );

    // **ST-311a (#195 ca 2)**: vòng lặp hợp lệ liên tục `IterInit` -> `IterNext` hết vòng ->
    // nhảy lại từ đầu (1M vs 5M bước) phải tăng **tuyến tính** (tỉ lệ ≤ 10×, không phải O(n²)).
    let m_repeat = Module {
        version: vis_bytecode::VERSION,
        source_hash: [0u8; vis_bytecode::HASH_LEN],
        consts: vec![],
        funcs: vec![vis_bytecode::Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 1,
            max_stack: 2,
            code: vec![
                Instr::MakeList(0),
                Instr::IterInit,
                Instr::IterNext(2), // rỗng ⇒ pop iter & nhảy tới pc=4 (`dat_pc(4)`)
                Instr::Pop,
                Instr::Jump(-4), // lặp lại từ đầu
                Instr::PushUnit,
                Instr::Return,
            ],
            spans: vec![
                vis_bytecode::Span {
                    start: 0,
                    end: 0,
                    file_id: 0
                };
                7
            ],
        }],
        entry: 0,
    };
    vis_bytecode::verify(&m_repeat).expect("m_repeat verify OK");

    let mut vm1 = Vm::new(&m_repeat, "");
    vm1.set_safety_fuel(200_000);
    let t1 = std::time::Instant::now();
    let o1 = vm1.run(&[]);
    let d1 = t1.elapsed().as_secs_f64().max(1e-4);
    assert!(o1.diagnostics.iter().any(|d| d.code.short == "VS0511"));

    let mut vm2 = Vm::new(&m_repeat, "");
    vm2.set_safety_fuel(1_000_000);
    let t2 = std::time::Instant::now();
    let o2 = vm2.run(&[]);
    let d2 = t2.elapsed().as_secs_f64().max(1e-4);
    assert!(o2.diagnostics.iter().any(|d| d.code.short == "VS0511"));
    // 5× fuel phải tốn < 15× thời gian (tuyến tính, không bậc hai 25×–160×).
    assert!(
        d2 / d1 < 15.0,
        "không được bậc hai: 200k={d1:.4}s, 1M={d2:.4}s, ratio={:.2}",
        d2 / d1
    );

    // **ST-311a (#195 ca 3)**: deadline wall-clock monotonic ngắt vòng vô hạn với `VS0501-TIME`.
    let mut vm_dl = Vm::new(&m_repeat, "").with_timeout(std::time::Duration::from_millis(40));
    let t_dl = std::time::Instant::now();
    let o_dl = vm_dl.run(&[]);
    let dt_dl = t_dl.elapsed();
    assert_eq!(o_dl.exit, 1);
    assert!(
        o_dl.diagnostics.iter().any(|d| d.code.short == "VS0512"),
        "phải trả VS0512 (VD-585, trước VS0501-TIME), thật: {:?}",
        o_dl.diagnostics
    );
    assert!(
        dt_dl < std::time::Duration::from_secs(2),
        "deadline 40ms không được chờ lâu: {dt_dl:?}"
    );
}

/// **ST-317a F1** — `Record` ghi tại chỗ qua `tach_dich` (đường `With(1)` của `r.f = v`).
/// So con trỏ `Rc` trước/sau: không chia sẻ ⇒ cùng con trỏ; có alias ⇒ Rc mới + alias giữ bản cũ.
#[test]
fn record_tach_dich_ghi_tai_cho_va_alias() {
    use vis_bytecode::{Func, Module, Span as SpanB, HASH_LEN, VERSION};

    let m = Module {
        version: VERSION,
        source_hash: [0u8; HASH_LEN],
        consts: vec![],
        funcs: vec![Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 1,
            max_stack: 2,
            code: vec![Instr::Assign(0)],
            spans: vec![SpanB {
                start: 0,
                end: 0,
                file_id: 0,
            }],
        }],
        entry: 0,
    };
    let mut vm = Vm::new(&m, "");
    let rec = || {
        Value::record(
            "P",
            vec![("x".into(), Value::Int(1)), ("y".into(), Value::Int(2))],
        )
    };
    let ptr = |v: &Value| match v {
        Value::Record(r) => Rc::as_ptr(r) as *const (),
        _ => panic!("phải là Record"),
    };
    let ghi = |base: &mut Value| {
        vis_runtime::value_ops::voi(base, vec![("x".into(), Value::Int(9))], Span::new(0, 0))
            .expect("ghi trường");
    };

    // (1) Không chia sẻ: ô đích + giá trị nạp là 2 refcount, tách ô ⇒ 1 ⇒ make_mut tại chỗ.
    let r = rec();
    let truoc = ptr(&r);
    let mut th = Th::new(&m, 0, vec![r.clone()], CapturedEnv::Empty);
    let mut base = r.clone();
    drop(r);
    let da = th.tach_dich(&mut vm, &base);
    assert!(da.is_some(), "phải tách ô Record");
    assert!(matches!(th.locals[0], Value::Unit));
    ghi(&mut base);
    assert_eq!(
        ptr(&base),
        truoc,
        "không chia sẻ: phải ghi tại chỗ (cùng Rc)"
    );
    th.tra_dich(&mut vm, &base, da);
    assert_eq!(ptr(&th.locals[0]), truoc);

    // (2) Có alias: ô 7 = a, ô 8 = b = a ⇒ tách ô 7 vẫn còn 2 refcount ⇒ CoW.
    let r = rec();
    let truoc = ptr(&r);
    let mut th = Th::new(&m, 0, vec![r.clone(), r.clone()], CapturedEnv::Empty);
    let mut base = r.clone();
    drop(r);
    let da = th.tach_dich(&mut vm, &base);
    assert!(da.is_some(), "phải tách ô Record");
    ghi(&mut base);
    let sau = ptr(&base);
    assert_ne!(sau, truoc, "còn alias ⇒ CoW: phải là Rc mới");
    assert_eq!(ptr(&th.locals[1]), truoc, "alias `b` phải giữ nguyên Rc cũ");
    assert_eq!(th.locals[1].show(), "P(x: 1, y: 2)");
    assert_eq!(base.show(), "P(x: 9, y: 2)");
    th.tra_dich(&mut vm, &base, da);
    assert_eq!(ptr(&th.locals[0]), sau);
}

pub(super) fn vm_with_funcs(
    funcs: Vec<vis_bytecode::Func>,
    consts: Vec<vis_bytecode::Const>,
) -> Vm<'static> {
    let m = Box::leak(Box::new(Module {
        version: vis_bytecode::VERSION,
        source_hash: [0u8; vis_bytecode::HASH_LEN],
        consts,
        funcs,
        entry: 0,
    }));
    Vm::new(m, "")
}

pub(super) fn f(name: &str, nlocals: u16, code: Vec<Instr>) -> vis_bytecode::Func {
    let spans = vec![
        vis_bytecode::Span {
            start: 0,
            end: 0,
            file_id: 0
        };
        code.len()
    ];
    vis_bytecode::Func {
        name: name.into(),
        arity: 0,
        nparams: 0,
        nlocals,
        max_stack: 8,
        code,
        spans,
    }
}

#[test]
fn fast_skip_dead_capture_prologue_fallback_budget_va_captured_ngan() {
    // Hàm có prologue LoadCaptured(0);Assign(0) nhưng slot 0 không bị đọc/ghi sau đó => dead.
    let func = f(
        "f",
        1,
        vec![
            Instr::LoadCaptured(0),
            Instr::Assign(0),
            Instr::Const(0),
            Instr::Return,
        ],
    );
    let mut vm = vm_with_funcs(
        vec![func],
        vec![vis_bytecode::Const {
            kind: 0,
            text: "7".into(),
        }],
    );
    let op = vm.fast_code[0][0];
    let w = match op {
        super::fast_code::FastOp::SkipDeadCapturePrologue {
            len: 2,
            min_cap: 1,
            w,
        } => w,
        other => panic!("mong SkipDeadCapturePrologue, được {other:?}"),
    };
    // Bật budget nhưng để remaining nhỏ hơn phí prologue.
    vm.budget_enable(vis_bytecode::fee::FeeTable::default(), 0);
    vm.budget_remaining = 0;
    vm.budget_used = 0;
    // ép w>0 để preflight thật sự kiểm budget (FeeTable::default có thể cho w=0).
    vm.fast_code[0][0] = super::fast_code::FastOp::SkipDeadCapturePrologue {
        len: 2,
        min_cap: 1,
        w: if w == 0 { 2 } else { w },
    };

    // Ca 1: captured đủ nhưng budget cạn giữa prologue => fallback (không bẩn state).
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Unit],
        CapturedEnv::Owned(vec![Value::Int(99)]),
    );
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(matches!(out, super::fast_exec::FastLoopExit::Fallback));
    assert_eq!(th.frames[0].pc, 0, "phải rơi về pc=0");
    assert_eq!(vm.steps, 0);
    assert_eq!(vm.budget_used, 0);
    assert!(th.st.is_empty());
    assert!(matches!(th.locals[0], Value::Unit));

    // Ca 2: captured ngắn hơn min_cap => fallback, LoadCaptured gốc sẽ trap đúng.
    let mut vm2 = vm_with_funcs(
        vec![f(
            "f",
            1,
            vec![
                Instr::LoadCaptured(0),
                Instr::Assign(0),
                Instr::Const(0),
                Instr::Return,
            ],
        )],
        vec![vis_bytecode::Const {
            kind: 0,
            text: "7".into(),
        }],
    );
    let mut th2 = Th::new(vm2.m, 0, vec![Value::Unit], CapturedEnv::Empty);
    let out2 = super::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    assert!(matches!(out2, super::fast_exec::FastLoopExit::Fallback));
    assert_eq!(th2.frames[0].pc, 0);
    // Chạy đường chuẩn: phải trap "biến bắt ... ngoài môi trường capture".
    let e = match th2.exec(&mut vm2) {
        Err(e) => e,
        Ok(_) => panic!("phải trap"),
    };
    let msg = trap(e);
    assert!(msg.contains("biến bắt 0 ngoài môi trường capture"), "{msg}");
}

#[test]
fn fast_list_push_local_tu_day_va_alias_cow() {
    // xs.push(xs) tự tham chiếu.
    let func = f(
        "main",
        1,
        vec![
            Instr::LoadLocal(0),
            Instr::LoadLocal(0),
            Instr::CallMethod(0, 1),
            Instr::Assign(0),
            Instr::LoadLocal(0),
            Instr::Return,
        ],
    );
    let mut vm = vm_with_funcs(
        vec![func],
        vec![vis_bytecode::Const {
            kind: 5,
            text: "\"push\"".into(),
        }],
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::list(vec![Value::Int(1)])],
        CapturedEnv::Empty,
    );
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    match out {
        super::fast_exec::FastLoopExit::ReturnRoot(v) => {
            let xs = match v {
                Value::List(rc) => rc.as_slice().to_vec(),
                _ => panic!("not list"),
            };
            assert_eq!(xs.len(), 2);
            assert!(matches!(xs[0], Value::Int(1)));
            assert!(
                matches!(xs[1], Value::List(_)),
                "phần tử thứ 2 phải là chính list"
            );
        }
        _ => panic!("phải ReturnRoot"),
    }

    // alias CoW: b = a; a.push(1) => b nguyên vẹn.
    let func2 = f(
        "main",
        2,
        vec![
            Instr::LoadLocal(0),
            Instr::LoadLocal(1),
            Instr::CallMethod(0, 1),
            Instr::Assign(0),
            Instr::LoadLocal(0),
            Instr::Return,
        ],
    );
    let mut vm2 = vm_with_funcs(
        vec![func2],
        vec![vis_bytecode::Const {
            kind: 5,
            text: "\"push\"".into(),
        }],
    );
    let shared = Value::list(vec![Value::Int(10)]);
    let b = shared.clone();
    let mut th2 = Th::new(vm2.m, 0, vec![shared, b.clone()], CapturedEnv::Empty);
    let out2 = super::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    let a_new = match out2 {
        super::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        _ => panic!("phải ReturnRoot"),
    };
    let a_items = match &a_new {
        Value::List(rc) => rc.as_slice().to_vec(),
        _ => panic!("not list"),
    };
    let b_items = match &b {
        Value::List(rc) => rc.as_slice().to_vec(),
        _ => panic!("not list"),
    };
    assert_eq!(a_items.len(), 2);
    assert_eq!(b_items.len(), 1, "b phải nguyên vẹn (CoW)");
    assert!(matches!(b_items[0], Value::Int(10)));
}

#[test]
fn fast_map_get_coalesce_int_none_va_thieu() {
    // map[key] ?? def : phân biệt key có giá trị None (Some(None)) với key thiếu.
    let code = vec![
        Instr::LoadLocal(0),     // map
        Instr::LoadLocal(1),     // key
        Instr::CallMethod(0, 1), // get
        Instr::Dup,
        Instr::JumpIfNone(3),
        Instr::UnwrapOpt,
        Instr::Jump(3),
        Instr::Pop,
        Instr::Const(1), // def 42
        Instr::Return,
    ];
    let mut vm = vm_with_funcs(
        vec![f("main", 2, code)],
        vec![
            vis_bytecode::Const {
                kind: 5,
                text: "\"get\"".into(),
            },
            vis_bytecode::Const {
                kind: 0,
                text: "42".into(),
            },
        ],
    );
    // case 1: key tồn tại với giá trị Option(None) => phải trả None (không phải def)
    let mut m = vis_core::value::VisMap::new();
    m.insert(Value::Str("k".into()), Value::none());
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Map(std::rc::Rc::new(m)), Value::Str("k".into())],
        CapturedEnv::Empty,
    );
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    let v = match out {
        super::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        super::fast_exec::FastLoopExit::Fallback => {
            th.exec(&mut vm).expect("fallback phải chạy được")
        }
    };
    assert!(
        value::eq(&v, &Value::none()),
        "key có None phải trả None, got {:?}",
        v
    );

    // case 2: key thiếu => trả def 42
    let mut th2 = Th::new(
        vm.m,
        0,
        vec![Value::map(vec![]), Value::Str("missing".into())],
        CapturedEnv::Empty,
    );
    let out2 = super::fast_exec::exec_fast_loop(&mut th2, &mut vm);
    let v2 = match out2 {
        super::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        super::fast_exec::FastLoopExit::Fallback => {
            th2.exec(&mut vm).expect("fallback phải chạy được")
        }
    };
    assert!(matches!(v2, Value::Int(42)), "got {:?}", v2);

    // case 3: key tồn tại với int => trả int
    let mut th3 = Th::new(
        vm.m,
        0,
        vec![
            Value::map(vec![(Value::Str("k".into()), Value::Int(7))]),
            Value::Str("k".into()),
        ],
        CapturedEnv::Empty,
    );
    let out3 = super::fast_exec::exec_fast_loop(&mut th3, &mut vm);
    let v3 = match out3 {
        super::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        super::fast_exec::FastLoopExit::Fallback => {
            th3.exec(&mut vm).expect("fallback phải chạy được")
        }
    };
    assert!(matches!(v3, Value::Int(7)));
}

#[test]
fn fast_bin_add_ret_tran_so_roi_ve_duong_chuan() {
    // LoadLocal(0); LoadLocal(1); Bin(Add); Return => FastOp::BinAddRet, overflow phải fallback.
    let code = vec![
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Return,
    ];
    let mut vm = vm_with_funcs(vec![f("main", 2, code)], vec![]);
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(i64::MAX), Value::Int(1)],
        CapturedEnv::Empty,
    );
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, super::fast_exec::FastLoopExit::Fallback),
        "overflow phải fallback"
    );
    // đường chuẩn phải trap overflow (VS0501) như interp
    let e = match th.exec(&mut vm) {
        Err(e) => e,
        Ok(_) => panic!("phải trap overflow"),
    };
    let msg = match e {
        Abort::Trap(t) => {
            assert_eq!(t.code.short, "VS0507");
            t.msg
        }
        _ => panic!("expected trap"),
    };
    assert!(
        msg.contains("tràn") || msg.to_lowercase().contains("overflow"),
        "{msg}"
    );
}

#[test]
fn fast_mul_local_local_ret_tran_so_roi_ve_duong_chuan() {
    let code = vec![
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::Bin(vis_hir::BinOp::Mul),
        Instr::Return,
    ];
    let mut vm = vm_with_funcs(vec![f("main", 2, code)], vec![]);
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(i64::MAX), Value::Int(2)],
        CapturedEnv::Empty,
    );
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(matches!(out, super::fast_exec::FastLoopExit::Fallback));
    let e = match th.exec(&mut vm) {
        Err(e) => e,
        Ok(_) => panic!("phải trap overflow"),
    };
    let msg = match e {
        Abort::Trap(t) => {
            assert_eq!(t.code.short, "VS0507");
            t.msg
        }
        _ => panic!("expected trap"),
    };
    assert!(
        msg.contains("tràn") || msg.to_lowercase().contains("overflow"),
        "{msg}"
    );
}

#[test]
fn fast_rem_local_const_eq_const_ret_so_am_roi_ve_duong_chuan() {
    // pattern: LoadLocal(a); Const(mod 3); Rem; Const(eq 0); Eq; Return
    let code = vec![
        Instr::LoadLocal(0),
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Rem),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Eq),
        Instr::Return,
    ];
    let consts = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "3".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "0".into(),
        },
    ];
    // -3 % 3 == 0 theo ngữ nghĩa Python/interp
    let mut vm = vm_with_funcs(vec![f("main", 1, code.clone())], consts.clone());
    let mut th = Th::new(vm.m, 0, vec![Value::Int(-3)], CapturedEnv::Empty);
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, super::fast_exec::FastLoopExit::Fallback),
        "số âm phải fallback"
    );
    let v = th.exec(&mut vm).expect("phải chạy được");
    assert!(matches!(v, Value::Bool(true)), "-3 % 3 == 0");

    // -1 % 3 == 2 => eq 0 là false
    let mut vm2 = vm_with_funcs(vec![f("main", 1, code.clone())], consts.clone());
    let mut th2 = Th::new(vm2.m, 0, vec![Value::Int(-1)], CapturedEnv::Empty);
    let out2 = super::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    assert!(matches!(out2, super::fast_exec::FastLoopExit::Fallback));
    let v2 = th2.exec(&mut vm2).expect("phải chạy được");
    assert!(matches!(v2, Value::Bool(false)), "-1 % 3 == 2 != 0");

    // dương: kết quả đúng (fast-path hoặc fallback đều phải cho true)
    let mut vm3 = vm_with_funcs(vec![f("main", 1, code)], consts);
    let mut th3 = Th::new(vm3.m, 0, vec![Value::Int(9)], CapturedEnv::Empty);
    let out3 = super::fast_exec::exec_fast_loop(&mut th3, &mut vm3);
    let v3 = match out3 {
        super::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        super::fast_exec::FastLoopExit::Fallback => {
            th3.exec(&mut vm3).expect("fallback phải chạy được")
        }
    };
    assert!(matches!(v3, Value::Bool(true)));
}

#[test]
fn captured_env_shared_khong_can_writeback_nhung_owned_giu_ghi_nguoc() {
    // Hàm closure chỉ đọc capture: không có mirror writeback => Shared.
    let mut vm = vm_with_funcs(
        vec![
            f("main", 0, vec![Instr::PushUnit, Instr::Return]),
            f(
                "cl",
                1,
                vec![
                    Instr::LoadCaptured(0),
                    Instr::Assign(0),
                    Instr::LoadLocal(0),
                    Instr::Return,
                ],
            ),
        ],
        vec![],
    );
    let f_rc = std::rc::Rc::new(VmFunc {
        idx: 1,
        captured: vec![Value::Int(5)],
    });
    let (env, wb) = vm.prepare_closure_env(&f_rc);
    assert!(wb.is_none(), "chỉ đọc capture thì không writeback");
    assert!(matches!(env, CapturedEnv::Shared(_)));

    // Hàm closure có ghi capture: có mirror writeback => Owned + cells.
    let mut vm2 = vm_with_funcs(
        vec![
            f("main", 0, vec![Instr::PushUnit, Instr::Return]),
            f(
                "clw",
                1,
                vec![
                    Instr::LoadCaptured(0),
                    Instr::Assign(0),
                    Instr::Const(0),
                    Instr::StoreLocal(0),
                    Instr::LoadLocal(0),
                    Instr::Return,
                ],
            ),
        ],
        vec![vis_bytecode::Const {
            kind: 0,
            text: "9".into(),
        }],
    );
    let f2 = std::rc::Rc::new(VmFunc {
        idx: 1,
        captured: vec![Value::Int(1)],
    });
    let (env2, wb2) = vm2.prepare_closure_env(&f2);
    assert!(wb2.is_some(), "ghi capture phải có writeback");
    assert!(matches!(env2, CapturedEnv::Owned(_)));
    // Chạy thực tế: writeback phải cập nhật cells.
    let v = vm2.goi_ham_bytecode(&f2, vec![], Span::new(0, 0)).unwrap();
    assert!(matches!(v, Value::Int(9)), "got {:?}", v);
    let ptr = std::rc::Rc::as_ptr(&f2) as usize;
    let cells = vm2.closure_cells.get(&ptr).unwrap().borrow().clone();
    assert!(matches!(cells[0], Value::Int(9)));
}

#[test]
fn fast_rem_local_const_assign_so_am_roi_ve_duong_chuan() {
    // `-7 % 10 == 3` theo ngữ nghĩa Python; op nhanh chỉ nhận `x >= 0` nên phải rơi về chuẩn.
    let code = vec![
        Instr::LoadLocal(0),
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Rem),
        Instr::Assign(1),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let consts = vec![vis_bytecode::Const {
        kind: 0,
        text: "10".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 2, code)], consts);
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(-7), Value::Unit],
        CapturedEnv::Empty,
    );
    let v = th.exec(&mut vm).expect("chạy");
    assert!(value::eq(&v, &Value::Int(3)), "{}", v.show());
}

#[test]
fn fast_div_rem_const_assign_bien() {
    // `(x // 100000) % 1000` của sort_records: 999_999 ⇒ 9.
    let code = vec![
        Instr::LoadLocal(0),
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::FloorDiv),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Rem),
        Instr::Assign(1),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let consts = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "100000".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1000".into(),
        },
    ];
    let mut vm = vm_with_funcs(vec![f("main", 2, code)], consts);
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(999_999), Value::Unit],
        CapturedEnv::Empty,
    );
    let v = th.exec(&mut vm).expect("chạy");
    assert!(value::eq(&v, &Value::Int(9)), "{}", v.show());
}

#[test]
fn fast_add_mod_const_assign_tran_so_roi_ve_duong_chuan() {
    let code = vec![
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Rem),
        Instr::Assign(2),
        Instr::LoadLocal(2),
        Instr::Return,
    ];
    let consts = vec![vis_bytecode::Const {
        kind: 0,
        text: "1000000007".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 3, code)], consts);
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(i64::MAX), Value::Int(1), Value::Unit],
        CapturedEnv::Empty,
    );
    let e = th.exec(&mut vm).expect_err("phải trap overflow");
    let msg = match e {
        Abort::Trap(t) => {
            assert_eq!(t.code.short, "VS0507");
            t.msg
        }
        _ => panic!("expected trap"),
    };
    assert!(msg.contains("tràn"), "{msg}");
}

#[test]
fn fast_set_add_local_alias_cow() {
    // `a = a.add(2)` khi `b = a` còn sống ⇒ `Rc::make_mut` phải tách bản, `b` giữ nguyên.
    let code = vec![
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::CallMethod(0, 1),
        Instr::Assign(0),
        Instr::Halt,
    ];
    let consts = vec![vis_bytecode::Const {
        kind: 0,
        text: "add".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 3, code)], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::SetAddLocal { set: 0, val: 1, .. }
        ),
        "matcher phải nhận SetAddLocal"
    );
    let a = Rc::new(vis_core::value::VisSet::from_items(vec![Value::Int(1)]));
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Set(a.clone()), Value::Int(2), Value::Set(a)],
        CapturedEnv::Empty,
    );
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(th.locals[0].show(), "set{1, 2}");
    assert_eq!(th.locals[2].show(), "set{1}", "alias phải giữ ảnh chụp cũ");
}

#[test]
fn fast_set_list_stride_const_bool_matcher_va_exec() {
    // 14 lệnh đúng shape sieve: j=2, n=5, p=2, list bool 6 phần tử.
    let code = vec![
        Instr::LoadLocal(3),
        Instr::LoadLocal(0),
        Instr::Bin(vis_hir::BinOp::Le),
        Instr::JumpIfFalse(11),
        Instr::LoadLocal(1),
        Instr::LoadLocal(3),
        Instr::Const(0),
        Instr::Set,
        Instr::Assign(1),
        Instr::LoadLocal(3),
        Instr::LoadLocal(2),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(3),
        Instr::Jump(-13),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let consts = vec![vis_bytecode::Const {
        kind: 9,
        text: "false".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 4, code)], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::SetListStrideConstBool {
                list: 1,
                idx: 3,
                ..
            }
        ),
        "matcher phải nhận SetListStrideConstBool"
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![
            Value::Int(5),
            Value::list(vec![Value::Bool(true); 6]),
            Value::Int(2),
            Value::Int(2),
        ],
        CapturedEnv::Empty,
    );
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    let Value::List(xs) = (match out {
        super::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        _ => panic!("phải trả list"),
    }) else {
        panic!("không phải list");
    };
    let got: Vec<bool> = xs
        .iter()
        .map(|v| match v {
            Value::Bool(b) => *b,
            _ => panic!("phần tử không phải bool"),
        })
        .collect();
    assert_eq!(got, vec![true, true, false, true, false, true]);
}

#[test]
fn fast_set_list_stride_p_khong_duong_fallback() {
    let code = vec![
        Instr::LoadLocal(3),
        Instr::LoadLocal(0),
        Instr::Bin(vis_hir::BinOp::Le),
        Instr::JumpIfFalse(11),
        Instr::LoadLocal(1),
        Instr::LoadLocal(3),
        Instr::Const(0),
        Instr::Set,
        Instr::Assign(1),
        Instr::LoadLocal(3),
        Instr::LoadLocal(2),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(3),
        Instr::Jump(-13),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let consts = vec![vis_bytecode::Const {
        kind: 9,
        text: "false".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 4, code)], consts);
    let mut th = Th::new(
        vm.m,
        0,
        vec![
            Value::Int(5),
            Value::list(vec![Value::Bool(true); 6]),
            Value::Int(0),
            Value::Int(2),
        ],
        CapturedEnv::Empty,
    );
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, super::fast_exec::FastLoopExit::Fallback),
        "p <= 0 phải fallback, không chạy vòng vô hạn"
    );
    assert_eq!(th.locals[3].show(), "2", "fallback không được đổi j");
    let Value::List(xs) = &th.locals[1] else {
        panic!("không phải list");
    };
    assert!(
        xs.iter().all(|v| matches!(v, Value::Bool(true))),
        "fallback không được ghi list"
    );
}

#[test]
fn fast_str_append_const_local_matcher_va_exec() {
    let code = vec![
        Instr::LoadLocal(0),
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(0),
        Instr::LoadLocal(0),
        Instr::Return,
    ];
    let consts = vec![vis_bytecode::Const {
        kind: 5,
        text: "\"a\"".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 1, code)], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::StrAppendConstLocal { dst: 0, .. }
        ),
        "matcher phải nhận StrAppendConstLocal"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Str("a".into())], CapturedEnv::Empty);
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    match out {
        super::fast_exec::FastLoopExit::ReturnRoot(Value::Str(s)) => assert_eq!(s, "aa"),
        _ => panic!("phải trả chuỗi đã nối"),
    }
}

#[test]
fn fast_str_append_const_local_sai_kieu_fallback() {
    let code = vec![
        Instr::LoadLocal(0),
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(0),
        Instr::LoadLocal(0),
        Instr::Return,
    ];
    let consts = vec![vis_bytecode::Const {
        kind: 5,
        text: "\"a\"".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 1, code)], consts);
    let mut th = Th::new(vm.m, 0, vec![Value::Int(1)], CapturedEnv::Empty);
    let out = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, super::fast_exec::FastLoopExit::Fallback),
        "local không phải str phải fallback, không tự nối"
    );
}

#[test]
fn tiny_lambda_call_1_khop_va_tran_so() {
    // Có **prologue capture** (2 cặp) như codegen thật của `<closure>` — phải bỏ đúng cụm này.
    let lam_code = vec![
        Instr::LoadCaptured(0),
        Instr::Assign(1),
        Instr::LoadCaptured(1),
        Instr::Assign(2),
        Instr::LoadLocal(0),
        Instr::LoadLocal(0),
        Instr::Bin(vis_hir::BinOp::Mul),
        Instr::Return,
    ];
    let mut main = f("main", 1, vec![Instr::PushUnit, Instr::Return]);
    main.nparams = 0;
    let mut lam = f("lam", 3, lam_code);
    lam.nparams = 1;
    lam.arity = 1;
    let mut vm = vm_with_funcs(vec![main, lam], vec![]);
    assert!(vm.tiny[1].is_some(), "lambda có prologue phải được nhận");
    assert_eq!(vm.tiny[1].map(|t| t.len()), Some(8));
    // Bỏ qua ranh giới `steps & 1023 == 0` để chắc chắn chạy đường tắt.
    vm.steps = 1;
    let fv = Value::Vm(Rc::new(VmFunc {
        idx: 1,
        captured: vec![Value::Int(0), Value::Int(0)],
    }));
    let out = vis_runtime::builtin::Host::call_1(&mut vm, &fv, Value::Int(9), Span::new(0, 0))
        .expect("chạy");
    assert!(value::eq(&out, &Value::Int(81)), "{}", out.show());
    assert_eq!(
        vm.steps, 9,
        "phải charge đúng 8 lệnh (2 cặp prologue + thân)"
    );
    assert_eq!(vm.max_stack_used(), 2, "dinh phải khớp đường chuẩn");

    let e = vis_runtime::builtin::Host::call_1(&mut vm, &fv, Value::Int(i64::MAX), Span::new(0, 0))
        .expect_err("phải trap overflow");
    match e {
        Abort::Trap(t) => assert_eq!(t.code.short, "VS0507"),
        _ => panic!("expected trap"),
    }
}

// **ST-538 F1 (VD-631)** — superinstruction `xs[i] = xs[i] + c` với `xs` ô global.
fn inc_global_code() -> Vec<Instr> {
    vec![
        Instr::LoadLocal(GLOBAL_SLOT_BASE),
        Instr::LoadLocal(0),
        Instr::LoadLocal(GLOBAL_SLOT_BASE),
        Instr::LoadLocal(0),
        Instr::Index,
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Set,
        Instr::Assign(GLOBAL_SLOT_BASE),
    ]
}

fn inc_global_vm(code: Vec<Instr>) -> Vm<'static> {
    let consts = vec![vis_bytecode::Const {
        kind: 0,
        text: "1".into(),
    }];
    let mut vm = vm_with_funcs(vec![f("main", 1, code)], consts);
    vm.globals = vec![Some(Value::list(vec![Value::Int(10)]))];
    vm
}

#[test]
fn fast_inc_global_list_index_matcher_va_exec() {
    let mut vm = inc_global_vm(inc_global_code());
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::IncGlobalListIndexLocalConst {
                list,
                idx: 0,
                c: 1,
                ..
            } if list == GLOBAL_SLOT_BASE
        ),
        "matcher phải nhận IncGlobalListIndexLocalConst"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Int(0)], CapturedEnv::Empty);
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 9, "commit đúng 9 bước");
    assert_eq!(
        vm.globals[0].as_ref().map(Value::show).as_deref(),
        Some("[11]")
    );
}

#[test]
fn fast_inc_global_list_index_alias_giu_ban_cu() {
    let mut vm = inc_global_vm(inc_global_code());
    let Some(Value::List(rc)) = vm.globals[0].clone() else {
        panic!("global phải là list");
    };
    let alias = Value::List(rc); // chia sẻ Rc với ô global
    let mut th = Th::new(vm.m, 0, vec![Value::Int(0)], CapturedEnv::Empty);
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(
        vm.globals[0].as_ref().map(Value::show).as_deref(),
        Some("[11]")
    );
    assert_eq!(alias.show(), "[10]", "alias phải giữ bản cũ (COW)");
}

#[test]
fn fast_inc_global_list_index_bail_giu_nguyen() {
    // Chỉ số âm / ngoài biên / tràn: bail trước khi ghi, không commit.
    for (local, glob) in [
        (Value::Int(-1), Value::Int(10)),
        (Value::Int(1), Value::Int(10)),
        (Value::Int(0), Value::Int(i64::MAX)),
    ] {
        let mut vm = inc_global_vm(inc_global_code());
        vm.globals = vec![Some(Value::list(vec![glob.clone()]))];
        let mut th = Th::new(vm.m, 0, vec![local], CapturedEnv::Empty);
        let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
        assert_eq!(vm.steps, 0, "bail không được commit");
        assert_eq!(
            vm.globals[0].as_ref().map(Value::show).as_deref(),
            Some(Value::list(vec![glob]).show().as_str()),
            "bail phải giữ nguyên list"
        );
    }
}

#[test]
fn fast_inc_global_list_index_jump_vao_giua_khong_fuse() {
    let code = vec![
        Instr::Jump(5),
        Instr::LoadLocal(GLOBAL_SLOT_BASE),
        Instr::LoadLocal(0),
        Instr::LoadLocal(GLOBAL_SLOT_BASE),
        Instr::LoadLocal(0),
        Instr::Index,
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Set,
        Instr::Assign(GLOBAL_SLOT_BASE),
        Instr::Return,
    ];
    let vm = inc_global_vm(code);
    assert!(
        matches!(vm.fast_code[0][1], super::fast_code::FastOp::None),
        "có đích nhảy vào giữa chuỗi ⇒ không fuse"
    );
}

// **ST-550 F2 (VD-633)** — superinstruction `acc = acc + xs[i]` (đọc, 0 COW).
fn add_slot_code(acc: u16, list: u16, idx: u16) -> Vec<Instr> {
    vec![
        Instr::LoadLocal(acc),
        Instr::LoadLocal(list),
        Instr::LoadLocal(idx),
        Instr::Index,
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(acc),
    ]
}

#[test]
fn fast_add_slot_toan_cuc_matcher_va_exec() {
    let code = add_slot_code(GLOBAL_SLOT_BASE + 1, GLOBAL_SLOT_BASE, 0);
    let mut vm = vm_with_funcs(vec![f("main", 1, code)], vec![]);
    vm.globals = vec![Some(Value::list(vec![Value::Int(10)])), Some(Value::Int(5))];
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::AddListIndexToSlot {
                idx: 0,
                list_global: true,
                acc_global: true,
                ..
            }
        ),
        "matcher phải nhận AddListIndexToSlot"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Int(0)], CapturedEnv::Empty);
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 6);
    assert_eq!(
        vm.globals[1].as_ref().map(Value::show).as_deref(),
        Some("15")
    );
}

#[test]
fn fast_add_slot_cuc_bo_chay_dung() {
    let code = add_slot_code(0, 1, 2);
    let consts = vec![];
    let mut vm = vm_with_funcs(vec![f("main", 3, code)], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::AddListIndexToSlot {
                idx: 2,
                list_global: false,
                acc_global: false,
                ..
            }
        ),
        "matcher phải nhận bản local"
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![
            Value::Int(5),
            Value::list(vec![Value::Int(10)]),
            Value::Int(0),
        ],
        CapturedEnv::Empty,
    );
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 6);
    assert_eq!(th.locals[0].show(), "15");
    assert_eq!(th.locals[1].show(), "[10]", "list chỉ đọc, không đổi");
}

#[test]
fn fast_add_slot_bail_giu_nguyen() {
    // idx âm / OOB / acc không Int / phần tử tràn: bail trước ghi, steps 0.
    for (acc, list, idx) in [
        (
            Value::Int(5),
            Value::list(vec![Value::Int(10)]),
            Value::Int(-1),
        ),
        (
            Value::Int(5),
            Value::list(vec![Value::Int(10)]),
            Value::Int(1),
        ),
        (
            Value::Str("x".into()),
            Value::list(vec![Value::Int(10)]),
            Value::Int(0),
        ),
        (
            Value::Int(i64::MAX),
            Value::list(vec![Value::Int(1)]),
            Value::Int(0),
        ),
    ] {
        let code = add_slot_code(0, 1, 2);
        let mut vm = vm_with_funcs(vec![f("main", 3, code)], vec![]);
        let acc0 = acc.show();
        let mut th = Th::new(vm.m, 0, vec![acc, list, idx], CapturedEnv::Empty);
        let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
        assert_eq!(vm.steps, 0, "bail không commit");
        assert_eq!(th.locals[0].show(), acc0, "acc phải giữ nguyên");
    }
}

#[test]
fn fast_add_slot_jump_vao_giua_khong_fuse() {
    let mut code = vec![Instr::Jump(4)];
    code.extend(add_slot_code(0, 1, 2));
    code.push(Instr::Return);
    let vm = vm_with_funcs(vec![f("main", 3, code)], vec![]);
    assert!(
        matches!(vm.fast_code[0][1], super::fast_code::FastOp::None),
        "có đích nhảy vào giữa chuỗi ⇒ không fuse"
    );
}

// **ST-556 F4 (VD-636)** — tail `x ?? const_int` trên đỉnh ngăn xếp.
fn unwrap_or_code(c: usize) -> Vec<Instr> {
    vec![
        Instr::Dup,
        Instr::JumpIfNone(3),
        Instr::UnwrapOpt,
        Instr::Jump(3),
        Instr::Pop,
        Instr::Const(c as u32),
    ]
}

#[test]
fn fast_unwrap_or_const_some_va_none() {
    for (dau, mong) in [(Value::some(Value::Int(7)), "7"), (Value::none(), "0")] {
        let consts = vec![vis_bytecode::Const {
            kind: 0,
            text: "0".into(),
        }];
        let mut vm = vm_with_funcs(vec![f("main", 0, unwrap_or_code(0))], consts);
        assert!(
            matches!(
                vm.fast_code[0][0],
                super::fast_code::FastOp::UnwrapOrConstInt { c: 0, .. }
            ),
            "matcher phải nhận UnwrapOrConstInt"
        );
        let mut th = Th::new(vm.m, 0, vec![], CapturedEnv::Empty);
        th.st.push(dau);
        let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
        assert_eq!(vm.steps, 6);
        assert_eq!(th.st.last().map(Value::show).as_deref(), Some(mong));
        assert_eq!(th.st.len(), 1, "không để lại rác trên ngăn xếp");
    }
}

#[test]
fn fast_unwrap_or_const_bail_khong_phai_option() {
    let mut vm = vm_with_funcs(vec![f("main", 0, unwrap_or_code(0))], vec![]);
    let mut th = Th::new(vm.m, 0, vec![], CapturedEnv::Empty);
    th.st.push(Value::Int(5));
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 0, "bail không commit");
    assert_eq!(th.st.last().map(Value::show).as_deref(), Some("5"));
}

#[test]
fn fast_unwrap_or_const_dich_nhay_sai_khong_fuse() {
    let mut code = unwrap_or_code(0);
    code[3] = Instr::Jump(2); // nhảy sai đích (không tới Const)
    let vm = vm_with_funcs(vec![f("main", 0, code)], vec![]);
    assert!(
        matches!(vm.fast_code[0][0], super::fast_code::FastOp::None),
        "đích nhảy sai ⇒ không fuse"
    );
}
