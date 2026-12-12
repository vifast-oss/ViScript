// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — khối mẫu FastOp: nhóm 6/5/4/3/2/1-lệnh (list/set/chuỗi/số học); giữ **nguyên văn** thứ tự ưu tiên.
//! Macro nhận ngữ cảnh qua tham số (macro_rules! hygienic), nội dung văn bản **không đổi**.

macro_rules! thu_mau_ds_so_hoc {
    ($ops:expr, $pc:expr, $n:expr, $code:expr, $decoded:expr, $bw:expr, $in_edges:expr, $ni:expr, $m:expr) => {{
        let ops = $ops;
        let pc: usize = $pc;
        let n: usize = $n;
        let code = $code;
        let decoded = $decoded;
        let bw = $bw;
        let in_edges = $in_edges;
        let no_inner_target = $ni;
        let m = $m;
        let _ = (&code, &decoded, &bw, &in_edges, &no_inner_target, m, n, pc);
        // 6-lệnh
        if pc + 6 <= n && no_inner_target(pc, 6) {
            if let (
                Instr::LoadLocal(src),
                Instr::Const(c1),
                Instr::Bin(BinOp::FloorDiv),
                Instr::Const(c2),
                Instr::Bin(BinOp::Rem),
                store,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(src) {
                    if let (Some(div_c), Some(mod_c), Some(dst)) = (
                        const_int(decoded, c1),
                        const_int(decoded, c2),
                        is_store_local(store),
                    ) {
                        if div_c > 0 && mod_c > 0 {
                            ops[pc] = FastOp::DivRemConstAssign {
                                dst,
                                src,
                                div_c,
                                mod_c,
                                w: sum_w(bw, pc, 6),
                            };
                            continue;
                        }
                    }
                }
            }
            if let (
                Instr::LoadLocal(a),
                Instr::LoadLocal(b),
                Instr::Bin(BinOp::Add),
                Instr::Const(c1),
                Instr::Bin(BinOp::Rem),
                store,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(a) && is_local(b) {
                    if let (Some(mod_c), Some(dst)) =
                        (const_int(decoded, c1), is_store_local(store))
                    {
                        if mod_c > 0 {
                            ops[pc] = FastOp::AddModConstAssign {
                                dst,
                                a,
                                b,
                                mod_c,
                                w: sum_w(bw, pc, 6),
                            };
                            continue;
                        }
                    }
                }
            }
            if let (
                Instr::LoadLocal(list),
                Instr::LoadLocal(val),
                Instr::CallMethod(mi, 1),
                Instr::Assign(list2),
                Instr::LoadLocal(list3),
                Instr::Pop,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(list)
                    && is_local(val)
                    && list == list2
                    && list == list3
                    && const_str(m, mi) == Some("push")
                {
                    ops[pc] = FastOp::ListPushLocal {
                        list,
                        val,
                        len: 6,
                        w: sum_w(bw, pc, 6),
                    };
                    continue;
                }
            }
            if let (
                Instr::LoadLocal(list),
                Instr::Const(ci),
                Instr::CallMethod(mi, 1),
                Instr::Assign(list2),
                Instr::LoadLocal(list3),
                Instr::Pop,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(list)
                    && list == list2
                    && list == list3
                    && const_str(m, mi) == Some("push")
                {
                    if let Some(val) = const_bool(decoded, ci) {
                        ops[pc] = FastOp::ListPushConstBool {
                            list,
                            val,
                            len: 6,
                            w: sum_w(bw, pc, 6),
                        };
                        continue;
                    }
                }
            }
            if let (
                Instr::LoadLocal(a),
                Instr::Const(c1),
                Instr::Bin(BinOp::Rem),
                Instr::Const(c2),
                Instr::Bin(BinOp::Eq),
                Instr::Return,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(a) {
                    if let (Some(mod_c), Some(eq_c)) =
                        (const_int(decoded, c1), const_int(decoded, c2))
                    {
                        if mod_c > 0 {
                            ops[pc] = FastOp::RemLocalConstEqConstRet {
                                a,
                                mod_c,
                                eq_c,
                                w: sum_w(bw, pc, 6),
                            };
                            continue;
                        }
                    }
                }
            }
            if let (
                Instr::LoadLocal(a),
                Instr::LoadLocal(b),
                Instr::Bin(BinOp::Add),
                Instr::LoadLocal(mm),
                Instr::Bin(BinOp::Rem),
                store,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(a) && is_local(b) && is_local(mm) {
                    if let Some(dst) = is_store_local(store) {
                        ops[pc] = FastOp::AddModLocalAssign {
                            dst,
                            a,
                            b,
                            m: mm,
                            w: sum_w(bw, pc, 6),
                        };
                        continue;
                    }
                }
            }
            if let (
                Instr::LoadLocal(src),
                Instr::Const(c1),
                Instr::Bin(BinOp::Mul),
                Instr::Const(c2),
                Instr::Bin(BinOp::Rem),
                store,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(src) {
                    if let (Some(mul_c), Some(mod_c), Some(dst)) = (
                        const_int(decoded, c1),
                        const_int(decoded, c2),
                        is_store_local(store),
                    ) {
                        if mod_c > 0 {
                            ops[pc] = FastOp::MulRemConstAssign {
                                dst,
                                src,
                                mul_c,
                                mod_c,
                                w: sum_w(bw, pc, 6),
                            };
                            continue;
                        }
                    }
                }
            }
            if let (
                Instr::LoadLocal(a),
                Instr::Const(c1),
                Instr::Bin(BinOp::Rem),
                Instr::Const(c2),
                Instr::Bin(BinOp::Eq),
                Instr::JumpIfFalse(d),
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
            ) {
                if is_local(a) {
                    if let (Some(c), Some(0), Some(t)) = (
                        const_int(decoded, c1),
                        const_int(decoded, c2),
                        jump_target(pc + 5, d, n),
                    ) {
                        if c > 0 {
                            ops[pc] = FastOp::RemLocalConstEqZeroJumpFalse {
                                a,
                                c,
                                target: t as u32,
                                w: sum_w(bw, pc, 6),
                            };
                            continue;
                        }
                    }
                }
            }
        }
        // 5-lệnh: `SetListLocalConstBool`
        if pc + 5 <= n && no_inner_target(pc, 5) {
            if let (
                Instr::LoadLocal(list),
                Instr::LoadLocal(idx),
                Instr::Const(ci),
                Instr::Set,
                store,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
            ) {
                if is_local(list) && is_local(idx) && is_store_local(store) == Some(list) {
                    if let Some(val) = const_bool(decoded, ci) {
                        ops[pc] = FastOp::SetListLocalConstBool {
                            list,
                            idx,
                            val,
                            w: sum_w(bw, pc, 5),
                        };
                        continue;
                    }
                }
            }
        }
        // 4-lệnh
        if pc + 4 <= n && no_inner_target(pc, 4) {
            if let (
                Instr::LoadLocal(set),
                Instr::LoadLocal(val),
                Instr::CallMethod(mi, 1),
                Instr::Assign(set2),
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(set) && is_local(val) && set == set2 && const_str(m, mi) == Some("add")
                {
                    ops[pc] = FastOp::SetAddLocal {
                        set,
                        val,
                        w: sum_w(bw, pc, 4),
                    };
                    continue;
                }
            }
            if let (
                Instr::LoadLocal(set),
                Instr::LoadLocal(key),
                Instr::CallMethod(mi, 1),
                Instr::JumpIfFalse(d),
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(set) && is_local(key) && const_str(m, mi) == Some("has") {
                    if let Some(t) = jump_target(pc + 3, d, n) {
                        ops[pc] = FastOp::SetHasLocalJumpFalse {
                            set,
                            key,
                            target: t as u32,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (Instr::LoadLocal(src), Instr::Const(c1), Instr::Bin(BinOp::Rem), store) =
                (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(src) {
                    if let (Some(c), Some(dst)) = (const_int(decoded, c1), is_store_local(store)) {
                        if c > 0 {
                            ops[pc] = FastOp::RemLocalConstAssign {
                                dst,
                                src,
                                c,
                                w: sum_w(bw, pc, 4),
                            };
                            continue;
                        }
                    }
                }
            }
            if let (
                Instr::LoadLocal(a),
                Instr::Const(ci),
                Instr::Bin(BinOp::Sub),
                Instr::Call(callee, 1),
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(a) {
                    if let (Some(c), Some(cf)) =
                        (const_int(decoded, ci), m.funcs.get(callee as usize))
                    {
                        ops[pc] = FastOp::CallLocalSubConst {
                            fi: callee,
                            nlocals: cf.nlocals.max(1),
                            a,
                            c,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (Instr::LoadLocal(src), Instr::Const(ci), Instr::Bin(BinOp::Add), store) =
                (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(src) {
                    if let (Some(c), Some(dst)) = (const_int(decoded, ci), is_store_local(store)) {
                        ops[pc] = FastOp::AddLocalConstAssign {
                            dst,
                            src,
                            c,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                    // **Sóng 116**: `s = s + "text"` — nối tại chỗ, không clone `String`.
                    // Chỉ nhận khi đích trùng nguồn để không phải di chuyển/alias.
                    if is_store_local(store) == Some(src) && const_text(decoded, ci).is_some() {
                        ops[pc] = FastOp::StrAppendConstLocal {
                            dst: src,
                            ci,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (Instr::LoadLocal(a), Instr::LoadLocal(b), Instr::Bin(BinOp::Add), store) =
                (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(a) && is_local(b) {
                    if let Some(dst) = is_store_local(store) {
                        ops[pc] = FastOp::AddLocalLocalAssign {
                            dst,
                            a,
                            b,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (
                Instr::LoadLocal(a),
                Instr::LoadLocal(b),
                Instr::Bin(op),
                Instr::JumpIfFalse(d),
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(a) && is_local(b) {
                    if let (Some(cmp), Some(t)) = (CmpKind::from_bin(op), jump_target(pc + 3, d, n))
                    {
                        ops[pc] = FastOp::CmpLocalLocalJumpFalse {
                            a,
                            b,
                            op: cmp,
                            target: t as u32,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (Instr::LoadLocal(a), Instr::Const(ci), Instr::Bin(op), Instr::JumpIfFalse(d)) =
                (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(a) {
                    if let (Some(c), Some(cmp), Some(t)) = (
                        const_int(decoded, ci),
                        CmpKind::from_bin(op),
                        jump_target(pc + 3, d, n),
                    ) {
                        ops[pc] = FastOp::CmpLocalConstJumpFalse {
                            a,
                            c,
                            op: cmp,
                            target: t as u32,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (
                Instr::LoadLocal(list),
                Instr::LoadLocal(idx),
                Instr::Index,
                Instr::JumpIfFalse(d),
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(list) && is_local(idx) {
                    if let Some(t) = jump_target(pc + 3, d, n) {
                        ops[pc] = FastOp::IndexListLocalJumpFalse {
                            list,
                            idx,
                            target: t as u32,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (
                Instr::LoadLocal(list),
                Instr::LoadLocal(val),
                Instr::CallMethod(mi, 1),
                Instr::Assign(list2),
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(list)
                    && is_local(val)
                    && list == list2
                    && const_str(m, mi) == Some("push")
                {
                    ops[pc] = FastOp::ListPushLocal {
                        list,
                        val,
                        len: 4,
                        w: sum_w(bw, pc, 4),
                    };
                    continue;
                }
            }
            if let (
                Instr::LoadLocal(list),
                Instr::Const(ci),
                Instr::CallMethod(mi, 1),
                Instr::Assign(list2),
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(list) && list == list2 && const_str(m, mi) == Some("push") {
                    if let Some(val) = const_bool(decoded, ci) {
                        ops[pc] = FastOp::ListPushConstBool {
                            list,
                            val,
                            len: 4,
                            w: sum_w(bw, pc, 4),
                        };
                        continue;
                    }
                }
            }
            if let (
                Instr::LoadLocal(a),
                Instr::LoadLocal(b),
                Instr::Bin(BinOp::Mul),
                Instr::Return,
            ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
            {
                if is_local(a) && is_local(b) {
                    ops[pc] = FastOp::MulLocalLocalRet {
                        a,
                        b,
                        w: sum_w(bw, pc, 4),
                    };
                    continue;
                }
            }
        }
        // 3-lệnh
        if pc + 3 <= n && no_inner_target(pc, 3) {
            if let (Instr::LoadLocal(a), Instr::Const(ci), Instr::Bin(BinOp::Sub)) =
                (code[pc], code[pc + 1], code[pc + 2])
            {
                if is_local(a) {
                    if let Some(c) = const_int(decoded, ci) {
                        ops[pc] = FastOp::SubLocalConst {
                            a,
                            c,
                            w: sum_w(bw, pc, 3),
                        };
                        continue;
                    }
                }
            }
            if let (Instr::LoadLocal(a), Instr::Field(field_const), Instr::Return) =
                (code[pc], code[pc + 1], code[pc + 2])
            {
                if is_local(a) && (field_const as usize) < m.consts.len() {
                    ops[pc] = FastOp::FieldLocalRet {
                        a,
                        field_const,
                        w: sum_w(bw, pc, 3),
                    };
                    continue;
                }
            }
        }
        // 2-lệnh
        if pc + 2 <= n && no_inner_target(pc, 2) {
            if let (Instr::LoadLocal(src), store) = (code[pc], code[pc + 1]) {
                if is_local(src) {
                    if let Some(dst) = is_store_local(store) {
                        ops[pc] = FastOp::MoveLocal {
                            dst,
                            src,
                            w: sum_w(bw, pc, 2),
                        };
                        continue;
                    }
                }
            }
            if let (Instr::LoadLocal(src), Instr::Pop) = (code[pc], code[pc + 1]) {
                if is_local(src) {
                    ops[pc] = FastOp::NopLocalPop {
                        src,
                        w: sum_w(bw, pc, 2),
                    };
                    continue;
                }
            }
            if let (Instr::LoadLocal(src), Instr::Return) = (code[pc], code[pc + 1]) {
                if is_local(src) {
                    ops[pc] = FastOp::RetLocal {
                        src,
                        w: sum_w(bw, pc, 2),
                    };
                    continue;
                }
            }
            if let (Instr::Bin(BinOp::Add), Instr::Return) = (code[pc], code[pc + 1]) {
                ops[pc] = FastOp::BinAddRet {
                    w: sum_w(bw, pc, 2),
                };
                continue;
            }
        }
        // 1-lệnh
        match code[pc] {
            Instr::Const(ci) => {
                if let Some(c) = const_int(decoded, ci) {
                    ops[pc] = FastOp::ConstInt {
                        c,
                        w: sum_w(bw, pc, 1),
                    };
                }
            }
            Instr::Jump(d) => {
                if let Some(t) = jump_target(pc, d, n) {
                    ops[pc] = FastOp::Jump {
                        target: t as u32,
                        w: sum_w(bw, pc, 1),
                    };
                }
            }
            _ => {}
        }
    }};
}
