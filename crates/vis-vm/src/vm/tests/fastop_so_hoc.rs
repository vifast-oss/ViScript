// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — nhóm `fastop_so_hoc` (tách từ `vm/tests.rs`, chỉ di chuyển mã).

use super::common::*;
use crate::vm::*;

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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, crate::vm::fast_exec::FastLoopExit::Fallback),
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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(matches!(out, crate::vm::fast_exec::FastLoopExit::Fallback));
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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, crate::vm::fast_exec::FastLoopExit::Fallback),
        "số âm phải fallback"
    );
    let v = th.exec(&mut vm).expect("phải chạy được");
    assert!(matches!(v, Value::Bool(true)), "-3 % 3 == 0");

    // -1 % 3 == 2 => eq 0 là false
    let mut vm2 = vm_with_funcs(vec![f("main", 1, code.clone())], consts.clone());
    let mut th2 = Th::new(vm2.m, 0, vec![Value::Int(-1)], CapturedEnv::Empty);
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    assert!(matches!(out2, crate::vm::fast_exec::FastLoopExit::Fallback));
    let v2 = th2.exec(&mut vm2).expect("phải chạy được");
    assert!(matches!(v2, Value::Bool(false)), "-1 % 3 == 2 != 0");

    // dương: kết quả đúng (fast-path hoặc fallback đều phải cho true)
    let mut vm3 = vm_with_funcs(vec![f("main", 1, code)], consts);
    let mut th3 = Th::new(vm3.m, 0, vec![Value::Int(9)], CapturedEnv::Empty);
    let out3 = crate::vm::fast_exec::exec_fast_loop(&mut th3, &mut vm3);
    let v3 = match out3 {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        crate::vm::fast_exec::FastLoopExit::Fallback => {
            th3.exec(&mut vm3).expect("fallback phải chạy được")
        }
        crate::vm::fast_exec::FastLoopExit::Trap(_) => panic!("trap bất ngờ"),
    };
    assert!(matches!(v3, Value::Bool(true)));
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
fn fast_cmp_ret_local_or_call_sub1_matcher_va_exec() {
    // 11 lệnh: if n < 2 return n; ... fib(n - 1) ... (đúng shape fib).
    let code = vec![
        Instr::LoadLocal(0),
        Instr::Const(0),
        Instr::Bin(vis_hir::BinOp::Lt),
        Instr::JumpIfFalse(4),
        Instr::LoadLocal(0),
        Instr::Return,
        Instr::Jump(1),
        Instr::LoadLocal(0),
        Instr::Const(1),
        Instr::Bin(vis_hir::BinOp::Sub),
        Instr::Call(0, 1),
        Instr::Return,
    ];
    let consts = vec![
        vis_bytecode::Const {
            kind: 0,
            text: "2".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "1".into(),
        },
    ];
    let mut vm = vm_with_funcs(vec![f("main", 1, code)], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::CmpLocalConstRetLocalOrCallSub1 {
                a: 0,
                c: 2,
                callee: 0,
                ..
            }
        ),
        "matcher phải nhận CmpLocalConstRetLocalOrCallSub1"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Int(1)], CapturedEnv::Empty);
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    match out {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => {
            assert!(matches!(v, Value::Int(1)));
        }
        _ => panic!("phải ReturnRoot 1 (base)"),
    }
    // Nhánh đệ quy: n=2 gọi f(1) trả 1 rồi Return tại pc11.
    let mut vm2 = vm_with_funcs(
        vec![f(
            "main",
            1,
            vec![
                Instr::LoadLocal(0),
                Instr::Const(0),
                Instr::Bin(vis_hir::BinOp::Lt),
                Instr::JumpIfFalse(4),
                Instr::LoadLocal(0),
                Instr::Return,
                Instr::Jump(1),
                Instr::LoadLocal(0),
                Instr::Const(1),
                Instr::Bin(vis_hir::BinOp::Sub),
                Instr::Call(0, 1),
                Instr::Return,
            ],
        )],
        vec![
            vis_bytecode::Const {
                kind: 0,
                text: "2".into(),
            },
            vis_bytecode::Const {
                kind: 0,
                text: "1".into(),
            },
        ],
    );
    let mut th2 = Th::new(vm2.m, 0, vec![Value::Int(2)], CapturedEnv::Empty);
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    let v2 = match out2 {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        crate::vm::fast_exec::FastLoopExit::Fallback => th2.exec(&mut vm2).expect("fallback"),
        crate::vm::fast_exec::FastLoopExit::Trap(_) => panic!("trap bất ngờ"),
    };
    assert!(matches!(v2, Value::Int(1)));
    assert!(std::mem::size_of::<crate::vm::fast_code::FastOp>() <= 32);
}
