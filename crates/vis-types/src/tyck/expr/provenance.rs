// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A4** — cờ provenance generic (`expr_co_gen`/`stmt_co_gen`/`*_rong_sym`/
//! `*_pat_err`) của `tyck::expr::phu`, tách khỏi `phu.rs` để giữ tệp ≤ 1.000 dòng.
//! **Chỉ di chuyển mã**; `super::super::Checker` giữ nguyên độ sâu
//! (`tyck::expr::provenance` → `tyck::Checker`) nên 0 dòng thân hàm phải sửa.

use vis_hir::hir::{HCond, HExpr, HStmt};

/// **ST-514 #224(P)** — cờ provenance generic của một biểu thức: `true` khi giá trị
/// của nó suy ra từ biến mang tham số kiểu chưa giải (`gen_sym`). Thuần đọc (không
/// chẩn đoán/env), chỉ dùng để **gắn** cờ cho binding mới — lát #223 mới đọc cờ.
/// Match **không wildcard**: variant mới trong HIR sẽ gãy biên dịch tại đây.
impl<'a> super::super::Checker<'a> {
    pub(crate) fn expr_co_gen(&self, e: &HExpr) -> bool {
        match e {
            HExpr::Lit { .. }
            | HExpr::Lambda { .. }
            | HExpr::ChanNew { .. }
            | HExpr::CmdBlock { .. }
            | HExpr::Interp { .. }
            | HExpr::Error { .. } => false,
            HExpr::Var { sym, .. } => match sym {
                Some(id) => self.gen_sym.get(*id as usize).copied().unwrap_or(false),
                None => false,
            },
            HExpr::Bin { lhs, rhs, .. } => self.expr_co_gen(lhs) || self.expr_co_gen(rhs),
            HExpr::Un { expr, .. } => self.expr_co_gen(expr),
            HExpr::Call {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_co_gen(callee)
                    || args.iter().any(|a| self.expr_co_gen(a))
                    || named.iter().any(|(_, a)| self.expr_co_gen(a))
            }
            HExpr::Field { base, .. } => self.expr_co_gen(base),
            HExpr::Index { base, index, .. } => self.expr_co_gen(base) || self.expr_co_gen(index),
            HExpr::List { items, .. } | HExpr::Set { items, .. } => {
                items.iter().any(|a| self.expr_co_gen(a))
            }
            HExpr::Map { entries, .. } => entries
                .iter()
                .any(|(k, v)| self.expr_co_gen(k) || self.expr_co_gen(v)),
            HExpr::Record { fields, .. } => fields.iter().any(|(_, f)| self.expr_co_gen(f)),
            HExpr::EnumLit { args, .. } => args.iter().any(|a| self.expr_co_gen(a)),
            HExpr::Opt { value, .. } => match value {
                Some(v) => self.expr_co_gen(v),
                None => false,
            },
            HExpr::Try { expr, .. } => self.expr_co_gen(expr),
            HExpr::With { base, fields, .. } => {
                self.expr_co_gen(base) || fields.iter().any(|(_, f)| self.expr_co_gen(f))
            }
            HExpr::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_co_gen(cond)
                    || self.than_co_gen(then)
                    || elifs.iter().any(|(_, ss)| self.than_co_gen(ss))
                    || self.than_co_gen(else_)
            }
            HExpr::Match { subject, arms, .. } => {
                self.expr_co_gen(subject) || arms.iter().any(|a| self.than_co_gen(&a.body))
            }
            HExpr::Tuple { items, .. } => items.iter().any(|a| self.expr_co_gen(a)),
            HExpr::Ref { expr, .. } | HExpr::Await { expr, .. } => self.expr_co_gen(expr),
            HExpr::Spawn {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_co_gen(callee)
                    || args.iter().any(|a| self.expr_co_gen(a))
                    || named.iter().any(|(_, a)| self.expr_co_gen(a))
            }
        }
    }

    /// **#223 A1**: biểu thức "sinh từ container rỗng" (provenance đệ quy):
    /// literal rỗng và container toàn phần tử-rỗng là rỗng; `Var` đọc cờ `empty_sym`;
    /// `push` trên base rỗng giữ rỗng (assign `xs = xs.push(..)`); còn lại false.
    pub(crate) fn expr_rong_sym(&self, e: &HExpr) -> bool {
        match e {
            // `None` trần (Var tên "None", có thể mang sym builtin) tự xác định.
            HExpr::Var { name, .. } if name == "None" => true,
            HExpr::Var { sym, .. } => match sym {
                Some(id) => self.empty_sym.get(*id as usize).copied().unwrap_or(false),
                None => false,
            },
            HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
                items.iter().all(|a| self.expr_rong_sym(a))
            }
            HExpr::Map { entries, .. } => entries
                .iter()
                .all(|(k, v)| self.expr_rong_sym(k) && self.expr_rong_sym(v)),
            HExpr::Call {
                callee,
                args,
                named,
                ..
            } => {
                let la_push = matches!(
                    callee.as_ref(),
                    HExpr::Field { name, .. } if name == "push"
                );
                if la_push && args.len() == 1 && named.is_empty() {
                    if let HExpr::Field { base, .. } = callee.as_ref() {
                        return self.expr_rong_sym(base);
                    }
                }
                // **ST-517 #248 lát B**: phương thức giữ-rỗng trên base rỗng vẫn rỗng
                // (map/filter của [] là [], get/find/first/last của [] là None) ⇒
                // `Unknown` phần tử ở kết quả là vô hại, cổng được miễn.
                if let HExpr::Field { base, name, .. } = callee.as_ref() {
                    if matches!(
                        name.as_str(),
                        "get" | "map" | "filter" | "find" | "first" | "last"
                    ) {
                        return self.expr_rong_sym(base);
                    }
                }
                false
            }
            // `None` trần: giá trị tự nó xác định (không mang tải `{error}`) —
            // nhập vai `rong` để cổng #223 không bắn `[None]` vào `list[T?]` hợp lệ.
            HExpr::Opt { value, .. } => match value {
                Some(v) => self.expr_rong_sym(v),
                None => true,
            },
            HExpr::Try { expr, .. } => self.expr_rong_sym(expr),
            HExpr::Ref { expr, .. } | HExpr::Await { expr, .. } => self.expr_rong_sym(expr),
            HExpr::With { base, fields, .. } => {
                self.expr_rong_sym(base) && fields.iter().all(|(_, f)| self.expr_rong_sym(f))
            }
            HExpr::EnumLit { args, .. } => args.iter().all(|a| self.expr_rong_sym(a)),
            HExpr::Lit { .. }
            | HExpr::Bin { .. }
            | HExpr::Un { .. }
            | HExpr::Field { .. }
            | HExpr::Index { .. }
            | HExpr::Record { .. }
            | HExpr::If { .. }
            | HExpr::Match { .. }
            | HExpr::Lambda { .. }
            | HExpr::ChanNew { .. }
            | HExpr::Spawn { .. }
            | HExpr::CmdBlock { .. }
            | HExpr::Interp { .. }
            | HExpr::Error { .. } => false,
        }
    }

    pub(crate) fn stmt_co_gen(&self, s: &HStmt) -> bool {
        match s {
            HStmt::Expr(e) => self.expr_co_gen(e),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_co_gen(cond)
                    || self.than_co_gen(then)
                    || elifs.iter().any(|(_, ss)| self.than_co_gen(ss))
                    || else_.as_deref().is_some_and(|ss| self.than_co_gen(ss))
            }
            HStmt::Match { subject, arms, .. } => {
                self.expr_co_gen(subject) || arms.iter().any(|a| self.than_co_gen(&a.body))
            }
            HStmt::Scope { body, .. } | HStmt::Block { body, .. } => self.than_co_gen(body),
            HStmt::Defer { .. } => false,
            HStmt::Let { .. }
            | HStmt::Var { .. }
            | HStmt::Assign { .. }
            | HStmt::For { .. }
            | HStmt::While { .. }
            | HStmt::Loop { .. }
            | HStmt::Return { .. }
            | HStmt::Break { .. }
            | HStmt::Continue { .. } => false,
        }
    }

    pub(crate) fn than_co_gen(&self, body: &[HStmt]) -> bool {
        body.last().is_some_and(|s| self.stmt_co_gen(s))
    }

    /// **#223 A1**: câu lệnh "sinh từ rỗng" theo **giá trị chảy ra** của nó
    /// (điểm khác `stmt_co_gen` ở phép nối: đuôi if/match là rỗng chỉ khi **mọi**
    /// nhánh đuôi đều rỗng — cổng cuối chỉ miễn trừ khi chắc chắn).
    pub(crate) fn stmt_rong_sym(&self, s: &HStmt) -> bool {
        match s {
            HStmt::Expr(e) => self.expr_rong_sym(e),
            HStmt::If {
                then, elifs, else_, ..
            } => {
                self.than_rong_sym(then)
                    && elifs.iter().all(|(_, ss)| self.than_rong_sym(ss))
                    && else_.as_deref().is_some_and(|ss| self.than_rong_sym(ss))
            }
            HStmt::Match { arms, .. } => arms.iter().all(|a| self.than_rong_sym(&a.body)),
            HStmt::Scope { body, .. } | HStmt::Block { body, .. } => self.than_rong_sym(body),
            HStmt::Defer { .. } => false,
            HStmt::Let { .. }
            | HStmt::Var { .. }
            | HStmt::Assign { .. }
            | HStmt::For { .. }
            | HStmt::While { .. }
            | HStmt::Loop { .. }
            | HStmt::Return { .. }
            | HStmt::Break { .. }
            | HStmt::Continue { .. } => false,
        }
    }

    pub(crate) fn than_rong_sym(&self, body: &[HStmt]) -> bool {
        body.last().is_some_and(|s| self.stmt_rong_sym(s))
    }

    pub(crate) fn cond_co_gen(&self, c: &HCond) -> bool {
        match c {
            HCond::Expr(e) => self.expr_co_gen(e),
            HCond::Let { value, .. } => self.expr_co_gen(value),
        }
    }

    /// **ST-515 #242** — biểu thức có chứa biến trích `{error}` trần từ pattern
    /// chưa suy (`pat_err_sym`): bản sao cấu trúc của `expr_co_gen` với cờ riêng,
    /// thuần đọc (không chẩn đoán/env), chỉ dùng để gắn cờ cho binding mới và
    /// đọc ở cổng `kiem_kieu_cuoi` (vế trần). Match **không wildcard**.
    pub(crate) fn expr_pat_err(&self, e: &HExpr) -> bool {
        match e {
            HExpr::Lit { .. }
            | HExpr::Lambda { .. }
            | HExpr::ChanNew { .. }
            | HExpr::CmdBlock { .. }
            | HExpr::Interp { .. }
            | HExpr::Error { .. } => false,
            HExpr::Var { sym, .. } => match sym {
                Some(id) => self.pat_err_sym.get(*id as usize).copied().unwrap_or(false),
                None => false,
            },
            HExpr::Bin { lhs, rhs, .. } => self.expr_pat_err(lhs) || self.expr_pat_err(rhs),
            HExpr::Un { expr, .. } => self.expr_pat_err(expr),
            HExpr::Call {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_pat_err(callee)
                    || args.iter().any(|a| self.expr_pat_err(a))
                    || named.iter().any(|(_, a)| self.expr_pat_err(a))
            }
            HExpr::Field { base, .. } => self.expr_pat_err(base),
            HExpr::Index { base, index, .. } => self.expr_pat_err(base) || self.expr_pat_err(index),
            HExpr::List { items, .. } | HExpr::Set { items, .. } => {
                items.iter().any(|a| self.expr_pat_err(a))
            }
            HExpr::Map { entries, .. } => entries
                .iter()
                .any(|(k, v)| self.expr_pat_err(k) || self.expr_pat_err(v)),
            HExpr::Record { fields, .. } => fields.iter().any(|(_, f)| self.expr_pat_err(f)),
            HExpr::EnumLit { args, .. } => args.iter().any(|a| self.expr_pat_err(a)),
            HExpr::Opt { value, .. } => match value {
                Some(v) => self.expr_pat_err(v),
                None => false,
            },
            HExpr::Try { expr, .. } => self.expr_pat_err(expr),
            HExpr::With { base, fields, .. } => {
                self.expr_pat_err(base) || fields.iter().any(|(_, f)| self.expr_pat_err(f))
            }
            HExpr::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_pat_err(cond)
                    || self.than_pat_err(then)
                    || elifs.iter().any(|(_, ss)| self.than_pat_err(ss))
                    || self.than_pat_err(else_)
            }
            HExpr::Match { subject, arms, .. } => {
                self.expr_pat_err(subject) || arms.iter().any(|a| self.than_pat_err(&a.body))
            }
            HExpr::Tuple { items, .. } => items.iter().any(|a| self.expr_pat_err(a)),
            HExpr::Ref { expr, .. } | HExpr::Await { expr, .. } => self.expr_pat_err(expr),
            HExpr::Spawn {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_pat_err(callee)
                    || args.iter().any(|a| self.expr_pat_err(a))
                    || named.iter().any(|(_, a)| self.expr_pat_err(a))
            }
        }
    }

    pub(crate) fn stmt_pat_err(&self, s: &HStmt) -> bool {
        match s {
            HStmt::Expr(e) => self.expr_pat_err(e),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_pat_err(cond)
                    || self.than_pat_err(then)
                    || elifs.iter().any(|(_, ss)| self.than_pat_err(ss))
                    || else_.as_deref().is_some_and(|ss| self.than_pat_err(ss))
            }
            HStmt::Match { subject, arms, .. } => {
                self.expr_pat_err(subject) || arms.iter().any(|a| self.than_pat_err(&a.body))
            }
            HStmt::Scope { body, .. } | HStmt::Block { body, .. } => self.than_pat_err(body),
            HStmt::Defer { .. } => false,
            HStmt::Let { .. }
            | HStmt::Var { .. }
            | HStmt::Assign { .. }
            | HStmt::For { .. }
            | HStmt::While { .. }
            | HStmt::Loop { .. }
            | HStmt::Return { .. }
            | HStmt::Break { .. }
            | HStmt::Continue { .. } => false,
        }
    }

    pub(crate) fn than_pat_err(&self, body: &[HStmt]) -> bool {
        body.last().is_some_and(|s| self.stmt_pat_err(s))
    }

    pub(crate) fn cond_pat_err(&self, c: &HCond) -> bool {
        match c {
            HCond::Expr(e) => self.expr_pat_err(e),
            HCond::Let { value, .. } => self.expr_pat_err(value),
        }
    }
}
