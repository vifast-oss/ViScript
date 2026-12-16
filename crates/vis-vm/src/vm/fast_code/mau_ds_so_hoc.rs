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
        // 11-lệnh **ST-867**: `f(x) = if x < c { x } else { f(x - 1) ... }` (base-case +
        // self-call đầu trong một dispatch). Hai cạnh nội bộ vào pc+7 (JumpIfFalse pc+3
        // và Jump chết pc+6) nên kiểm `in_edges` thủ công thay `no_inner_target`.
        if pc + 11 <= n {
            let ok_edges = (1..11).all(|k| {
                if k == 7 {
                    in_edges[pc + k] == 2
                } else {
                    in_edges[pc + k] == 0
                }
            });
            if ok_edges {
                if let (
                    Instr::LoadLocal(a),
                    Instr::Const(ci),
                    Instr::Bin(op),
                    Instr::JumpIfFalse(d_exit),
                    Instr::LoadLocal(src),
                    Instr::Return,
                    Instr::Jump(d_dead),
                    Instr::LoadLocal(call_a),
                    Instr::Const(ci1),
                    Instr::Bin(BinOp::Sub),
                    Instr::Call(callee, 1),
                ) = (
                    code[pc],
                    code[pc + 1],
                    code[pc + 2],
                    code[pc + 3],
                    code[pc + 4],
                    code[pc + 5],
                    code[pc + 6],
                    code[pc + 7],
                    code[pc + 8],
                    code[pc + 9],
                    code[pc + 10],
                ) {
                    if is_local(a)
                        && src == a
                        && call_a == a
                        && jump_target(pc + 3, d_exit, n) == Some(pc + 7)
                        && jump_target(pc + 6, d_dead, n) == Some(pc + 7)
                    {
                        if let (Some(c), Some(1), Some(cmp), Some(cf)) = (
                            const_int(decoded, ci),
                            const_int(decoded, ci1),
                            CmpKind::from_bin(op),
                            m.funcs.get(callee as usize),
                        ) {
                            ops[pc] = FastOp::CmpLocalConstRetLocalOrCallSub1 {
                                a,
                                c,
                                op: cmp,
                                callee,
                                nlocals: cf.nlocals.max(1),
                                w_true: sum_w(bw, pc, 6),
                                w_false: sum_w(bw, pc, 4) + sum_w(bw, pc + 7, 4),
                            };
                            continue;
                        }
                    }
                }
            }
        }
        // 8-lệnh: **ST-863c** — `join(split(s, sep1), sep2)` khi sep1 const không rỗng.
        // Ô `parts` không bao giờ được đọc ở nơi khác (hoặc bị ghi đè trước lần đọc kế,
        // và không MakeClosure chen giữa) ⇒ tránh vật chất hoá `list[str]` 17 phần tử.
        if pc + 8 <= n && no_inner_target(pc, 8) {
            if let (
                Instr::LoadLocal(src),
                Instr::Const(sep1_ci),
                Instr::CallBuiltin(split_ci, 2),
                parts_store,
                Instr::LoadLocal(parts_load),
                Instr::Const(sep2_ci),
                Instr::CallBuiltin(join_ci, 2),
                dst_store,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
                code[pc + 5],
                code[pc + 6],
                code[pc + 7],
            ) {
                if is_local(src)
                    && const_str(m, split_ci) == Some("std/str.split")
                    && const_str(m, join_ci) == Some("std/str.join")
                    && const_text(decoded, sep1_ci).is_some()
                    && const_text(decoded, sep2_ci).is_some()
                    && is_store_local(parts_store).is_some()
                    && parts_load == is_store_local(parts_store).unwrap_or(u16::MAX)
                    && is_local(parts_load)
                {
                    let parts = parts_load;
                    if let Some(dst) = is_store_local(dst_store) {
                        let mut ok = dst == parts || src != parts;
                        if ok && dst != parts {
                            // Quét sau mẫu: gặp đọc `parts` ⇒ không gộp; gặp ghi đè ⇒ an toàn;
                            // gặp MakeClosure trước khi ghi đè ⇒ closure có thể snapshots list ⇒ bail.
                            let mut j = pc + 8;
                            while j < n {
                                match code[j] {
                                    Instr::LoadLocal(s) if s == parts => {
                                        ok = false;
                                        break;
                                    }
                                    Instr::StoreLocal(s)
                                    | Instr::Assign(s)
                                    | Instr::BindLocal(s)
                                        if s == parts =>
                                    {
                                        break;
                                    }
                                    Instr::MakeClosure(..) => {
                                        ok = false;
                                        break;
                                    }
                                    _ => {}
                                }
                                j += 1;
                            }
                        }
                        if ok {
                            ops[pc] = FastOp::StrSplitJoinLocalConstAssign {
                                src,
                                dst,
                                sep1_ci,
                                sep2_ci,
                                w: sum_w(bw, pc, 8),
                            };
                            continue;
                        }
                    }
                }
            }
        }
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
            // **ST-863b**: `s = str.replace(s, from_const, to_const)` — gộp CallBuiltin std
            // với hai hằng Str đã giải mã, chạy thẳng trên mượn local (0 clone đối số).
            if let (
                Instr::LoadLocal(src),
                Instr::Const(from_ci),
                Instr::Const(to_ci),
                Instr::CallBuiltin(ci, 3),
                store,
            ) = (
                code[pc],
                code[pc + 1],
                code[pc + 2],
                code[pc + 3],
                code[pc + 4],
            ) {
                if is_local(src)
                    && const_str(m, ci) == Some("std/str.replace")
                    && const_text(decoded, from_ci).is_some()
                    && const_text(decoded, to_ci).is_some()
                {
                    if let Some(dst) = is_store_local(store) {
                        ops[pc] = FastOp::StrReplaceLocalConstAssign {
                            src,
                            dst,
                            from_ci,
                            to_ci,
                            w: sum_w(bw, pc, 5),
                        };
                        continue;
                    }
                }
            }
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
            // **ST-863a**: `s = str.trim(s)` / `s = str.char_count(s)` — gộp `CallBuiltin` std
            // chỉ-đọc 1 đối số thành FastOp (mượn local, không clone đối số/không thoát vòng fast).
            if let (Instr::LoadLocal(src), Instr::CallBuiltin(ci, 1), store) =
                (code[pc], code[pc + 1], code[pc + 2])
            {
                if is_local(src) {
                    if let Some(dst) = is_store_local(store) {
                        let char_count = match const_str(m, ci) {
                            Some("std/str.trim") => Some(false),
                            Some("std/str.char_count") => Some(true),
                            _ => None,
                        };
                        if let Some(char_count) = char_count {
                            ops[pc] = FastOp::StrUnaryLocalAssign {
                                src,
                                dst,
                                char_count,
                                w: sum_w(bw, pc, 3),
                            };
                            continue;
                        }
                    }
                }
            }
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
