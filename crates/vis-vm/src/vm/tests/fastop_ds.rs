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
