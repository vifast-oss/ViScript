// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-558 F5 (VD-638)** — test riêng cho FastOp `AddMapIndexInterpRemAssignToSlot`;
//! tách khỏi `tests.rs` để giữ R1 (≤ 1500 dòng/tệp).

use std::rc::Rc;

use super::tests::{f, vm_with_funcs};
use super::*;
use vis_core::value::Value;

// **ST-558 F5 (VD-638)** — gộp `acc += m[prefix + str(idx % c)]` (10 lệnh).
fn map_index_code() -> Vec<Instr> {
    vec![
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::Const(0),
        Instr::LoadLocal(2),
        Instr::Const(1),
        Instr::Bin(vis_hir::hir::BinOp::Rem),
        Instr::Interp(2),
        Instr::Index,
        Instr::Bin(vis_hir::hir::BinOp::Add),
        Instr::Assign(0),
    ]
}

fn map_index_consts() -> Vec<vis_bytecode::Const> {
    vec![
        vis_bytecode::Const {
            kind: 5,
            text: "\"k\"".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "3".into(),
        },
    ]
}

#[test]
fn fast_map_index_interp_rem_assign_hop() {
    let m = Value::Map(Rc::new(vis_core::value::VisMap::from_pairs([(
        Value::Str("k2".into()),
        Value::Int(42),
    )])));
    let mut vm = vm_with_funcs(vec![f("main", 0, map_index_code())], map_index_consts());
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::AddMapIndexInterpRemAssignToSlot { c: 3, .. }
        ),
        "matcher phải nhận AddMapIndexInterpRemAssignToSlot"
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(100), m, Value::Int(5)],
        CapturedEnv::Empty,
    );
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 10);
    assert_eq!(th.locals[0].show(), "142", "100 + m[\"k2\"]");
    assert!(th.st.is_empty(), "không để lại rác trên ngăn xếp");
}

#[test]
fn fast_map_index_interp_rem_assign_miss_bail() {
    let m = Value::Map(Rc::new(vis_core::value::VisMap::from_pairs([(
        Value::Str("k1".into()),
        Value::Int(42),
    )])));
    let mut vm = vm_with_funcs(vec![f("main", 0, map_index_code())], map_index_consts());
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(100), m, Value::Int(5)],
        CapturedEnv::Empty,
    );
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 0, "miss map không commit");
    assert_eq!(th.locals[0].show(), "100", "acc không đổi");
    assert!(th.st.is_empty());
}

#[test]
fn fast_map_index_interp_rem_assign_so_am_khong_fuse_chay() {
    let m = Value::Map(Rc::new(vis_core::value::VisMap::from_pairs([(
        Value::Str("k2".into()),
        Value::Int(42),
    )])));
    let mut vm = vm_with_funcs(vec![f("main", 0, map_index_code())], map_index_consts());
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(100), m, Value::Int(-5)],
        CapturedEnv::Empty,
    );
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(
        vm.steps, 0,
        "idx âm ⇒ bail giữ ngữ nghĩa `%` của đường chuẩn"
    );
    assert_eq!(th.locals[0].show(), "100");
}

// **ST-559 F6 (VD-639)** — gộp 18 lệnh `const key = prefix + str(x % n); acc += m.get(key) ?? def`.
fn map_get_code() -> Vec<Instr> {
    vec![
        Instr::Const(1),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::Bin(vis_hir::hir::BinOp::Rem),
        Instr::Interp(2),
        Instr::StoreLocal(2),
        Instr::LoadLocal(3),
        Instr::LoadLocal(4),
        Instr::LoadLocal(2),
        Instr::CallMethod(0, 1),
        Instr::Dup,
        Instr::JumpIfNone(3),
        Instr::UnwrapOpt,
        Instr::Jump(3),
        Instr::Pop,
        Instr::Const(2),
        Instr::Bin(vis_hir::hir::BinOp::Add),
        Instr::Assign(3),
    ]
}

fn map_get_consts() -> Vec<vis_bytecode::Const> {
    vec![
        vis_bytecode::Const {
            kind: 5,
            text: "\"get\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"k\"".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "0".into(),
        },
    ]
}

fn map_get_vm() -> Vm<'static> {
    vm_with_funcs(vec![f("main", 5, map_get_code())], map_get_consts())
}

fn map_get_map(cap: &str, v: Value) -> Value {
    Value::Map(Rc::new(vis_core::value::VisMap::from_pairs([(
        Value::Str(cap.into()),
        v,
    )])))
}

#[test]
fn fast_map_get_interp_rem_add_hit_va_miss() {
    for (map, mong, khoa) in [
        (map_get_map("k2", Value::Int(40)), "140", "k2"),
        (map_get_map("k3", Value::Int(40)), "100", "k2"),
    ] {
        let mut vm = map_get_vm();
        assert!(
            matches!(
                vm.fast_code[0][0],
                super::fast_code::FastOp::MapGetInterpRemAddAssignToSlot { def: 0, .. }
            ),
            "matcher phải nhận MapGetInterpRemAddAssignToSlot"
        );
        let mut th = Th::new(
            vm.m,
            0,
            vec![
                Value::Int(7),
                Value::Int(5),
                Value::Str(String::new()),
                Value::Int(100),
                map,
            ],
            CapturedEnv::Empty,
        );
        let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
        assert_eq!(vm.steps, 16);
        assert_eq!(th.locals[3].show(), mong);
        assert_eq!(th.locals[2].show(), khoa);
        assert!(th.st.is_empty());
    }
}

#[test]
fn fast_map_get_interp_rem_add_bail_giu_nguyen() {
    for (x, gia_tri, nhan) in [
        (Value::Int(-1), Value::Int(1), "x âm"),
        (
            Value::Int(7),
            Value::Str("x".into()),
            "giá trị không phải int",
        ),
    ] {
        let mut vm = map_get_vm();
        let mut th = Th::new(
            vm.m,
            0,
            vec![
                x,
                Value::Int(5),
                Value::Str(String::new()),
                Value::Int(100),
                map_get_map("k2", gia_tri),
            ],
            CapturedEnv::Empty,
        );
        let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
        assert_eq!(vm.steps, 0, "{nhan}: không commit");
        assert_eq!(th.locals[3].show(), "100", "{nhan}: acc không đổi");
        assert_eq!(th.locals[2].show(), "", "{nhan}: key không đổi");
    }
}
