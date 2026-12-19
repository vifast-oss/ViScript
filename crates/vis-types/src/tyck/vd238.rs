// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-238** helper — tách khỏi `mod.rs` để giữ **R1** ≤ 1.500.
//!
//! `None`-trần (`HExpr::Var{name:"None"}`) chỉ hợp lệ khi **kiểu đích ngoài cùng** là `Option`
//! (`T?`, `T??`, `T???`, …) — **VD-241 §7 (A0, 2026-11-19)**.

use super::*;

pub(super) fn la_none_bare(e: &HExpr) -> bool {
    matches!(e, HExpr::Var { name, .. } if name == "None")
}

/// **VD-241 §7 (A0, 2026-11-19)** — `None` trần hợp lệ khi **kiểu đích ngoài cùng** là
/// `Type::Opt` (`T?`, `T??`, `T???`, …): `T?? = Option[Option[T]]` lồng thật, không flatten.
/// `Option` lồng **bên trong** một kiểu non-Option (`list[int?]`, `map[str, int?]`,
/// `Result[.., int?]`) **không** được nới — vẫn VS0412.
/// Alias/type-alias (`type X = Option[…]`), `Option[T]`, và `int?`-cú pháp đều phân giải về
/// `Type::Opt(_)` ở bước phân giải annot (`resolve_ann`/`resolve_named`/lower) trước khi tới đây
/// ⇒ chấp nhận sau bước phân giải đó. Tham số kiểu đang mở (`T` trong `fn f[T]`) vẫn là
/// `TypeRef` (chưa biết là Option) ⇒ từ chối. `Never`/`Error` giữ nguyên như VD-238.
pub(super) fn la_none_dich_opt(to: &Type) -> bool {
    matches!(to, Type::Opt(_) | Type::Never | Type::Error)
}

/// `true` nếu biểu thức là **literal số nguyên** (§3.5: chỉ literal được nâng `int → float`).
///
/// **ST-524a (VD-617)**: `-1` là `HExpr::Un { op: Neg, expr: Lit(Int) }`; nhận đệ quy **chỉ qua
/// `Neg`** để literal phủ định cũng được nâng, nhưng **không** nới biến `int` thường.
pub(crate) fn is_int_lit(e: &HExpr) -> bool {
    match e {
        HExpr::Lit { lit, .. } => lit.kind == vis_hir::hir::LitKind::Int,
        HExpr::Un {
            op: vis_hir::hir::UnOp::Neg,
            expr,
            ..
        } => is_int_lit(expr),
        _ => false,
    }
}

/// Kiểu **không thuộc VS0** (VD-48(a)) — vẫn `VS0301` nhưng thông điệp nêu rõ vis-std/vòng 2.
pub(crate) fn la_kieu_ngoai_vs0(name: &str) -> bool {
    matches!(
        name,
        // **VD-222**: `AnyError` và `Json` nay là dựng sẵn; **ST-805**: `cap`/`set`/`stream` đã là
        // kiểu dựng sẵn thật (nếu thiếu tham số `[T]` được báo rõ ở `resolve_named`).
        // **ST-1369**: `ref`/`weak` đã triển khai thật ⇒ không còn thuộc nhóm "kiểu ngoài VS0".
        "Future" | "datetime" | "bigint" | "decimal"
    )
}

/// **VD-268**: gốc của **đích gán** — đi xuống qua `Field`/`Index` tới `Var`.
pub(super) fn goc_dich(t: &HExpr) -> Option<u32> {
    match t {
        HExpr::Var { sym, .. } => *sym,
        HExpr::Field { base, .. } | HExpr::Index { base, .. } => goc_dich(base),
        _ => None,
    }
}

/// **ST-60b/VD-268**: đích **một tầng** mà codegen cũ hạ: biến; một tầng trường (`x.f`);
/// một chỉ số trên biến (`x[i]`); hoặc một chỉ số trên một tầng trường (`x.f[i]`). Dùng để giữ
/// **nguyên mã chẩn đoán** của các dạng cũ (`VS0413` cho `let xs[0] = …`, message "bản ghi bất
/// biến" cho `let p.x = …`) trong khi đích sâu hơn dùng thông điệp "`let`/tham số".
pub(super) fn dich_ha_duoc(t: &HExpr) -> bool {
    match t {
        HExpr::Var { sym: Some(_), .. } => true,
        HExpr::Field { base, .. } => matches!(&**base, HExpr::Var { sym: Some(_), .. }),
        HExpr::Index { base, .. } => match &**base {
            HExpr::Var { sym: Some(_), .. } => true,
            HExpr::Field { base: b2, .. } => matches!(&**b2, HExpr::Var { sym: Some(_), .. }),
            _ => false,
        },
        _ => false,
    }
}
