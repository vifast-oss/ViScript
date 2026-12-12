// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — nhóm `khung` (tách từ `vm/tests.rs`, chỉ di chuyển mã).

use super::common::*;
use crate::vm::*;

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
