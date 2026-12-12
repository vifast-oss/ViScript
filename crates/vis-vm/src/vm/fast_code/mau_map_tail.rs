// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — khối mẫu FastOp: map index rem-assign + tail `?? const`; giữ **nguyên văn** thứ tự ưu tiên.
//! Macro nhận ngữ cảnh qua tham số (macro_rules! hygienic), nội dung văn bản **không đổi**.

macro_rules! thu_mau_map_tail {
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
            // **ST-558 F5 (VD-638)** — gộp 10 lệnh `acc += m[prefix + str(idx % c)]`
            // (mapbench). Chỉ fuse khi mọi slot là local và không có nhảy vào giữa;
            // miss map / khoá không phải int / tràn / `c <= 0` / idx âm ⇒ exec bail về
            // đường chuẩn từ `pc` nên giữ nguyên trap `VS0503`/`VS0507` byte-for-byte.
            if pc + 10 <= n && no_inner_target(pc, 10) {
                if let (
                    Instr::LoadLocal(acc1),
                    Instr::LoadLocal(map),
                    Instr::Const(ci),
                    Instr::LoadLocal(idx),
                    Instr::Const(ck),
                    Instr::Bin(BinOp::Rem),
                    Instr::Interp(2),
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
                    code[pc + 6],
                    code[pc + 7],
                    code[pc + 8],
                    code[pc + 9],
                ) {
                    let luu = matches!(store, Instr::Assign(s) | Instr::StoreLocal(s) if s == acc1);
                    if luu && is_local(map) && is_local(idx) {
                        if let Some(c) = const_int(decoded, ck) {
                            ops[pc] = FastOp::AddMapIndexInterpRemAssignToSlot {
                                map,
                                idx,
                                acc: acc1,
                                ci,
                                c,
                                w: sum_w(bw, pc, 10),
                            };
                            continue;
                        }
                    }
                }
            }
            // **ST-556 F4 (VD-636)** — tail `x ?? const`: thay Option trên đỉnh ngăn xếp.
            // Hai nhảy nội bộ (pc+1 → pc+4, pc+3 → pc+6) nên kiểm `in_edges` thủ công
            // thay `no_inner_target` (giống mẫu MapGetCoalesceInt).
            if pc + 6 <= n {
                if let (
                    Instr::Dup,
                    Instr::JumpIfNone(d1),
                    Instr::UnwrapOpt,
                    Instr::Jump(d2),
                    Instr::Pop,
                    Instr::Const(ci),
                ) = (
                    code[pc],
                    code[pc + 1],
                    code[pc + 2],
                    code[pc + 3],
                    code[pc + 4],
                    code[pc + 5],
                ) {
                    let ok_edges = in_edges[pc + 1] == 0
                        && in_edges[pc + 2] == 0
                        && in_edges[pc + 3] == 0
                        && in_edges[pc + 4] == 1
                        && in_edges[pc + 5] == 0
                        && jump_target(pc + 1, d1, n) == Some(pc + 4)
                        && jump_target(pc + 3, d2, n) == Some(pc + 6);
                    if ok_edges {
                        if let Some(ci) = const_int(decoded, ci) {
                            ops[pc] = FastOp::UnwrapOrConstInt {
                                c: ci,
                                w: sum_w(bw, pc, 6),
                            };
                            continue;
                        }
                    }
                }
            }
    }};
}
