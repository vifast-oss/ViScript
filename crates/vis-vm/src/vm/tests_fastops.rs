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

// **ST-559b F7 (VD-640)** — gộp 13 lệnh `acc += m[str(k)] ?? def` (map/acc local hoặc global).
fn map_get_interp_code(acc: u16, map: u16, key: u16) -> Vec<Instr> {
    vec![
        Instr::LoadLocal(acc),
        Instr::LoadLocal(map),
        Instr::LoadLocal(key),
        Instr::Interp(1),
        Instr::CallMethod(0, 1),
        Instr::Dup,
        Instr::JumpIfNone(3),
        Instr::UnwrapOpt,
        Instr::Jump(3),
        Instr::Pop,
        Instr::Const(1),
        Instr::Bin(vis_hir::hir::BinOp::Add),
        Instr::Assign(acc),
    ]
}

fn map_get_interp_consts() -> Vec<vis_bytecode::Const> {
    vec![
        vis_bytecode::Const {
            kind: 5,
            text: "\"get\"".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "0".into(),
        },
    ]
}

#[test]
fn fast_map_get_interp_add_local_hit_miss_va_am() {
    for (k, map, mong) in [
        (7, map_get_map("7", Value::Int(40)), "140"),
        (7, map_get_map("8", Value::Int(40)), "100"),
        (-7, map_get_map("-7", Value::Int(5)), "105"),
    ] {
        let mut vm = vm_with_funcs(
            vec![f("main", 3, map_get_interp_code(2, 1, 0))],
            map_get_interp_consts(),
        );
        assert!(
            matches!(
                vm.fast_code[0][0],
                super::fast_code::FastOp::MapGetInterpAddAssignToSlot {
                    map_global: false,
                    acc_global: false,
                    def: 0,
                    ..
                }
            ),
            "matcher phải nhận MapGetInterpAddAssignToSlot"
        );
        let mut th = Th::new(
            vm.m,
            0,
            vec![Value::Int(k), map, Value::Int(100)],
            CapturedEnv::Empty,
        );
        let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
        assert_eq!(vm.steps, 11);
        assert_eq!(th.locals[2].show(), mong, "k={k}");
        assert!(th.st.is_empty());
    }
}

#[test]
fn fast_map_get_interp_add_global_hit() {
    let mut vm = vm_with_funcs(
        vec![f(
            "main",
            1,
            map_get_interp_code(GLOBAL_SLOT_BASE + 1, GLOBAL_SLOT_BASE, 0),
        )],
        map_get_interp_consts(),
    );
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::MapGetInterpAddAssignToSlot {
                map_global: true,
                acc_global: true,
                ..
            }
        ),
        "matcher phải nhận bản global"
    );
    for (map, mong) in [
        (map_get_map("7", Value::Int(40)), "140"),
        (map_get_map("8", Value::Int(40)), "100"),
    ] {
        vm.globals = vec![Some(map), Some(Value::Int(100))];
        let mut th = Th::new(vm.m, 0, vec![Value::Int(7)], CapturedEnv::Empty);
        vm.steps = 0;
        let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
        assert_eq!(vm.steps, 11);
        assert_eq!(
            vm.globals[1].as_ref().map(Value::show).as_deref(),
            Some(mong)
        );
        assert!(th.st.is_empty());
    }
}

// **ST-570 F8 (VD-648)** — gộp 4 lệnh `a = b; b = t`.
#[test]
fn fast_rotate_local_assign_hop() {
    let code = vec![
        Instr::LoadLocal(1),
        Instr::Assign(0),
        Instr::LoadLocal(2),
        Instr::Assign(1),
    ];
    let mut vm = vm_with_funcs(vec![f("main", 0, code)], vec![]);
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::RotateLocalAssign {
                b_src: 1,
                a_dst: 0,
                t_src: 2,
                b_dst: 1,
                ..
            }
        ),
        "matcher phải nhận RotateLocalAssign"
    );
    let mut th = Th::new(
        vm.m,
        0,
        vec![Value::Int(1), Value::Int(2), Value::Int(3)],
        CapturedEnv::Empty,
    );
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 4);
    assert_eq!(th.locals[0].show(), "2");
    assert_eq!(th.locals[1].show(), "3");
    assert!(th.st.is_empty());
}

#[test]
fn fast_rotate_local_assign_alias_t_src_khong_fuse() {
    // `t_src == a_dst`: đường chuẩn đọc `t` sau khi ghi `a`; pre-read sẽ sai ⇒ không fuse.
    let code = vec![
        Instr::LoadLocal(1),
        Instr::Assign(0),
        Instr::LoadLocal(0),
        Instr::Assign(1),
    ];
    let vm = vm_with_funcs(vec![f("main", 0, code)], vec![]);
    assert!(
        !matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::RotateLocalAssign { .. }
        ),
        "alias t_src == a_dst không được fuse thành RotateLocalAssign"
    );
}

// **ST-573 (VD-649)** — F6: không fuse khi `key` trùng slot map/acc (thứ tự ghi khác chuẩn).
fn f6_code(key: u16, map: u16, acc: u16) -> Vec<Instr> {
    vec![
        Instr::Const(0),
        Instr::LoadLocal(0),
        Instr::LoadLocal(1),
        Instr::Bin(vis_hir::hir::BinOp::Rem),
        Instr::Interp(2),
        Instr::StoreLocal(key),
        Instr::LoadLocal(acc),
        Instr::LoadLocal(map),
        Instr::LoadLocal(key),
        Instr::CallMethod(1, 1),
        Instr::Dup,
        Instr::JumpIfNone(3),
        Instr::UnwrapOpt,
        Instr::Jump(3),
        Instr::Pop,
        Instr::Const(2),
        Instr::Bin(vis_hir::hir::BinOp::Add),
        Instr::Assign(acc),
    ]
}

fn f6_consts() -> Vec<vis_bytecode::Const> {
    vec![
        vis_bytecode::Const {
            kind: 5,
            text: "\"k\"".into(),
        },
        vis_bytecode::Const {
            kind: 5,
            text: "\"get\"".into(),
        },
        vis_bytecode::Const {
            kind: 0,
            text: "0".into(),
        },
    ]
}

#[test]
fn fast_f6_binh_thuong_fuse_alias_key_khong() {
    let vm = vm_with_funcs(vec![f("main", 5, f6_code(2, 3, 4))], f6_consts());
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::MapGetInterpRemAddAssignToSlot { .. }
        ),
        "mẫu chuẩn phải fuse"
    );
    for (key, map, acc) in [(3, 3, 4), (4, 3, 4)] {
        let vm = vm_with_funcs(vec![f("main", 5, f6_code(key, map, acc))], f6_consts());
        assert!(
            !matches!(
                vm.fast_code[0][0],
                super::fast_code::FastOp::MapGetInterpRemAddAssignToSlot { .. }
            ),
            "alias key={key} map={map} acc={acc} không được fuse"
        );
    }
}

// **ST-575 F10 (VD-650)** — gộp 6 lệnh `IterNext; StoreLocal; LoadLocal; Const; Rem; StoreLocal`
// trên range không âm (opt-bench); alias `s == i` vẫn đúng thứ tự (đọc giá trị vừa lưu).
fn iter_rem_code(d: i32, s_dst: u16, i_src: u16, s2_dst: u16) -> Vec<Instr> {
    vec![
        Instr::IterNext(d),
        Instr::StoreLocal(s_dst),
        Instr::LoadLocal(i_src),
        Instr::Const(0),
        Instr::Bin(vis_hir::hir::BinOp::Rem),
        Instr::StoreLocal(s2_dst),
    ]
}

#[test]
fn fast_iter_next_store_rem_fuse() {
    let mut vm = vm_with_funcs(
        vec![f("main", 3, iter_rem_code(6, 1, 1, 2))],
        vec![vis_bytecode::Const {
            kind: 0,
            text: "3".into(),
        }],
    );
    assert!(
        matches!(
            vm.fast_code[0][0],
            super::fast_code::FastOp::IterNextStoreLocal { s_dst: 1, .. }
        ),
        "matcher phải nhận F10"
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Int(0); 3], CapturedEnv::Empty);
    th.iters.push(
        vis_runtime::iter_items(Value::Range(4, 7, false), vis_syntax::Span::new(0, 0))
            .expect("iter range"),
    );
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(vm.steps, 6);
    assert_eq!(th.locals[1].show(), "4");
    assert_eq!(th.locals[2].show(), "1");
    // Lần hai: phần tử 5 ⇒ 5 % 3 = 2 (đặt lại pc vì mẫu kết thúc ở cuối code).
    th.frames.last_mut().expect("khung").pc = 0;
    let _ = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert_eq!(th.locals[1].show(), "5");
    assert_eq!(th.locals[2].show(), "2");
}

#[test]
fn fast_iter_next_store_rem_list_khong_fuse_va_khong_tieu_thu() {
    let mut vm = vm_with_funcs(
        vec![f("main", 3, iter_rem_code(6, 1, 1, 2))],
        vec![vis_bytecode::Const {
            kind: 0,
            text: "3".into(),
        }],
    );
    let mut th = Th::new(vm.m, 0, vec![Value::Int(0); 3], CapturedEnv::Empty);
    th.iters.push(
        vis_runtime::iter_items(
            Value::list(vec![Value::Int(9)]),
            vis_syntax::Span::new(0, 0),
        )
        .expect("iter list"),
    );
    let r = super::fast_exec::exec_fast_loop(&mut th, &mut vm);
    assert!(matches!(r, super::fast_exec::FastLoopExit::Fallback));
    assert_eq!(vm.steps, 0, "bail không được tiêu thụ/đếm bước");
    assert_eq!(th.locals[1].show(), "0");
    assert_eq!(
        th.iters.last().map(|_| 1).unwrap_or(0),
        1,
        "iterator còn nguyên"
    );
}
