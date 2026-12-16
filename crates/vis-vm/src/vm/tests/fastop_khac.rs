// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — nhóm `fastop_khac` (tách từ `vm/tests.rs`, chỉ di chuyển mã).

use super::common::*;
use crate::vm::*;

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
        crate::vm::fast_code::FastOp::SkipDeadCapturePrologue {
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
    vm.fast_code[0][0] = crate::vm::fast_code::FastOp::SkipDeadCapturePrologue {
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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(matches!(out, crate::vm::fast_exec::FastLoopExit::Fallback));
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
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    assert!(matches!(out2, crate::vm::fast_exec::FastLoopExit::Fallback));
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
fn fast_str_unary_matcher_exec_va_bail() {
    let consts = vec![vis_bytecode::Const {
        kind: 5,
        text: "\"std/str.trim\"".into(),
    }];
    let code = vec![
        Instr::LoadLocal(0),
        Instr::CallBuiltin(0, 1),
        Instr::StoreLocal(1),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let mut vm = vm_with_funcs(vec![f("main", 2, code.clone())], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::StrUnaryLocalAssign {
                src: 0,
                dst: 1,
                char_count: false,
                ..
            }
        ),
        "matcher phải nhận StrUnaryLocalAssign trim"
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Str("  hi  ".into()), Value::Unit],
        CapturedEnv::Empty,
    );
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) if v.show() == "hi"),
        "trim phải trả hi"
    );
    assert_eq!(vm.steps, 5, "charge đúng 3 lệnh gộp + RetLocal 2 lệnh");

    // Sai kiểu: bail trước mọi ghi, đường chuẩn mới trap.
    let consts2 = vec![vis_bytecode::Const {
        kind: 5,
        text: "\"std/str.char_count\"".into(),
    }];
    let code2 = vec![
        Instr::LoadLocal(0),
        Instr::CallBuiltin(0, 1),
        Instr::Assign(1),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let mut vm2 = vm_with_funcs(vec![f("main", 2, code2)], consts2);
    assert!(matches!(
        vm2.fast_code[0][0],
        crate::vm::fast_code::FastOp::StrUnaryLocalAssign {
            char_count: true,
            ..
        }
    ));
    let mut th2 = Th::new(
        vm2.m,
        0,
        vec![Value::Int(7), Value::Unit],
        CapturedEnv::Empty,
    );
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    assert!(matches!(out2, crate::vm::fast_exec::FastLoopExit::Fallback));
    assert_eq!(vm2.steps, 0);
    assert_eq!(th2.frames[0].pc, 0);
    assert!(matches!(th2.locals[1], Value::Unit));

    // Ngân sách cạn: preflight false ⇒ fallback không commit.
    let mut vm3 = vm_with_funcs(
        vec![f("main", 2, code.clone())],
        vec![vis_bytecode::Const {
            kind: 5,
            text: "\"std/str.trim\"".into(),
        }],
    );
    vm3.safety_fuel = 2;
    let mut th3 = Th::new(
        vm3.m,
        0,
        vec![Value::Str(" x ".into()), Value::Unit],
        CapturedEnv::Empty,
    );
    let out3 = crate::vm::fast_exec::exec_fast_loop(&mut th3, &mut vm3);
    assert!(matches!(out3, crate::vm::fast_exec::FastLoopExit::Fallback));
    assert_eq!(vm3.steps, 0);
}

#[test]
fn fast_str_replace_matcher_exec_va_bail() {
    let consts = vec![
        vis_bytecode::Const {
            kind: 5,
            text: "\"std/str.replace\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"ế\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"e\"".into(),
        },
    ];
    let code = vec![
        Instr::LoadLocal(0),
        Instr::Const(1),
        Instr::Const(2),
        Instr::CallBuiltin(0, 3),
        Instr::StoreLocal(1),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let mut vm = vm_with_funcs(vec![f("main", 2, code)], consts);
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::StrReplaceLocalConstAssign {
                src: 0,
                dst: 1,
                from_ci: 1,
                to_ci: 2,
                ..
            }
        ),
        "matcher phải nhận StrReplaceLocalConstAssign"
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Str("ế ă".into()), Value::Unit],
        CapturedEnv::Empty,
    );
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) if v.show() == "e ă"),
        "replace phải trả e ă"
    );
    assert_eq!(vm.steps, 7, "charge đúng 5 lệnh gộp + RetLocal 2 lệnh");

    // Sai kiểu nguồn: bail trước mọi ghi, đường chuẩn mới trap.
    let consts2 = vec![
        vis_bytecode::Const {
            kind: 5,
            text: "\"std/str.replace\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"a\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"b\"".into(),
        },
    ];
    let code2 = vec![
        Instr::LoadLocal(0),
        Instr::Const(1),
        Instr::Const(2),
        Instr::CallBuiltin(0, 3),
        Instr::StoreLocal(1),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let mut vm2 = vm_with_funcs(vec![f("main", 2, code2)], consts2);
    let mut th2 = Th::new(
        vm2.m,
        0,
        vec![Value::Int(3), Value::Unit],
        CapturedEnv::Empty,
    );
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm2);
    assert!(matches!(out2, crate::vm::fast_exec::FastLoopExit::Fallback));
    assert_eq!(vm2.steps, 0);
    assert_eq!(th2.frames[0].pc, 0);
    assert!(matches!(th2.locals[1], Value::Unit));
}

#[test]
fn fast_str_split_join_matcher_exec_va_bail() {
    let consts = || {
        vec![
            vis_bytecode::Const {
                kind: 5,
                text: "\"std/str.split\"".into(),
            },
            vis_bytecode::Const {
                kind: 5,
                text: "\" \"".into(),
            },
            vis_bytecode::Const {
                kind: 5,
                text: "\"std/str.join\"".into(),
            },
            vis_bytecode::Const {
                kind: 5,
                text: "\"-\"".into(),
            },
        ]
    };
    let code = |dst: u16, tail: Vec<Instr>| {
        let mut v = vec![
            Instr::LoadLocal(0),
            Instr::Const(1),
            Instr::CallBuiltin(0, 2),
            Instr::StoreLocal(1),
            Instr::LoadLocal(1),
            Instr::Const(3),
            Instr::CallBuiltin(2, 2),
            Instr::StoreLocal(dst),
        ];
        v.extend(tail);
        v
    };
    let mut vm = vm_with_funcs(
        vec![f(
            "main",
            3,
            code(2, vec![Instr::LoadLocal(2), Instr::Return]),
        )],
        consts(),
    );
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::StrSplitJoinLocalConstAssign {
                src: 0,
                dst: 2,
                sep1_ci: 1,
                sep2_ci: 3,
                ..
            }
        ),
        "matcher phải nhận StrSplitJoinLocalConstAssign"
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Str("a b".into()), Value::Unit, Value::Unit],
        CapturedEnv::Empty,
    );
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(
        matches!(out, crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) if v.show() == "a-b"),
        "split/join phải trả a-b"
    );
    assert_eq!(vm.steps, 10, "charge đúng 8 lệnh gộp + RetLocal 2 lệnh");

    // `parts` còn được đọc sau mẫu ⇒ matcher phải từ chối gộp.
    let code_read = vec![
        Instr::LoadLocal(0),
        Instr::Const(1),
        Instr::CallBuiltin(0, 2),
        Instr::StoreLocal(1),
        Instr::LoadLocal(1),
        Instr::Const(3),
        Instr::CallBuiltin(2, 2),
        Instr::StoreLocal(2),
        Instr::LoadLocal(1),
        Instr::Return,
    ];
    let vm_read = vm_with_funcs(vec![f("main", 3, code_read)], consts());
    assert!(
        matches!(vm_read.fast_code[0][0], crate::vm::fast_code::FastOp::None),
        "đọc parts sau mẫu ⇒ không fuse"
    );

    // `dst == parts` ⇒ cho phép gộp (parts bị ghi đè ngay cuối mẫu).
    let vm_same = vm_with_funcs(
        vec![f(
            "main",
            3,
            code(1, vec![Instr::LoadLocal(1), Instr::Return]),
        )],
        consts(),
    );
    assert!(
        matches!(
            vm_same.fast_code[0][0],
            crate::vm::fast_code::FastOp::StrSplitJoinLocalConstAssign { dst: 1, .. }
        ),
        "dst == parts phải fuse"
    );

    // MakeClosure sau mẫu trước khi ghi đè parts ⇒ không fuse (closure snapshot list).
    let mut code_cl = code(2, vec![]);
    code_cl.push(Instr::MakeClosure(0, 0));
    code_cl.push(Instr::Return);
    let vm_cl = vm_with_funcs(vec![f("main", 3, code_cl)], consts());
    assert!(
        matches!(vm_cl.fast_code[0][0], crate::vm::fast_code::FastOp::None),
        "MakeClosure sau mẫu ⇒ không fuse"
    );

    // sep1 rỗng: matcher vẫn fuse nhưng runtime phải bail trước ghi (split scalar ≠ replace).
    let consts_empty = vec![
        vis_bytecode::Const {
            kind: 5,
            text: "\"std/str.split\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"std/str.join\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"-\"".into(),
        },
    ];
    let mut vm_empty = vm_with_funcs(
        vec![f(
            "main",
            3,
            code(2, vec![Instr::LoadLocal(2), Instr::Return]),
        )],
        consts_empty,
    );
    assert!(matches!(
        vm_empty.fast_code[0][0],
        crate::vm::fast_code::FastOp::StrSplitJoinLocalConstAssign { .. }
    ));
    let mut th_empty = Th::new(
        vm_empty.m,
        0,
        vec![Value::Str("abc".into()), Value::Unit, Value::Unit],
        CapturedEnv::Empty,
    );
    let out_empty = crate::vm::fast_exec::exec_fast_loop(&mut th_empty, &mut vm_empty);
    assert!(matches!(
        out_empty,
        crate::vm::fast_exec::FastLoopExit::Fallback
    ));
    assert_eq!(vm_empty.steps, 0);
    assert!(matches!(th_empty.locals[2], Value::Unit));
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

#[test]
fn fast_inc_global_list_index_matcher_va_exec() {
    let mut vm = inc_global_vm(inc_global_code());
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::IncGlobalListIndexLocalConst {
                list,
                idx: 0,
                c: 1,
                ..
            } if list == GLOBAL_SLOT_BASE
        ),
        "matcher phải nhận IncGlobalListIndexLocalConst"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Int(0)], CapturedEnv::Empty);
    let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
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
    let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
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
        let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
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
        matches!(vm.fast_code[0][1], crate::vm::fast_code::FastOp::None),
        "có đích nhảy vào giữa chuỗi ⇒ không fuse"
    );
}

#[test]
fn fast_add_slot_toan_cuc_matcher_va_exec() {
    let code = add_slot_code(GLOBAL_SLOT_BASE + 1, GLOBAL_SLOT_BASE, 0);
    let mut vm = vm_with_funcs(vec![f("main", 1, code)], vec![]);
    vm.globals = vec![Some(Value::list(vec![Value::Int(10)])), Some(Value::Int(5))];
    assert!(
        matches!(
            vm.fast_code[0][0],
            crate::vm::fast_code::FastOp::AddListIndexToSlot {
                idx: 0,
                list_global: true,
                acc_global: true,
                ..
            }
        ),
        "matcher phải nhận AddListIndexToSlot"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Int(0)], CapturedEnv::Empty);
    let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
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
            crate::vm::fast_code::FastOp::AddListIndexToSlot {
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
    let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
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
        let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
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
        matches!(vm.fast_code[0][1], crate::vm::fast_code::FastOp::None),
        "có đích nhảy vào giữa chuỗi ⇒ không fuse"
    );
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
                crate::vm::fast_code::FastOp::UnwrapOrConstInt { c: 0, .. }
            ),
            "matcher phải nhận UnwrapOrConstInt"
        );
        let mut th = Th::new(vm.m, 0, vec![], CapturedEnv::Empty);
        th.st.push(dau);
        let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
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
    let _ = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 0, "bail không commit");
    assert_eq!(th.st.last().map(Value::show).as_deref(), Some("5"));
}

#[test]
fn fast_unwrap_or_const_dich_nhay_sai_khong_fuse() {
    let mut code = unwrap_or_code(0);
    code[3] = Instr::Jump(2); // nhảy sai đích (không tới Const)
    let vm = vm_with_funcs(vec![f("main", 0, code)], vec![]);
    assert!(
        matches!(vm.fast_code[0][0], crate::vm::fast_code::FastOp::None),
        "đích nhảy sai ⇒ không fuse"
    );
}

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
