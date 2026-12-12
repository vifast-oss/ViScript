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
