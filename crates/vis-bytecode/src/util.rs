// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tiện ích nhỏ của codegen: `can_test`, tên dựng sẵn, ánh xạ `AssignOp` ⇒ `BinOp`.

use vis_hir::hir::HPat;
use vis_hir::{AssignOp, BinOp};

use crate::codegen::CodegenError;
use vis_hir::Symbols;

/// Chỉ số các ký hiệu dựng sẵn + tên (dùng tại `HExpr::Var` để dựng giá trị bằng `$value:<tên>`).
pub(crate) fn tinh_cac_builtin(symbols: &Symbols) -> std::collections::HashMap<u32, String> {
    let mut m = std::collections::HashMap::new();
    for (i, s) in symbols.syms.iter().enumerate() {
        if s.kind == vis_hir::SymKind::Builtin {
            m.insert(i as u32, s.name.clone());
        }
    }
    m
}

/// Pattern con có cần **test** không (literal/ctor/tuple/list/record/range/or).
pub fn can_test(p: &HPat) -> bool {
    matches!(
        p,
        HPat::Lit { .. }
            | HPat::Ctor { .. }
            | HPat::Tuple { .. }
            | HPat::List { .. }
            | HPat::Record { .. }
            | HPat::Range { .. }
            | HPat::Or { .. }
    )
}

/// Tên **dựng sẵn** (phải khớp `vis_interp::builtin::SIGS`; test `codegen` khoá lại).
pub fn la_builtin(name: &str) -> bool {
    // ST-26: `std.<module>.<fn>` (tên đầy đủ trong HIR) — bảng chữ ký ở `vis_hir::stdlib`.
    if name.starts_with("exec.") {
        return true;
    }
    if name.starts_with("std/") {
        return vis_hir::stdlib::la_std(name.trim_start_matches("std/"));
    }
    matches!(
        name,
        "print"
            | "len"
            | "str"
            // **ST-380a**: cùng `SIGS`/`builtin_is_value` — giữ phân loại phí (`FeeKind::Builtin`)
            // của VM khớp interp, và gọi thẳng `CallBuiltin` thay vì `CallValue`.
            | "int"
            | "float"
            // **ST-1292**: `path(str) -> path` — builtin thật ở cả interp và VM (`CallBuiltin`).
            | "path"
            | "echo"
            | "lines"
            | "take"
            | "Ok"
            | "Err"
            | "Some"
            | "None"
            | "ref"
            | "weak"
            // **VD-267**: `panic` là builtin phân kỳ (`never`).
            | "panic"
            // **ST-821**: `in`/`not in` hạ thành builtin nội bộ `$in` (phí khớp interp).
            | "$in"
            // **ST-1441**: cú pháp `select:` hạ thành builtin nội bộ.
            | "$select_wait"
            | "$select_take"
            // **ST-293 (VD-274/VD-280)**: select nhiều kênh.
            | "select_recv"
            | "select_recv_timeout"
            | "select_send"
            | "select_send_timeout"
            | "stream"
    )
}

pub fn assign_binop(op: vis_hir::AssignOp) -> Result<vis_hir::BinOp, CodegenError> {
    Ok(match op {
        AssignOp::Set => BinOp::Add,
        AssignOp::Add => BinOp::Add,
        AssignOp::Sub => BinOp::Sub,
        AssignOp::Mul => BinOp::Mul,
        AssignOp::Div => BinOp::Div,
        AssignOp::FloorDiv => BinOp::FloorDiv,
        AssignOp::Rem => BinOp::Rem,
    })
}

/// **VD-241 §3+ (A0, 2026-11-19)** — `sym` → kiểu annot (chỉ ký hiệu có annot `Some(…)`);
/// dùng ở biên gán lại (mirror interp). Tách khỏi `codegen.rs` để file giữ **R1** ≤ 1.500 dòng.
pub(crate) fn sym_annot_map(symbols: &Symbols) -> std::collections::HashMap<u32, vis_hir::Type> {
    symbols
        .syms
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.ty.clone().map(|t| (i as u32, t)))
        .collect()
}

/// Vòng lặp (break/continue đích) — dùng chung `codegen`/`codegen::than`.
pub(crate) struct Vong {
    /// **ST-1709 (v0.91.0, VD-1209)**: nhãn vòng lặp (`ten: for/while/loop`), nếu có.
    pub(crate) label: Option<String>,
    /// Đích cần vá khi gặp `break` (về cuối vòng).
    pub(crate) breaks: Vec<usize>,
    /// Đích nhảy của `continue` (về đầu vòng).
    pub(crate) continue_t: usize,
    /// **ST-844b**: số `scope:` đang mở khi vào vòng — `break`/`continue` huỷ phần mở thêm.
    pub(crate) scope_depth: usize,
    /// **0.13-1c**: số `defer` đang treo khi vào vòng — `break`/`continue` chạy phần trong vòng.
    pub(crate) defer_base: usize,
}

/// **ST-238 (VD-242, ca 3)** — gom mọi `sym` được bind bởi một pattern (đăng ký biến cấp tệp).
/// Không gọi mã người dùng (VD-242 §3.4) — chỉ đi cấu trúc HIR. Ở `util` để giữ R1 cho `codegen`.
pub(crate) fn pat_syms(p: &HPat, out: &mut Vec<u32>) {
    match p {
        HPat::Bind { sym, .. } => out.push(*sym),
        HPat::Ctor { args, .. } => {
            for a in args {
                pat_syms(a, out);
            }
        }
        HPat::Tuple { items, .. } | HPat::List { items, .. } => {
            for it in items {
                pat_syms(it, out);
            }
            if let HPat::List { rest: Some(r), .. } = p {
                pat_syms(r, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, sub) in fields {
                if let Some(sub) = sub {
                    pat_syms(sub, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for a in alts {
                pat_syms(a, out);
            }
        }
        HPat::Range { lo, hi, .. } => {
            if let Some(lo) = lo {
                pat_syms(lo, out);
            }
            if let Some(hi) = hi {
                pat_syms(hi, out);
            }
        }
        HPat::Wild { .. } | HPat::Lit { .. } | HPat::Rest { .. } => {}
    }
}
