// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — nhóm `fastop_map` (tách từ `vm/tests.rs`, chỉ di chuyển mã).

use super::common::*;
use crate::vm::*;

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
    let out = crate::vm::fast_exec::exec_fast_loop(&mut th, &mut vm);
    let v = match out {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        crate::vm::fast_exec::FastLoopExit::Fallback => {
            th.exec(&mut vm).expect("fallback phải chạy được")
        }
        crate::vm::fast_exec::FastLoopExit::Trap(_) => panic!("trap bất ngờ"),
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
    let out2 = crate::vm::fast_exec::exec_fast_loop(&mut th2, &mut vm);
    let v2 = match out2 {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        crate::vm::fast_exec::FastLoopExit::Fallback => {
            th2.exec(&mut vm).expect("fallback phải chạy được")
        }
        crate::vm::fast_exec::FastLoopExit::Trap(_) => panic!("trap bất ngờ"),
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
    let out3 = crate::vm::fast_exec::exec_fast_loop(&mut th3, &mut vm);
    let v3 = match out3 {
        crate::vm::fast_exec::FastLoopExit::ReturnRoot(v) => v,
        crate::vm::fast_exec::FastLoopExit::Fallback => {
            th3.exec(&mut vm).expect("fallback phải chạy được")
        }
        crate::vm::fast_exec::FastLoopExit::Trap(_) => panic!("trap bất ngờ"),
    };
    assert!(matches!(v3, Value::Int(7)));
}
