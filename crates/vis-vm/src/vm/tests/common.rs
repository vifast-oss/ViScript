// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — helper dùng chung của `vm::tests` (tách từ `vm/tests.rs`).

use crate::vm::*;

pub(super) use std::cell::RefCell;
pub(super) use std::rc::Rc;
pub(super) use vis_core::value::VmFunc;

pub(super) fn vm() -> Vm<'static> {
    static M: std::sync::OnceLock<Module> = std::sync::OnceLock::new();
    let m = M.get_or_init(|| Module {
        version: vis_bytecode::VERSION,
        source_hash: [0u8; vis_bytecode::HASH_LEN],
        consts: vec![],
        funcs: vec![vis_bytecode::Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 0,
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
    });
    Vm::new(m, "")
}

pub(super) fn trap(e: Abort) -> String {
    match e {
        Abort::Trap(t) => {
            assert_eq!(t.code.short, "VS0501");
            t.msg
        }
        _ => panic!("expected runtime trap"),
    }
}

pub(crate) fn vm_with_funcs(
    funcs: Vec<vis_bytecode::Func>,
    consts: Vec<vis_bytecode::Const>,
) -> Vm<'static> {
    let m = Box::leak(Box::new(Module {
        version: vis_bytecode::VERSION,
        source_hash: [0u8; vis_bytecode::HASH_LEN],
        consts,
        funcs,
        entry: 0,
    }));
    Vm::new(m, "")
}

pub(crate) fn f(name: &str, nlocals: u16, code: Vec<Instr>) -> vis_bytecode::Func {
    let spans = vec![
        vis_bytecode::Span {
            start: 0,
            end: 0,
            file_id: 0
        };
        code.len()
    ];
    vis_bytecode::Func {
        name: name.into(),
        arity: 0,
        nparams: 0,
        nlocals,
        max_stack: 8,
        code,
        spans,
    }
}
