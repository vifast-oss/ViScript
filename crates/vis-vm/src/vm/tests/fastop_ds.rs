// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — nhóm `fastop_ds` (tách từ `vm/tests.rs`, chỉ di chuyển mã).

use super::common::*;
use crate::vm::*;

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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    match out {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => {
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
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    let a_new = match out2 {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => v,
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
            crate::vm::fast_code::FastOp::SetAddLocal { set: 0, val: 1, .. }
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
    let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(th.locals[0].show(), "set{1, 2}");
    assert_eq!(th.locals[2].show(), "set{1}", "alias phải giữ ảnh chụp cũ");
}

#[test]
fn fast_set_add_inc_loop_matcher_va_exec() {
    // 13 lệnh: while idx < limit: set = set.add(idx); idx = idx + 1 (limit local).
    let code_local = vec![
        Instr::LoadLocal(1),
        Instr::LoadLocal(2),
        Instr::Bin(vis_hir::BinOp::Lt),
        Instr::JumpIfFalse(10),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::CallMethod(0, 1),
        Instr::Assign(0),
        Instr::LoadLocal(1),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(1),
        Instr::Jump(-12),
        Instr::LoadLocal(0),
        Instr::Return,
    ];
    let consts = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "add".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1".into(),
        },
    ];
    let mut vm = vm_with_funcs(vec![f("main", 3, code_local)], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::SetAddIncLoop {
                set: 0,
                idx: 1,
                limit: 2,
                limit_const: None,
                ..
            }
        ),
        "matcher phải nhận SetAddIncLoop limit local"
    );
    let set0 = Value::Set(Rc::new(vis_core::value::VisSet::from_items([Value::Int(
        1,
    )])));
    let mut th = Th::new(
        vm.m,
        0,
        vec![set0, Value::Int(2), Value::Int(5)],
        CapturedEnv::Empty,
    );
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    match out {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(Value::Set(s)) => {
            assert_eq!(s.len(), 4);
            assert!(s.contains(&Value::Int(2)) && s.contains(&Value::Int(4)));
            assert!(!s.contains(&Value::Int(5)));
        }
        _ => panic!("phải ReturnRoot set"),
    }

    // Cùng mẫu nhưng limit là Const(5) (vòng thứ hai của bench set_ops).
    let code_const = vec![
        Instr::LoadLocal(1),
        Instr::Const(2),
        Instr::Bin(vis_hir::BinOp::Lt),
        Instr::JumpIfFalse(10),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::CallMethod(0, 1),
        Instr::Assign(0),
        Instr::LoadLocal(1),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(1),
        Instr::Jump(-12),
        Instr::LoadLocal(0),
        Instr::Return,
    ];
    let consts2 = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "add".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "5".into(),
        },
    ];
    let mut vm2 = vm_with_funcs(vec![f("main", 2, code_const)], consts2);
    assert!(
        matches!(
            vm2.fast_code[0][0],
            crate::vm::fast_code::FastOp::SetAddIncLoop {
                set: 0,
                idx: 1,
                limit_const: Some(5),
                ..
            }
        ),
        "matcher phải nhận SetAddIncLoop limit const"
    );
    let set0 = Value::Set(Rc::new(vis_core::value::VisSet::from_items([Value::Int(
        1,
    )])));
    let mut th2 = Th::new(vm2.m, 0, vec![set0, Value::Int(2)], CapturedEnv::Empty);
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    match out2 {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(Value::Set(s)) => {
            assert_eq!(s.len(), 4);
            assert!(s.contains(&Value::Int(4)));
        }
        _ => panic!("phải ReturnRoot set (const)"),
    }

    // Sai kiểu set ⇒ bail, chạy lại đường chuẩn từ đầu vòng (không sửa locals).
    let code_base = vec![
        Instr::LoadLocal(1),
        Instr::LoadLocal(2),
        Instr::Bin(vis_hir::BinOp::Lt),
        Instr::JumpIfFalse(10),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::CallMethod(0, 1),
        Instr::Assign(0),
        Instr::LoadLocal(1),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(1),
        Instr::Jump(-12),
        Instr::Halt,
    ];
    let consts3 = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "add".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1".into(),
        },
    ];
    let mut vm3 = vm_with_funcs(vec![f("main", 3, code_base)], consts3);
    assert!(matches!(
        vm3.fast_code[0][0],
        crate::vm::fast_code::FastOp::SetAddIncLoop { .. }
    ));
    let mut th3 = Th::new(
        vm3.m,
        0,
        vec![Value::Int(7), Value::Int(2), Value::Int(5)],
        CapturedEnv::Empty,
    );
    let out3 = crate::vm::fast_exec::exec_fast_loop(&mut th3, &mut vm3);
    assert!(matches!(out3, crate::vm::fast_exec::FastLoopExit::Fallback));
    assert!(matches!(th3.locals[0], Value::Int(7)));
    assert!(matches!(th3.locals[1], Value::Int(2)));
}

#[test]
fn fast_set_has_inc_count_loop_matcher_va_exec() {
    // 18 lệnh: while idx < limit: if set.has(idx) { count += 1 }; idx += 1.
    let code = vec![
        Instr::LoadLocal(1),
        Instr::LoadLocal(2),
        Instr::Bin(vis_hir::BinOp::Lt),
        Instr::JumpIfFalse(15),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::CallMethod(0, 1),
        Instr::JumpIfFalse(6),
        Instr::LoadLocal(3),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(3),
        Instr::Jump(1),
        Instr::LoadLocal(1),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(1),
        Instr::Jump(-17),
        Instr::LoadLocal(3),
        Instr::Return,
    ];
    let consts = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "has".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1".into(),
        },
    ];
    let mut vm = vm_with_funcs(vec![f("main", 4, code)], consts);
    assert!(
        std::mem::size_of::<crate::vm::fast_code::FastOp>() <= 32,
        "FastOp enum không được phình quá 32 B (hồi quy icache/copy dispatch)"
    );
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::SetHasIncCountLoop {
                set: 0,
                idx: 1,
                limit: 2,
                limit_const: 0,
                count: 3,
                ..
            }
        ),
        "matcher phải nhận SetHasIncCountLoop"
    );
    let set0 = Value::Set(Rc::new(vis_core::value::VisSet::from_items([
        Value::Int(1),
        Value::Int(3),
    ])));
    let mut th = Th::new(
        vm.m,
        0,
        vec![set0, Value::Int(0), Value::Int(5), Value::Int(0)],
        CapturedEnv::Empty,
    );
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    match out {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(Value::Int(n)) => assert_eq!(n, 2),
        _ => panic!("phải ReturnRoot count=2"),
    }

    // Count không phải Int nhưng không có hit ⇒ không bị đọc (giữ nguyên bản gốc).
    let code2 = vec![
        Instr::LoadLocal(1),
        Instr::Const(2),
        Instr::Bin(vis_hir::BinOp::Lt),
        Instr::JumpIfFalse(15),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::CallMethod(0, 1),
        Instr::JumpIfFalse(6),
        Instr::LoadLocal(3),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(3),
        Instr::Jump(1),
        Instr::LoadLocal(1),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(1),
        Instr::Jump(-17),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let consts2 = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "has".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "4".into(),
        },
    ];
    let mut vm2 = vm_with_funcs(vec![f("main", 4, code2)], consts2);
    assert!(matches!(
        vm2.fast_code[0][0],
        crate::vm::fast_code::FastOp::SetHasIncCountLoop {
            limit: u16::MAX,
            limit_const: 4,
            ..
        }
    ));
    let set_empty = Value::Set(Rc::new(vis_core::value::VisSet::new()));
    let mut th2 = Th::new(
        vm2.m,
        0,
        vec![
            set_empty,
            Value::Int(1),
            Value::Int(9),
            Value::Str("x".into()),
        ],
        CapturedEnv::Empty,
    );
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    match out2 {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(Value::Int(n)) => assert_eq!(n, 4),
        _ => panic!("phải ReturnRoot idx=4"),
    }

    // Tràn count khi hit ⇒ bail trước mọi ghi của vòng, fallback giữ locals nguyên.
    let code3 = vec![
        Instr::LoadLocal(1),
        Instr::LoadLocal(2),
        Instr::Bin(vis_hir::BinOp::Lt),
        Instr::JumpIfFalse(15),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::CallMethod(0, 1),
        Instr::JumpIfFalse(6),
        Instr::LoadLocal(3),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(3),
        Instr::Jump(1),
        Instr::LoadLocal(1),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Add),
        Instr::Assign(1),
        Instr::Jump(-17),
        Instr::Halt,
    ];
    let consts3 = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "has".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1".into(),
        },
    ];
    let mut vm3 = vm_with_funcs(vec![f("main", 4, code3)], consts3);
    assert!(matches!(
        vm3.fast_code[0][0],
        crate::vm::fast_code::FastOp::SetHasIncCountLoop { .. }
    ));
    let set_has0 = Value::Set(Rc::new(vis_core::value::VisSet::from_items([Value::Int(
        0,
    )])));
    let mut th3 = Th::new(
        vm3.m,
        0,
        vec![set_has0, Value::Int(0), Value::Int(2), Value::Int(i64::MAX)],
        CapturedEnv::Empty,
    );
    let out3 = crate::vm::fast_exec::exec_fast_loop(&mut th3, &mut vm3);
    assert!(matches!(out3, crate::vm::fast_exec::FastLoopExit::Fallback));
    assert!(matches!(th3.locals[1], Value::Int(0)));
    assert!(matches!(th3.locals[3], Value::Int(i64::MAX)));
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
            crate::vm::fast_code::FastOp::StrAppendConstLocal { dst: 0, .. }
        ),
        "matcher phải nhận StrAppendConstLocal"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Str("a".into())], CapturedEnv::Empty);
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    match out {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(Value::Str(s)) => assert_eq!(s, "aa"),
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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, crate::vm::fast_exec::FastLoopExit::Fallback),
        "local không phải str phải fallback, không tự nối"
    );
}
