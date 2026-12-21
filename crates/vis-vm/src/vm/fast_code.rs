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

pub(crate) use super::fast_op::{CmpKind, FastOp};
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

/// **Sóng 116 (VD-512)**: literal `str` đã giải mã — dùng cho `s = s + "..."` tại chỗ.
fn const_text(decoded: &[Option<Result<Value, String>>], idx: u32) -> Option<&str> {
    match decoded.get(idx as usize)? {
        Some(Ok(Value::Str(s))) => Some(s),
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

#[macro_use]
mod mau_vong_lap;
#[macro_use]
mod mau_map_tail;
#[macro_use]
mod mau_ds_so_hoc;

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

            thu_mau_vong_lap!(
                &mut ops,
                pc,
                n,
                code,
                decoded,
                bw,
                &in_edges,
                &no_inner_target,
                m
            );
            thu_mau_map_tail!(
                &mut ops,
                pc,
                n,
                code,
                decoded,
                bw,
                &in_edges,
                &no_inner_target,
                m
            );
            thu_mau_ds_so_hoc!(
                &mut ops,
                pc,
                n,
                code,
                decoded,
                bw,
                &in_edges,
                &no_inner_target,
                m
            );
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
    Mul {
        len: u8,
    },
    RemEq {
        len: u8,
        mod_c: i64,
        eq_c: i64,
    },
    Field {
        len: u8,
        field_const: u32,
    },
    /// **ST-1450** — callback 2 tham số `(acc, x) => acc <op> x` cho `stream.fold` (Int, checked;
    /// tràn/sai kiểu ⇒ `None` để rơi đường chuẩn sinh trap byte-exact).
    Add2 {
        len: u8,
    },
    Sub2 {
        len: u8,
    },
    Mul2 {
        len: u8,
    },
}

impl TinyLambda {
    /// Số lệnh gốc của mẫu (dùng charge `steps`/`budget` y hệt đường chuẩn).
    pub(crate) fn len(self) -> usize {
        match self {
            Self::Mul { len, .. }
            | Self::RemEq { len, .. }
            | Self::Field { len, .. }
            | Self::Add2 { len }
            | Self::Sub2 { len }
            | Self::Mul2 { len } => len as usize,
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
            let nparams = f.nparams;
            if nparams != 1 && nparams != 2 {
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
            if nparams == 2 {
                return match body {
                    [
                        Instr::LoadLocal(0),
                        Instr::LoadLocal(1),
                        Instr::Bin(op),
                        Instr::Return,
                    ] => match op {
                        vis_hir::BinOp::Add => Some(TinyLambda::Add2 { len: 4 + pro }),
                        vis_hir::BinOp::Sub => Some(TinyLambda::Sub2 { len: 4 + pro }),
                        vis_hir::BinOp::Mul => Some(TinyLambda::Mul2 { len: 4 + pro }),
                        _ => None,
                    },
                    _ => None,
                };
            }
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
