// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1295 (VD-950)** — phân giải biến cấp kịch bản (`let`/`var` trong `hir.stmts`) theo `sym` HIR
//! cho references/rename/documentHighlight: chỉ gồm binder + use thật, không lẫn nhãn trường
//! record, khai báo trường hay truy cập thành viên `.x`; tách khỏi `dinh_nghia.rs` để giữ R1.

use vis_hir::hir::{HBody, HCond, HExpr, HItem, HPat, HStmt, Hir};
use vis_syntax::Span;

use super::dinh_nghia::thu_hep_ten;

/// **ST-1295** — một lần xuất hiện định danh đã gắn `sym` trong HIR, kèm span đã thu về đúng tên.
#[derive(Clone)]
struct BienHir {
    sym: u32,
    ten: String,
    span: Span,
}

fn chuan_span_ten(text: &str, ten: &str, span: Span) -> Option<Span> {
    if ten.is_empty() {
        return None;
    }
    let end = span.end.min(text.len());
    let start = span.start.min(end);
    let sp = Span::new(start, end);
    if text.get(sp.start..sp.end) == Some(ten) {
        return Some(sp);
    }
    let s = thu_hep_ten(text, ten, sp);
    if s.start < s.end && text.get(s.start..s.end) == Some(ten) {
        Some(s)
    } else {
        None
    }
}

fn thu_bien_pat(p: &HPat, text: &str, out: &mut Vec<BienHir>) {
    match p {
        HPat::Bind { name, span, sym } => {
            if let Some(sp) = chuan_span_ten(text, name, *span) {
                out.push(BienHir {
                    sym: *sym,
                    ten: name.clone(),
                    span: sp,
                });
            }
        }
        HPat::Tuple { items, .. } | HPat::List { items, .. } | HPat::Ctor { args: items, .. } => {
            for x in items {
                thu_bien_pat(x, text, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, x) in fields {
                if let Some(x) = x {
                    thu_bien_pat(x, text, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for x in alts {
                thu_bien_pat(x, text, out);
            }
        }
        HPat::Range { lo, hi, .. } => {
            if let Some(x) = lo {
                thu_bien_pat(x, text, out);
            }
            if let Some(x) = hi {
                thu_bien_pat(x, text, out);
            }
        }
        HPat::Lit { .. } | HPat::Wild { .. } | HPat::Rest { .. } => {}
    }
}

fn thu_bien_cond(c: &HCond, text: &str, out: &mut Vec<BienHir>) {
    match c {
        HCond::Expr(e) => thu_bien_expr(e, text, out),
        HCond::Let { pat, value, .. } => {
            thu_bien_pat(pat, text, out);
            thu_bien_expr(value, text, out);
        }
    }
}

fn thu_bien_body(b: &HBody, text: &str, out: &mut Vec<BienHir>) {
    match b {
        HBody::Expr(e) => thu_bien_expr(e, text, out),
        HBody::Stmts(stmts) => {
            for st in stmts {
                thu_bien_stmt(st, text, out);
            }
        }
    }
}

fn thu_bien_fn(f: &vis_hir::HFn, text: &str, out: &mut Vec<BienHir>) {
    for p in &f.params {
        if let Some(d) = &p.default {
            thu_bien_expr(d, text, out);
        }
    }
    for st in &f.body {
        thu_bien_stmt(st, text, out);
    }
}

fn thu_bien_stmt(st: &HStmt, text: &str, out: &mut Vec<BienHir>) {
    match st {
        HStmt::Let {
            pat, init, else_, ..
        } => {
            thu_bien_pat(pat, text, out);
            thu_bien_expr(init, text, out);
            if let Some(e) = else_ {
                for x in &e.body {
                    thu_bien_stmt(x, text, out);
                }
            }
        }
        HStmt::Var {
            name,
            span,
            sym,
            init,
            ..
        } => {
            if let Some(sp) = chuan_span_ten(text, name, *span) {
                out.push(BienHir {
                    sym: *sym,
                    ten: name.clone(),
                    span: sp,
                });
            }
            thu_bien_expr(init, text, out);
        }
        HStmt::Assign { target, value, .. } => {
            thu_bien_expr(target, text, out);
            thu_bien_expr(value, text, out);
        }
        HStmt::Expr(e) | HStmt::Defer { expr: e, .. } => thu_bien_expr(e, text, out),
        HStmt::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            thu_bien_cond(cond, text, out);
            for x in then {
                thu_bien_stmt(x, text, out);
            }
            for (c, b) in elifs {
                thu_bien_cond(c, text, out);
                for x in b {
                    thu_bien_stmt(x, text, out);
                }
            }
            if let Some(b) = else_ {
                for x in b {
                    thu_bien_stmt(x, text, out);
                }
            }
        }
        HStmt::For {
            pat, iter, body, ..
        } => {
            thu_bien_pat(pat, text, out);
            thu_bien_expr(iter, text, out);
            for x in body {
                thu_bien_stmt(x, text, out);
            }
        }
        HStmt::While { cond, body, .. } => {
            thu_bien_cond(cond, text, out);
            for x in body {
                thu_bien_stmt(x, text, out);
            }
        }
        HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
            for x in body {
                thu_bien_stmt(x, text, out);
            }
        }
        HStmt::Return { value: Some(v), .. } => thu_bien_expr(v, text, out),
        HStmt::Match { subject, arms, .. } => {
            thu_bien_expr(subject, text, out);
            for a in arms {
                thu_bien_pat(&a.pat, text, out);
                if let Some(g) = &a.guard {
                    thu_bien_expr(g, text, out);
                }
                for x in &a.body {
                    thu_bien_stmt(x, text, out);
                }
            }
        }
        HStmt::Return { value: None, .. } | HStmt::Break { .. } | HStmt::Continue { .. } => {}
    }
}

fn thu_bien_expr(e: &HExpr, text: &str, out: &mut Vec<BienHir>) {
    match e {
        HExpr::Lit { .. } | HExpr::CmdBlock { .. } | HExpr::Error { .. } => {}
        HExpr::Var {
            name,
            sym: Some(sym),
            span,
        } => {
            if let Some(sp) = chuan_span_ten(text, name, *span) {
                out.push(BienHir {
                    sym: *sym,
                    ten: name.clone(),
                    span: sp,
                });
            }
        }
        HExpr::Var { sym: None, .. } => {}
        HExpr::Bin { lhs, rhs, .. } => {
            thu_bien_expr(lhs, text, out);
            thu_bien_expr(rhs, text, out);
        }
        HExpr::Un { expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Await { expr, .. } => thu_bien_expr(expr, text, out),
        HExpr::Call {
            callee,
            args,
            named,
            ..
        }
        | HExpr::Spawn {
            callee,
            args,
            named,
            ..
        } => {
            thu_bien_expr(callee, text, out);
            for a in args {
                thu_bien_expr(a, text, out);
            }
            for (_, v) in named {
                thu_bien_expr(v, text, out);
            }
        }
        HExpr::Field { base, .. } => thu_bien_expr(base, text, out),
        HExpr::Index { base, index, .. } => {
            thu_bien_expr(base, text, out);
            thu_bien_expr(index, text, out);
        }
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for x in items {
                thu_bien_expr(x, text, out);
            }
        }
        HExpr::Map { entries, .. } => {
            for (k, v) in entries {
                thu_bien_expr(k, text, out);
                thu_bien_expr(v, text, out);
            }
        }
        HExpr::Record { fields, .. } => {
            for (_, v) in fields {
                thu_bien_expr(v, text, out);
            }
        }
        HExpr::EnumLit { args, .. } => {
            for a in args {
                thu_bien_expr(a, text, out);
            }
        }
        HExpr::Opt { value: Some(v), .. } => thu_bien_expr(v, text, out),
        HExpr::Opt { value: None, .. } => {}
        HExpr::With { base, fields, .. } => {
            thu_bien_expr(base, text, out);
            for (_, v) in fields {
                thu_bien_expr(v, text, out);
            }
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            thu_bien_cond(cond, text, out);
            for st in then {
                thu_bien_stmt(st, text, out);
            }
            for (c, b) in elifs {
                thu_bien_cond(c, text, out);
                for st in b {
                    thu_bien_stmt(st, text, out);
                }
            }
            for st in else_ {
                thu_bien_stmt(st, text, out);
            }
        }
        HExpr::Match { subject, arms, .. } => {
            thu_bien_expr(subject, text, out);
            for a in arms {
                thu_bien_pat(&a.pat, text, out);
                if let Some(g) = &a.guard {
                    thu_bien_expr(g, text, out);
                }
                for st in &a.body {
                    thu_bien_stmt(st, text, out);
                }
            }
        }
        HExpr::Lambda { params, body, .. } => {
            for p in params {
                if let Some(d) = &p.default {
                    thu_bien_expr(d, text, out);
                }
            }
            thu_bien_body(body, text, out);
        }
        HExpr::ChanNew { cap, .. } => thu_bien_expr(cap, text, out),
        HExpr::Interp { parts, .. } => {
            for p in parts {
                match p {
                    vis_hir::hir::InterpPart::Str(_) => {}
                    vis_hir::hir::InterpPart::Expr(e)
                    | vis_hir::hir::InterpPart::ExprSpec { expr: e, .. } => {
                        thu_bien_expr(e, text, out)
                    }
                }
            }
        }
    }
}

fn thu_bien_hir(hir: &Hir, text: &str) -> Vec<BienHir> {
    let mut out = Vec::new();
    for it in &hir.items {
        match it {
            HItem::Fn(f) => thu_bien_fn(f, text, &mut out),
            HItem::Rec(r) => {
                for f in &r.fields {
                    if let Some(d) = &f.default {
                        thu_bien_expr(d, text, &mut out);
                    }
                }
            }
            HItem::Enum(e) => {
                for v in &e.variants {
                    for f in &v.fields {
                        if let Some(d) = &f.default {
                            thu_bien_expr(d, text, &mut out);
                        }
                    }
                }
            }
            HItem::Const(c) => thu_bien_expr(&c.value, text, &mut out),
            HItem::Extern(x) => {
                for p in &x.params {
                    if let Some(d) = &p.default {
                        thu_bien_expr(d, text, &mut out);
                    }
                }
            }
            HItem::Trait(t) => {
                for me in &t.methods {
                    thu_bien_fn(me, text, &mut out);
                }
            }
            HItem::Impl(i) => {
                for me in &i.methods {
                    thu_bien_fn(me, text, &mut out);
                }
            }
            HItem::Alias(_) | HItem::Use(_) => {}
        }
    }
    for st in &hir.stmts {
        thu_bien_stmt(st, text, &mut out);
    }
    out
}

fn thu_sym_binder_pat(p: &HPat, out: &mut Vec<u32>) {
    match p {
        HPat::Bind { sym, .. } => out.push(*sym),
        HPat::Tuple { items, .. } | HPat::List { items, .. } | HPat::Ctor { args: items, .. } => {
            for x in items {
                thu_sym_binder_pat(x, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, x) in fields {
                if let Some(x) = x {
                    thu_sym_binder_pat(x, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for x in alts {
                thu_sym_binder_pat(x, out);
            }
        }
        HPat::Range { lo, hi, .. } => {
            if let Some(x) = lo {
                thu_sym_binder_pat(x, out);
            }
            if let Some(x) = hi {
                thu_sym_binder_pat(x, out);
            }
        }
        HPat::Lit { .. } | HPat::Wild { .. } | HPat::Rest { .. } => {}
    }
}

fn thu_sym_binder_cond(c: &HCond, out: &mut Vec<u32>) {
    if let HCond::Let { pat, .. } = c {
        thu_sym_binder_pat(pat, out);
    }
}

fn thu_sym_binder_stmt(st: &HStmt, out: &mut Vec<u32>) {
    match st {
        HStmt::Let { pat, else_, .. } => {
            thu_sym_binder_pat(pat, out);
            if let Some(e) = else_ {
                if let Some(sym) = e.bind_sym {
                    out.push(sym);
                }
                for x in &e.body {
                    thu_sym_binder_stmt(x, out);
                }
            }
        }
        HStmt::Var { sym, .. } => out.push(*sym),
        HStmt::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            thu_sym_binder_cond(cond, out);
            for x in then {
                thu_sym_binder_stmt(x, out);
            }
            for (c, b) in elifs {
                thu_sym_binder_cond(c, out);
                for x in b {
                    thu_sym_binder_stmt(x, out);
                }
            }
            if let Some(b) = else_ {
                for x in b {
                    thu_sym_binder_stmt(x, out);
                }
            }
        }
        HStmt::For { pat, body, .. } => {
            thu_sym_binder_pat(pat, out);
            for x in body {
                thu_sym_binder_stmt(x, out);
            }
        }
        HStmt::While { cond, body, .. } => {
            thu_sym_binder_cond(cond, out);
            for x in body {
                thu_sym_binder_stmt(x, out);
            }
        }
        HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
            for x in body {
                thu_sym_binder_stmt(x, out);
            }
        }
        HStmt::Match { arms, .. } => {
            for a in arms {
                thu_sym_binder_pat(&a.pat, out);
                for x in &a.body {
                    thu_sym_binder_stmt(x, out);
                }
            }
        }
        HStmt::Assign { .. }
        | HStmt::Expr(_)
        | HStmt::Defer { .. }
        | HStmt::Return { .. }
        | HStmt::Break { .. }
        | HStmt::Continue { .. } => {}
    }
}

/// **ST-1295** — nếu token tại `tok` là biến **cấp kịch bản** (`let`/`var`… trong `hir.stmts`),
/// trả `sym` của nó; không khớp (item/trường/thành viên) ⇒ `None`.
pub(crate) fn sym_bien_cap_tep(hir: &Hir, text: &str, ten: &str, tok: Span) -> Option<u32> {
    let mut cap = Vec::new();
    for st in &hir.stmts {
        thu_sym_binder_stmt(st, &mut cap);
    }
    if cap.is_empty() {
        return None;
    }
    for b in thu_bien_hir(hir, text) {
        if b.ten == ten
            && cap.contains(&b.sym)
            && b.span.start <= tok.start
            && tok.end <= b.span.end
        {
            return Some(b.sym);
        }
    }
    None
}

/// **ST-1295** — mọi span xuất hiện thật của biến cấp kịch bản `sym` (binder + use theo HIR, không
/// gồm nhãn trường record, khai báo trường hay truy cập thành viên `.x`).
pub(crate) fn spans_bien_cap_tep(hir: &Hir, text: &str, ten: &str, sym: u32) -> Vec<Span> {
    let mut out: Vec<Span> = thu_bien_hir(hir, text)
        .into_iter()
        .filter(|b| b.sym == sym && b.ten == ten)
        .map(|b| b.span)
        .collect();
    out.sort_by_key(|s| (s.start, s.end));
    out.dedup();
    out
}
