// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — khối mẫu FastOp: stride/ghi global/map/iter/rotate (mẫu nóng vòng lặp); giữ **nguyên văn** thứ tự ưu tiên.
//! Macro nhận ngữ cảnh qua tham số (macro_rules! hygienic), nội dung văn bản **không đổi**.

macro_rules! thu_mau_vong_lap {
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
            // 14-lệnh (Sóng 115): vòng marking `idx` theo bước `step`, đúng shape của `sieve`.
            // Phải đứng trước mọi mẫu 4/5 lệnh để pc đầu vòng không bị bắt lẻ thành
            // `CmpLocalLocalJumpFalse`/`SetListLocalConstBool`.
            if pc + 14 <= n && no_inner_target(pc, 14) {
                if let (
                    Instr::LoadLocal(idx),
                    Instr::LoadLocal(limit),
                    Instr::Bin(BinOp::Le),
                    Instr::JumpIfFalse(d_exit),
                    Instr::LoadLocal(list),
                    Instr::LoadLocal(idx2),
                    Instr::Const(ci),
                    Instr::Set,
                    store1,
                    Instr::LoadLocal(idx3),
                    Instr::LoadLocal(step),
                    Instr::Bin(BinOp::Add),
                    store2,
                    Instr::Jump(d_back),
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
                    code[pc + 11],
                    code[pc + 12],
                    code[pc + 13],
                ) {
                    if is_local(idx)
                        && is_local(limit)
                        && is_local(list)
                        && is_local(idx2)
                        && is_local(idx3)
                        && is_local(step)
                        && idx == idx2
                        && idx == idx3
                        && is_store_local(store1) == Some(list)
                        && is_store_local(store2) == Some(idx)
                        && jump_target(pc + 3, d_exit, n) == Some(pc + 14)
                        && jump_target(pc + 13, d_back, n) == Some(pc)
                        // **Sóng 115** — bốn biến phải khác ô: `exec` cache `limit`/`step`
                        // ngoài vòng nên mọi alias (kể cả `list` bị ghi đè thành list ở
                        // `Assign(list)`) sẽ lệch ngữ nghĩa đường chuẩn.
                        && list != idx
                        && list != limit
                        && list != step
                        && idx != limit
                        && idx != step
                        && limit != step
                    {
                        if let Some(val) = const_bool(decoded, ci) {
                            ops[pc] = FastOp::SetListStrideConstBool {
                                list,
                                idx,
                                limit,
                                step,
                                val,
                                w: sum_w(bw, pc, 14),
                                w_exit: sum_w(bw, pc, 4),
                            };
                            continue;
                        }
                    }
                }
            }
            // **ST-866** — 13-lệnh `while idx < limit: set = set.add(idx); idx = idx + 1`
            // (shape `set_ops`): gộp trọn vòng vào `SetAddIncLoop`; đứng trước mẫu 4/5 lệnh
            // để pc đầu vòng không bị bắt lẻ thành `CmpLocal...`/`SetAddLocal`.
            if pc + 13 <= n && no_inner_target(pc, 13) {
                if let (
                    Instr::LoadLocal(idx),
                    lim_ins,
                    Instr::Bin(BinOp::Lt),
                    Instr::JumpIfFalse(d_exit),
                    Instr::LoadLocal(set),
                    Instr::LoadLocal(val),
                    Instr::CallMethod(mi, 1),
                    Instr::Assign(set2),
                    Instr::LoadLocal(idx2),
                    Instr::Const(c1),
                    Instr::Bin(BinOp::Add),
                    store_idx,
                    Instr::Jump(d_back),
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
                    code[pc + 11],
                    code[pc + 12],
                ) {
                    let limit_ok = match lim_ins {
                        Instr::LoadLocal(l) if is_local(l) => Some((l, None)),
                        Instr::Const(ci) => const_int(decoded, ci).map(|c| (0, Some(c))),
                        _ => None,
                    };
                    if let Some((limit, limit_const)) = limit_ok {
                        let oss_khac = match limit_const {
                            Some(_) => set != idx,
                            None => set != idx && set != limit && idx != limit,
                        };
                        if is_local(idx)
                            && is_local(set)
                            && is_local(val)
                            && is_local(idx2)
                            && val == idx
                            && idx2 == idx
                            && set2 == set
                            && oss_khac
                            && is_store_local(store_idx) == Some(idx)
                            && const_int(decoded, c1) == Some(1)
                            && const_str(m, mi) == Some("add")
                            && jump_target(pc + 3, d_exit, n) == Some(pc + 13)
                            && jump_target(pc + 12, d_back, n) == Some(pc)
                        {
                            ops[pc] = FastOp::SetAddIncLoop {
                                set,
                                idx,
                                limit,
                                limit_const,
                                w: sum_w(bw, pc, 13),
                                w_exit: sum_w(bw, pc, 4),
                            };
                            continue;
                        }
                    }
                }
            }
            // **ST-866** — 18-lệnh `while idx < limit: if set.has(idx) { count += 1 };
            // idx += 1` (shape `set_ops`). Có hai cạnh nội bộ vào pc+13 (JumpIfFalse(pc+7)
            // và Jump(pc+12)) nên kiểm `in_edges` thủ công thay `no_inner_target`.
            if pc + 18 <= n {
                let ok_edges = (1..18).all(|k| {
                    if k == 13 {
                        in_edges[pc + k] == 2
                    } else {
                        in_edges[pc + k] == 0
                    }
                });
                if ok_edges {
                    if let (
                        Instr::LoadLocal(idx),
                        lim_ins,
                        Instr::Bin(BinOp::Lt),
                        Instr::JumpIfFalse(d_exit),
                        Instr::LoadLocal(set),
                        Instr::LoadLocal(key),
                        Instr::CallMethod(mi, 1),
                        Instr::JumpIfFalse(d_hit),
                        Instr::LoadLocal(count),
                        Instr::Const(c1),
                        Instr::Bin(BinOp::Add),
                        Instr::Assign(count2),
                        Instr::Jump(d_join),
                        Instr::LoadLocal(idx2),
                        Instr::Const(c2),
                        Instr::Bin(BinOp::Add),
                        store_idx,
                        Instr::Jump(d_back),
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
                        code[pc + 11],
                        code[pc + 12],
                        code[pc + 13],
                        code[pc + 14],
                        code[pc + 15],
                        code[pc + 16],
                        code[pc + 17],
                    ) {
                        let limit_ok = match lim_ins {
                            Instr::LoadLocal(l) if is_local(l) => Some((l, 0i64)),
                            Instr::Const(ci) => const_int(decoded, ci)
                                .map(|c| (u16::MAX, c)),
                            _ => None,
                        };
                        if let Some((limit, limit_const)) = limit_ok {
                            let limit_hang = limit == u16::MAX;
                            let oss_khac = if limit_hang {
                                set != idx && set != count && idx != count
                            } else {
                                set != idx
                                    && set != count
                                    && set != limit
                                    && idx != count
                                    && idx != limit
                                    && count != limit
                            };
                            if is_local(idx)
                                && is_local(set)
                                && is_local(key)
                                && is_local(count)
                                && is_local(idx2)
                                && key == idx
                                && idx2 == idx
                                && count2 == count
                                && oss_khac
                                && is_store_local(store_idx) == Some(idx)
                                && const_int(decoded, c1) == Some(1)
                                && const_int(decoded, c2) == Some(1)
                                && const_str(m, mi) == Some("has")
                                && jump_target(pc + 3, d_exit, n) == Some(pc + 18)
                                && jump_target(pc + 7, d_hit, n) == Some(pc + 13)
                                && jump_target(pc + 12, d_join, n) == Some(pc + 13)
                                && jump_target(pc + 17, d_back, n) == Some(pc)
                            {
                                ops[pc] = FastOp::SetHasIncCountLoop {
                                    set,
                                    idx,
                                    limit,
                                    count,
                                    limit_const,
                                    w_hit: sum_w(bw, pc, 18),
                                    w_miss: sum_w(bw, pc, 8) + sum_w(bw, pc + 13, 5),
                                    w_exit: sum_w(bw, pc, 4),
                                };
                                continue;
                            }
                        }
                    }
                }
            }
            // **ST-538 F1 (VD-631)** — 9-lệnh ghi `xs[i] = xs[i] + c` với `xs` ô **global**
            // (`GLOBAL_SLOT_BASE + k`): gộp 9 dispatch thành 1, cập nhật tại chỗ qua
            // `Rc::make_mut` trên slot global. Mọi lỗi ⇒ bail, chạy lại 9 lệnh gốc.
            if pc + 9 <= n && no_inner_target(pc, 9) {
                if let (
                    Instr::LoadLocal(g1),
                    Instr::LoadLocal(idx1),
                    Instr::LoadLocal(g2),
                    Instr::LoadLocal(idx2),
                    Instr::Index,
                    Instr::Const(ci),
                    Instr::Bin(BinOp::Add),
                    Instr::Set,
                    store,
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
                ) {
                    let luu_g = matches!(store, Instr::Assign(s) | Instr::StoreLocal(s) if s == g1);
                    if g1 == g2 && g1 >= GLOBAL_SLOT_BASE && is_local(idx1) && idx1 == idx2 && luu_g
                    {
                        if let Some(ci) = const_int(decoded, ci) {
                            ops[pc] = FastOp::IncGlobalListIndexLocalConst {
                                list: g1,
                                idx: idx1,
                                c: ci,
                                w: sum_w(bw, pc, 9),
                            };
                            continue;
                        }
                    }
                }
            }
            // **ST-559b F7 (VD-640)** — 13 lệnh `acc += m[str(k)] ?? def`; map/acc có thể
            // là **global** (opt-bench), `k` local int. Hai nhảy nội bộ pc+6→pc+9 và
            // pc+8→pc+11 nên kiểm `in_edges` thủ công.
            if pc + 13 <= n {
                if let (
                    Instr::LoadLocal(acc),
                    Instr::LoadLocal(map),
                    Instr::LoadLocal(key),
                    Instr::Interp(1),
                    Instr::CallMethod(mi, 1),
                    Instr::Dup,
                    Instr::JumpIfNone(3),
                    Instr::UnwrapOpt,
                    Instr::Jump(3),
                    Instr::Pop,
                    Instr::Const(cd),
                    Instr::Bin(BinOp::Add),
                    store,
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
                    code[pc + 11],
                    code[pc + 12],
                ) {
                    let luu = matches!(store, Instr::Assign(s) | Instr::StoreLocal(s) if s == acc);
                    let ok_edges = (1..=8).all(|d| in_edges[pc + d] == 0)
                        && in_edges[pc + 9] == 1
                        && in_edges[pc + 10] == 0
                        && in_edges[pc + 11] == 1
                        && in_edges[pc + 12] == 0;
                    if ok_edges && luu && is_local(key) && const_str(m, mi) == Some("get") {
                        if let Some(def) = const_int(decoded, cd) {
                            let w_base = sum_w(bw, pc, 5);
                            let w_hit = w_base
                                .saturating_add(sum_w(bw, pc + 5, 4))
                                .saturating_add(sum_w(bw, pc + 11, 2));
                            let w_miss = w_base
                                .saturating_add(sum_w(bw, pc + 5, 2))
                                .saturating_add(sum_w(bw, pc + 9, 4));
                            ops[pc] = FastOp::MapGetInterpAddAssignToSlot {
                                map,
                                key,
                                acc,
                                map_global: map >= GLOBAL_SLOT_BASE,
                                acc_global: acc >= GLOBAL_SLOT_BASE,
                                def,
                                w_hit,
                                w_miss,
                            };
                            continue;
                        }
                    }
                }
            }
            // **ST-559 F6 (VD-639)** — 18 lệnh: `const key = prefix + str(x % n);`
            // `acc += m.get(key) ?? def` (map_lookup). Hai nhảy nội bộ pc+11→pc+14 và
            // pc+13→pc+16 nên kiểm `in_edges` thủ công; mọi slot phải local.
            if pc + 18 <= n {
                if let (
                    Instr::Const(ci),
                    Instr::LoadLocal(x),
                    Instr::LoadLocal(dem),
                    Instr::Bin(BinOp::Rem),
                    Instr::Interp(2),
                    Instr::StoreLocal(key),
                    Instr::LoadLocal(acc),
                    Instr::LoadLocal(map),
                    Instr::LoadLocal(key2),
                    Instr::CallMethod(mi, 1),
                    Instr::Dup,
                    Instr::JumpIfNone(3),
                    Instr::UnwrapOpt,
                    Instr::Jump(3),
                    Instr::Pop,
                    Instr::Const(cd),
                    Instr::Bin(BinOp::Add),
                    store,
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
                    code[pc + 11],
                    code[pc + 12],
                    code[pc + 13],
                    code[pc + 14],
                    code[pc + 15],
                    code[pc + 16],
                    code[pc + 17],
                ) {
                    let luu = matches!(store, Instr::Assign(s) | Instr::StoreLocal(s) if s == acc);
                    let ok_edges = (1..=13).all(|d| in_edges[pc + d] == 0)
                        && in_edges[pc + 14] == 1
                        && in_edges[pc + 15] == 0
                        && in_edges[pc + 16] == 1
                        && in_edges[pc + 17] == 0;
                    if ok_edges
                        && luu
                        && key2 == key
                        // **ST-573 (VD-649)**: đường chuẩn ghi `key` trước khi đọc map/acc;
                        // nếu `key` trùng slot thì thứ tự quan trọng ⇒ không fuse.
                        && key != map
                        && key != acc
                        && is_local(x)
                        && is_local(dem)
                        && is_local(key)
                        && is_local(map)
                        && is_local(acc)
                        && const_str(m, mi) == Some("get")
                    {
                        if let Some(def) = const_int(decoded, cd) {
                            let w_base = sum_w(bw, pc, 11);
                            let w_hit = w_base
                                .saturating_add(sum_w(bw, pc + 11, 3))
                                .saturating_add(sum_w(bw, pc + 16, 2));
                            let w_miss = w_base
                                .saturating_add(sum_w(bw, pc + 11, 1))
                                .saturating_add(sum_w(bw, pc + 14, 4));
                            ops[pc] = FastOp::MapGetInterpRemAddAssignToSlot {
                                x,
                                n: dem,
                                key,
                                map,
                                acc,
                                ci,
                                def,
                                w_hit,
                                w_miss,
                            };
                            continue;
                        }
                    }
                }
            }
            // 9-lệnh: `LoadLocal(m); LoadLocal(k); CallMethod("get",1); Dup; JumpIfNone(3);
            // UnwrapOpt; Jump(3); Pop; ConstInt(def)` (chỉ có 1 cạnh nội bộ vào pc+7).
            if pc + 9 <= n {
                if let (
                    Instr::LoadLocal(map),
                    Instr::LoadLocal(key),
                    Instr::CallMethod(mi, 1),
                    Instr::Dup,
                    Instr::JumpIfNone(3),
                    Instr::UnwrapOpt,
                    Instr::Jump(3),
                    Instr::Pop,
                    Instr::Const(ci),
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
                ) {
                    let ok_edges = in_edges[pc + 1] == 0
                        && in_edges[pc + 2] == 0
                        && in_edges[pc + 3] == 0
                        && in_edges[pc + 4] == 0
                        && in_edges[pc + 5] == 0
                        && in_edges[pc + 6] == 0
                        && in_edges[pc + 7] == 1
                        && in_edges[pc + 8] == 0;
                    if ok_edges && is_local(map) && is_local(key) && const_str(m, mi) == Some("get")
                    {
                        if let Some(def) = const_int(decoded, ci) {
                            let w_base = sum_w(bw, pc, 5);
                            let w_hit = w_base.saturating_add(sum_w(bw, pc + 5, 2));
                            let w_miss = w_base.saturating_add(sum_w(bw, pc + 7, 2));
                            ops[pc] = FastOp::MapGetCoalesceInt {
                                map,
                                key,
                                def,
                                w_hit,
                                w_miss,
                            };
                            continue;
                        }
                    }
                }
            }
            // **ST-550 F2 (VD-633)** — 6-lệnh `acc = acc + xs[i]` (nhánh đọc listbench):
            // `list`/`acc` local hoặc global, `idx` local; chỉ đọc list nên 0 COW.
            if pc + 6 <= n && no_inner_target(pc, 6) {
                if let (
                    Instr::LoadLocal(acc),
                    Instr::LoadLocal(list),
                    Instr::LoadLocal(idx),
                    Instr::Index,
                    Instr::Bin(BinOp::Add),
                    store,
                ) = (
                    code[pc],
                    code[pc + 1],
                    code[pc + 2],
                    code[pc + 3],
                    code[pc + 4],
                    code[pc + 5],
                ) {
                    let luu = matches!(store, Instr::Assign(s) | Instr::StoreLocal(s) if s == acc);
                    if is_local(idx) && luu {
                        ops[pc] = FastOp::AddListIndexToSlot {
                            list,
                            idx,
                            acc,
                            list_global: list >= GLOBAL_SLOT_BASE,
                            acc_global: acc >= GLOBAL_SLOT_BASE,
                            w: sum_w(bw, pc, 6),
                        };
                        continue;
                    }
                }
            }
            // **ST-575 F10 (VD-650)** — 2 lệnh `for x in range: ...` (opt-bench):
            // `IterNext` vốn không có FastOp nên mỗi vòng phải thoát vòng fast.
            // Chỉ fuse `IterNext; StoreLocal` khi range không âm (exec kiểm); 4 lệnh
            // `LoadLocal; Const; Rem; StoreLocal` sau đó do `RemLocalConstAssign` lo.
            if pc + 2 <= n && no_inner_target(pc, 2) {
                if let (Instr::IterNext(_), store_s) = (code[pc], code[pc + 1]) {
                    if let Some(s_dst) = is_store_local(store_s) {
                        ops[pc] = FastOp::IterNextStoreLocal {
                            s_dst,
                            w: sum_w(bw, pc, 2),
                        };
                        continue;
                    }
                }
            }
            // **ST-570 F8 (VD-648)** — 4 lệnh `a = b; b = t` (fib_iter): đọc cả hai nguồn
            // trước khi ghi nên an toàn cả khi slot chồng nhau; chỉ local, không nhảy vào giữa.
            if pc + 4 <= n && no_inner_target(pc, 4) {
                if let (Instr::LoadLocal(b_src), store_a, Instr::LoadLocal(t_src), store_b) =
                    (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
                {
                    if let (Some(a_dst), Some(b_dst)) =
                        (is_store_local(store_a), is_store_local(store_b))
                    {
                        // Chỉ fuse khi nguồn local và `t_src != a_dst` (đường chuẩn đọc `t`
                        // **sau** khi ghi `a`; trùng slot thì thứ tự quan trọng).
                        if is_local(b_src) && is_local(t_src) && t_src != a_dst {
                            ops[pc] = FastOp::RotateLocalAssign {
                                b_src,
                                a_dst,
                                t_src,
                                b_dst,
                                w: sum_w(bw, pc, 4),
                            };
                            continue;
                        }
                    }
                }
            }
    }};
}
