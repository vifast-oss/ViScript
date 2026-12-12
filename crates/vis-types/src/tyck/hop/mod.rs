// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-311d (VD-286)** — hợp nhất kiểu, so khớp, tự nâng (`coerce`) và phân giải tên kiểu.
//!
//! Tách **nguyên văn** khỏi `tyck/mod.rs` (impl `Checker`) để giữ mỗi tệp ≤ 1.150 dòng.
//! Không đổi ngữ nghĩa: mọi hàm vẫn là phương thức của [`Checker`], chỉ đổi tệp chứa.

use super::*;

// **ST-514 #223 trực-tiếp-dựng**: cổng kiểu-cuối chỉ áp cho biểu thức dựng giá trị
// trực tiếp tại chỗ (literal/container/record/lambda/đuôi if-match toàn trực-tiếp).
// Nguồn qua pipeline/call/field/variable mang `{error}` placeholder của suy-diễn
// tyck (vd `[...] | get a`, `cmd ls | where`) không bị cổng chạm.
pub(crate) fn truc_tiep_dung(e: &HExpr) -> bool {
    match e {
        HExpr::List { .. }
        | HExpr::Set { .. }
        | HExpr::Map { .. }
        | HExpr::Tuple { .. }
        | HExpr::Record { .. }
        | HExpr::EnumLit { .. }
        | HExpr::With { .. } => true,
        // Lambda trực tiếp: thuộc miền lát lambda-expect (điền param từ Fn-expect),
        // cổng này không chạm — lambda trong list vẫn bị bắt qua ListLit bao ngoài.
        HExpr::Lambda { .. } => false,
        HExpr::Opt { value: Some(v), .. } => truc_tiep_dung(v),
        HExpr::If {
            then, elifs, else_, ..
        } => {
            than_truc_tiep(then)
                && elifs.iter().all(|(_, ss)| than_truc_tiep(ss))
                && !else_.is_empty()
                && than_truc_tiep(else_)
        }
        HExpr::Match { arms, .. } => {
            !arms.is_empty() && arms.iter().all(|a| than_truc_tiep(&a.body))
        }
        _ => false,
    }
}

/// **ST-514n (#223)**: cổng kiểu-cuối mở rộng cho lá `Var` — biến đã lưu mang
/// kiểu thật chưa suy (`let v = h("s")` rồi `let w: Result[int,str] = v`) bị
/// chối như nằm trong container; ô ảo constructor qua `ao_ctor` vẫn được cứu ở
/// `bo_phantom_kieu`. Các lá khác (Call/Field/Try/pipeline) giữ miễn trừ
/// ST-514i vì kiểu của chúng chứa `{error}` placeholder hợp lệ (vd lệnh `cmd`).
pub(crate) fn truc_tiep_mo_rong(e: &HExpr) -> bool {
    truc_tiep_dung(e) || matches!(e, HExpr::Var { .. })
}

fn than_truc_tiep(body: &[vis_hir::hir::HStmt]) -> bool {
    match body.last() {
        Some(vis_hir::hir::HStmt::Expr(e)) => truc_tiep_mo_rong(e),
        Some(vis_hir::hir::HStmt::If {
            then, elifs, else_, ..
        }) => {
            than_truc_tiep(then)
                && elifs.iter().all(|(_, ss)| than_truc_tiep(ss))
                && else_
                    .as_deref()
                    .is_some_and(|ss| !ss.is_empty() && than_truc_tiep(ss))
        }
        Some(vis_hir::hir::HStmt::Match { arms, .. }) => {
            !arms.is_empty() && arms.iter().all(|a| than_truc_tiep(&a.body))
        }
        Some(vis_hir::hir::HStmt::Scope { body, .. })
        | Some(vis_hir::hir::HStmt::Block { body, .. }) => than_truc_tiep(body),
        _ => false,
    }
}

// **VD-764 A1** — tách `hop.rs` (1.499 dòng) theo nhóm hàm; chỉ di chuyển mã.
mod coerce;
mod hop_nhat;
mod resolve;

pub(crate) use hop_khoa::la_kieu_khoa_hop_le;
