// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — nhóm `vong_lap` (tách từ `vm/tests.rs`, chỉ di chuyển mã).

use super::common::*;
use crate::vm::*;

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
    assert!(
        o1.diagnostics
            .iter()
            .any(|d| d.msg_id == Some(vis_diag::MsgId::SafetyFuel) && d.args == ["200000"]),
        "VS0511 phải gắn MsgId::SafetyFuel kèm cap: {:?}",
        o1.diagnostics
    );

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
        o_dl.diagnostics
            .iter()
            .any(|d| d.msg_id == Some(vis_diag::MsgId::DeadlineExceeded)),
        "VS0512 phải gắn MsgId::DeadlineExceeded: {:?}",
        o_dl.diagnostics
    );
    assert!(
        dt_dl < std::time::Duration::from_secs(2),
        "deadline 40ms không được chờ lâu: {dt_dl:?}"
    );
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
            crate::vm::fast_code::FastOp::SetListStrideConstBool {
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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    let Value::List(xs) = (match out {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => v,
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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, crate::vm::fast_exec::FastLoopExit::Fallback),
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
