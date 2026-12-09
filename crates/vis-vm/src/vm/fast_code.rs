// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-419a (VD-501)** — lớp superinstructions nội bộ trong RAM (`FastOp`) cho `vis-vm`.
//!
//! ## Hợp đồng an toàn & tương đương toán học 100%
//! - **0 đổi VBC1 `VERSION = 2`**, **0 `unsafe`**, **0 dep Cargo mới**: chỉ biên dịch 1 pass
//!   trong RAM từ `f.code` + `decoded_consts` + `budget_fast_w` ở `Vm::new` / `budget_enable`.
//! - **Tôn trọng tuyệt đối jump targets**: không bao giờ gộp vượt qua một `pc` là đích nhảy của
//!   bất kỳ lệnh nhảy nào từ bên ngoài chuỗi.
//! - **Exact `steps` / `budget` / `deadline` / `MAX_FRAMES`**:
//!   - Mỗi `FastOp` lưu đúng số lệnh gốc đã gộp (`len`) và tổng trọng số phí (`w`).
//!   - Nếu `vm.steps + len > vm.safety_fuel`, hoặc `w > vm.budget_remaining`, hoặc chạm ranh giới
//!     kiểm `deadline` (mỗi 4.096 bước khi `deadline.is_some()`), hoặc sai kiểu / tràn số / chỉ số
//!     ngoài biên / đụng `MAX_FRAMES` ⇒ trả `false` để `Th::exec` **rơi về `orig_pc` chạy từng
//!     lệnh gốc `Instr` chuẩn**, giữ nguyên mã trap, thông điệp và `Span` byte-for-byte.
//!   - Chỉ kích hoạt khi `vm.fast_code_ok` (không trace, không quota, không worker, không async
//!     method loop).

use vis_bytecode::{Instr, Module, GLOBAL_SLOT_BASE};
use vis_core::value::Value;
use vis_hir::hir::BinOp;

#[derive(Clone, Copy, Debug)]
pub(crate) enum CmpKind {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
}

impl CmpKind {
    fn from_bin(op: BinOp) -> Option<Self> {
        Some(match op {
            BinOp::Lt => Self::Lt,
            BinOp::Le => Self::Le,
            BinOp::Gt => Self::Gt,
            BinOp::Ge => Self::Ge,
            BinOp::Eq => Self::Eq,
            BinOp::Ne => Self::Ne,
            _ => return None,
        })
    }

    #[inline(always)]
    pub(crate) fn eval(self, a: i64, b: i64) -> bool {
        match self {
            Self::Lt => a < b,
            Self::Le => a <= b,
            Self::Gt => a > b,
            Self::Ge => a >= b,
            Self::Eq => a == b,
            Self::Ne => a != b,
        }
    }
}

/// Superinstruction dựng sẵn tại vị trí `orig_pc` trong hàm.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FastOp {
    None,
    /// `Const(i)` có giá trị `Int(c)` (1 lệnh).
    ConstInt {
        c: i64,
        w: u32,
    },
    /// `LoadLocal(src); Assign|StoreLocal(dst)` (2 lệnh).
    MoveLocal {
        dst: u16,
        src: u16,
        w: u32,
    },
    /// `LoadLocal(src); Pop` (2 lệnh, thường sinh sau `xs.push(...)`).
    NopLocalPop {
        src: u16,
        w: u32,
    },
    /// `LoadLocal(src); Return` (2 lệnh).
    RetLocal {
        src: u16,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(Sub)` (3 lệnh).
    SubLocalConst {
        a: u16,
        c: i64,
        w: u32,
    },
    /// `LoadLocal(src); ConstInt(c); Bin(Add); Assign|StoreLocal(dst)` (4 lệnh).
    AddLocalConstAssign {
        dst: u16,
        src: u16,
        c: i64,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(Add); Assign|StoreLocal(dst)` (4 lệnh).
    AddLocalLocalAssign {
        dst: u16,
        a: u16,
        b: u16,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(Add); LoadLocal(m); Bin(Rem); Assign|StoreLocal(dst)` (6 lệnh).
    AddModLocalAssign {
        dst: u16,
        a: u16,
        b: u16,
        m: u16,
        w: u32,
    },
    /// `LoadLocal(src); ConstInt(mul_c); Bin(Mul); ConstInt(mod_c); Bin(Rem); Assign|StoreLocal(dst)` (6 lệnh).
    MulRemConstAssign {
        dst: u16,
        src: u16,
        mul_c: i64,
        mod_c: i64,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(cmp); JumpIfFalse(d)` (4 lệnh).
    CmpLocalLocalJumpFalse {
        a: u16,
        b: u16,
        op: CmpKind,
        target: u32,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(cmp); JumpIfFalse(d)` (4 lệnh).
    CmpLocalConstJumpFalse {
        a: u16,
        c: i64,
        op: CmpKind,
        target: u32,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(Rem); ConstInt(0); Bin(Eq); JumpIfFalse(d)` (6 lệnh).
    RemLocalConstEqZeroJumpFalse {
        a: u16,
        c: i64,
        target: u32,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(c); Bin(Sub); Call(fi, 1)` (4 lệnh).
    CallLocalSubConst {
        fi: u32,
        nlocals: u16,
        a: u16,
        c: i64,
        w: u32,
    },
    /// `LoadLocal(list); LoadLocal(idx); Index; JumpIfFalse(d)` (4 lệnh).
    IndexListLocalJumpFalse {
        list: u16,
        idx: u16,
        target: u32,
        w: u32,
    },
    /// `LoadLocal(list); LoadLocal(idx); ConstBool(val); Set; Assign|StoreLocal(list)` (5 lệnh).
    SetListLocalConstBool {
        list: u16,
        idx: u16,
        val: bool,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(set); LoadLocal(val); CallMethod("add",1);
    /// Assign|StoreLocal(set)` (4 lệnh): chèn tại chỗ qua `Rc::make_mut` (0 `Vec` đối số).
    SetAddLocal {
        set: u16,
        val: u16,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(set); LoadLocal(key); CallMethod("has",1);
    /// JumpIfFalse(d)` (4 lệnh): tra chỉ mục băm trực tiếp, không dựng `Vec` đối số.
    SetHasLocalJumpFalse {
        set: u16,
        key: u16,
        target: u32,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(src); ConstInt(c); Bin(Rem); Assign|StoreLocal(dst)`
    /// (4 lệnh, `c > 0`; `src < 0` rơi về đường chuẩn).
    RemLocalConstAssign {
        dst: u16,
        src: u16,
        c: i64,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(src); ConstInt(d); Bin(FloorDiv); ConstInt(m);
    /// Bin(Rem); Assign|StoreLocal(dst)` (6 lệnh, `d > 0`, `m > 0`; `src < 0` rơi về chuẩn).
    DivRemConstAssign {
        dst: u16,
        src: u16,
        div_c: i64,
        mod_c: i64,
        w: u32,
    },
    /// **ST-421d (VD-504)** — `LoadLocal(a); LoadLocal(b); Bin(Add); ConstInt(m); Bin(Rem);
    /// Assign|StoreLocal(dst)` (6 lệnh, `m > 0`).
    AddModConstAssign {
        dst: u16,
        a: u16,
        b: u16,
        mod_c: i64,
        w: u32,
    },
    /// `LoadLocal(map); LoadLocal(key); CallMethod("get", 1); Dup; JumpIfNone(3); UnwrapOpt;
    ///  Jump(3); Pop; ConstInt(def)` (9 lệnh, chạy đúng 7 lệnh trên cả 2 nhánh `Some`/`None`).
    MapGetCoalesceInt {
        map: u16,
        key: u16,
        def: i64,
        w_hit: u32,
        w_miss: u32,
    },
    /// `Jump(d)` (1 lệnh — khép kín vòng lặp `while` ngay trong vòng trong `exec_fast_loop`).
    Jump {
        target: u32,
        w: u32,
    },
    /// `Bin(Add); Return` (2 lệnh — khép kín trả về `a + b` trong vòng trong `exec_fast_loop`).
    BinAddRet {
        w: u32,
    },
    /// Bỏ qua prologue `LoadCaptured(c); Assign(s)` tại `pc == 0` khi không có ô `s` nào được
    /// đọc/ghi trong thân hàm (giữ nguyên `steps`, `budget` và kiểm `captured.len() >= min_cap`).
    SkipDeadCapturePrologue {
        len: u16,
        min_cap: u16,
        w: u32,
    },
    /// `LoadLocal(list); LoadLocal(val); CallMethod("push", 1); Assign(list)` (+ tùy chọn
    /// `LoadLocal(list); Pop` khi `len == 6`) — đột biến tại chỗ O(1) qua `Rc::make_mut`.
    ListPushLocal {
        list: u16,
        val: u16,
        len: u8,
        w: u32,
    },
    /// `LoadLocal(list); ConstBool(val); CallMethod("push", 1); Assign(list)` (+ tùy chọn
    /// `LoadLocal(list); Pop` khi `len == 6`) — đột biến tại chỗ O(1) qua `Rc::make_mut`.
    ListPushConstBool {
        list: u16,
        val: bool,
        len: u8,
        w: u32,
    },
    /// `LoadLocal(a); LoadLocal(b); Bin(Mul); Return` (4 lệnh — vd `x => x * x`).
    MulLocalLocalRet {
        a: u16,
        b: u16,
        w: u32,
    },
    /// `LoadLocal(a); ConstInt(mod_c); Bin(Rem); ConstInt(eq_c); Bin(Eq); Return` (6 lệnh — vd `x => x % 3 == 0`).
    RemLocalConstEqConstRet {
        a: u16,
        mod_c: i64,
        eq_c: i64,
        w: u32,
    },
    /// `LoadLocal(a); Field(field_const); Return` (3 lệnh — vd `r => r.key` trên `Record`).
    FieldLocalRet {
        a: u16,
        field_const: u32,
        w: u32,
    },
}

fn is_local(slot: u16) -> bool {
    slot < GLOBAL_SLOT_BASE
}

fn is_store_local(ins: Instr) -> Option<u16> {
    match ins {
        Instr::Assign(s) | Instr::StoreLocal(s) if is_local(s) => Some(s),
        _ => None,
    }
}

fn const_int(decoded: &[Option<Result<Value, String>>], idx: u32) -> Option<i64> {
    match decoded.get(idx as usize)? {
        Some(Ok(Value::Int(n))) => Some(*n),
        _ => None,
    }
}

fn const_bool(decoded: &[Option<Result<Value, String>>], idx: u32) -> Option<bool> {
    match decoded.get(idx as usize)? {
        Some(Ok(Value::Bool(b))) => Some(*b),
        _ => None,
    }
}

fn const_str(m: &Module, idx: u32) -> Option<&str> {
    let c = m.consts.get(idx as usize)?;
    Some(if c.kind == 5 {
        c.text.trim_matches('"')
    } else {
        c.text.as_str()
    })
}

fn jump_target(pc: usize, d: i32, code_len: usize) -> Option<usize> {
    let t = pc as i64 + d as i64;
    if t >= 0 && (t as usize) <= code_len {
        Some(t as usize)
    } else {
        None
    }
}

/// Đếm tổng trọng số budget trên lát `[start .. start + len)`.
fn sum_w(bw: &[u32], start: usize, len: usize) -> u32 {
    if bw.is_empty() {
        return 0;
    }
    let end = (start + len).min(bw.len());
    let mut acc = 0u32;
    for &x in &bw[start..end] {
        acc = acc.saturating_add(x);
    }
    acc
}

/// Biên dịch bảng `FastOp` trong RAM cho mọi hàm trong `m`.
pub(crate) fn compile_fast_code(
    m: &Module,
    decoded: &[Option<Result<Value, String>>],
    budget_w: &[Vec<u32>],
) -> Vec<Vec<FastOp>> {
    let mut out = Vec::with_capacity(m.funcs.len());
    for (fi, f) in m.funcs.iter().enumerate() {
        let code = &f.code;
        let n = code.len();
        let bw: &[u32] = budget_w.get(fi).map(Vec::as_slice).unwrap_or(&[]);
        // Đếm số lệnh nhảy trỏ vào từng pc để biết liệu một đích nhảy có đến từ ngoài chuỗi hay không.
        let mut in_edges = vec![0u32; n + 1];
        for (pc, ins) in code.iter().enumerate() {
            let d = match *ins {
                Instr::Jump(d)
                | Instr::JumpIfFalse(d)
                | Instr::JumpIfNotTrue(d)
                | Instr::JumpIfNone(d)
                | Instr::JumpIfSome(d)
                | Instr::IterNext(d) => d,
                _ => continue,
            };
            if let Some(t) = jump_target(pc, d, n) {
                in_edges[t] = in_edges[t].saturating_add(1);
            }
        }
        let no_inner_target = |start: usize, len: usize| -> bool {
            for k in 1..len {
                if in_edges[start + k] != 0 {
                    return false;
                }
            }
            true
        };

        let mut ops = vec![FastOp::None; n];

        // **ST-419a (VD-501)**: phát hiện prologue `LoadCaptured(c); Assign(s)` tại `pc == 0`
        // mà thân hàm không bao giờ đọc/ghi bất kỳ ô `s` nào (vd lambda thuần `x => x % 3 == 0`).
        {
            let nl = f.nlocals.max(1) as usize;
            let mut k = 0usize;
            let mut max_cap = 0usize;
            let mut dead_slots: Vec<u16> = Vec::new();
            while k + 1 < n {
                if (k > 0 && in_edges[k] != 0) || in_edges[k + 1] != 0 {
                    break;
                }
                if let (Instr::LoadCaptured(ci), Instr::Assign(slot)) = (code[k], code[k + 1]) {
                    if is_local(slot) && (slot as usize) < nl {
                        max_cap = max_cap.max(ci as usize + 1);
                        dead_slots.push(slot);
                        k += 2;
                        continue;
                    }
                }
                break;
            }
            if k >= 2 {
                if let (Ok(len16), Ok(min_cap16)) = (u16::try_from(k), u16::try_from(max_cap)) {
                    let mut touched = false;
                    for ins in &code[k..] {
                        match *ins {
                            Instr::LoadLocal(s)
                            | Instr::Assign(s)
                            | Instr::StoreLocal(s)
                            | Instr::BindLocal(s)
                                if dead_slots.contains(&s) =>
                            {
                                touched = true;
                                break;
                            }
                            _ => {}
                        }
                    }
                    if !touched {
                        ops[0] = FastOp::SkipDeadCapturePrologue {
                            len: len16,
                            min_cap: min_cap16,
                            w: sum_w(bw, 0, k),
                        };
                    }
                }
            }
        }

        for pc in 0..n {
            if !matches!(ops[pc], FastOp::None) {
                continue;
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
                    if is_local(set)
                        && is_local(val)
                        && set == set2
                        && const_str(m, mi) == Some("add")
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
                        if let (Some(c), Some(dst)) =
                            (const_int(decoded, c1), is_store_local(store))
                        {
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
                        if let (Some(c), Some(dst)) =
                            (const_int(decoded, ci), is_store_local(store))
                        {
                            ops[pc] = FastOp::AddLocalConstAssign {
                                dst,
                                src,
                                c,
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
                        if let (Some(cmp), Some(t)) =
                            (CmpKind::from_bin(op), jump_target(pc + 3, d, n))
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
                if let (
                    Instr::LoadLocal(a),
                    Instr::Const(ci),
                    Instr::Bin(op),
                    Instr::JumpIfFalse(d),
                ) = (code[pc], code[pc + 1], code[pc + 2], code[pc + 3])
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
        }
        out.push(ops);
    }
    out
}

/// **ST-423 (VD-505)** — "lambda tí hon": hàm **1 đối số** mà **toàn bộ** thân đúng một mẫu
/// `*Ret` đã có `FastOp`, nên [`crate::vm::Vm`]'s `Host::call_1` (stream/filter/sort_by) tính
/// thẳng — **0 `Th`, 0 khung, 0 `Box<FrameExtras>`, 0 `Vec` locals**.
///
/// Chỉ nhận khi hàm **không** dùng biến bắt (`CaptureEnv`) và mọi ô đọc là `0` (đối số duy nhất);
/// mọi ca sai kiểu/tràn/thiếu ngân sách đều trả `None` để rơi về [`super::host`] đường chuẩn,
/// giữ nguyên `steps`/`budget`/`dinh` và thông điệp trap byte-exact.
#[derive(Clone, Copy)]
pub(crate) enum TinyLambda {
    Mul { len: u8 },
    RemEq { len: u8, mod_c: i64, eq_c: i64 },
    Field { len: u8, field_const: u32 },
}

impl TinyLambda {
    /// Số lệnh gốc của mẫu (dùng charge `steps`/`budget` y hệt đường chuẩn).
    pub(crate) fn len(self) -> usize {
        match self {
            Self::Mul { len, .. } | Self::RemEq { len, .. } | Self::Field { len, .. } => {
                len as usize
            }
        }
    }

    /// Độ sâu ngăn xếp **của khung** lớn nhất khi chạy mẫu (khớp `dinh` của đường chuẩn).
    pub(crate) fn dinh(self) -> usize {
        match self {
            Self::Field { .. } => 1,
            _ => 2,
        }
    }
}

/// Dựng bảng "lambda tí hon" theo `fi` (song song với `fast_code`).
pub(crate) fn compile_tiny_lambdas(
    m: &Module,
    decoded: &[Option<Result<Value, String>>],
) -> Vec<Option<TinyLambda>> {
    m.funcs
        .iter()
        .map(|f| {
            if f.nparams != 1 {
                return None;
            }
            // Codegen phát **toàn bộ** prologue `LoadCaptured(c); Assign(s)` cho `<closure>` (kể cả
            // khi thân không đọc biến bắt — xem `FastOp::SkipDeadCapturePrologue`). Bỏ hết cụm
            // prologue; thân phải khớp **toàn bộ** phần còn lại và chỉ đọc ô `0`, nên các ô
            // prologue ghi chắc chắn không bị dùng.
            let mut k = 0usize;
            while k + 1 < f.code.len() {
                match (f.code[k], f.code[k + 1]) {
                    (Instr::LoadCaptured(_), Instr::Assign(s))
                        if (s as usize) < f.nlocals.max(1) as usize =>
                    {
                        k += 2;
                    }
                    _ => break,
                }
            }
            let body = &f.code[k..];
            let pro = k as u8;
            match body {
                [Instr::LoadLocal(0), Instr::LoadLocal(0), Instr::Bin(vis_hir::BinOp::Mul), Instr::Return] => {
                    Some(TinyLambda::Mul { len: 4 + pro })
                }
                [
                    Instr::LoadLocal(0),
                    Instr::Const(c1),
                    Instr::Bin(vis_hir::BinOp::Rem),
                    Instr::Const(c2),
                    Instr::Bin(vis_hir::BinOp::Eq),
                    Instr::Return,
                ] => {
                    let mod_c = const_int(decoded, *c1)?;
                    let eq_c = const_int(decoded, *c2)?;
                    if mod_c > 0 {
                        Some(TinyLambda::RemEq {
                            len: 6 + pro,
                            mod_c,
                            eq_c,
                        })
                    } else {
                        None
                    }
                }
                [Instr::LoadLocal(0), Instr::Field(ci), Instr::Return] => Some(TinyLambda::Field {
                    len: 3 + pro,
                    field_const: *ci,
                }),
                _ => None,
            }
        })
        .collect()
}
