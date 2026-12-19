// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — quét spawn/assign tách cơ cấu từ `tyck/capture_tinh.rs`.
use super::*;

/// Tìm `spawn <Var>` và kiểm thân closure tương ứng.
pub(super) fn quet_spawn(
    body: &[HStmt],
    lams: &HashMap<u32, Lam<'_>>,
    symbols: &Symbols,
    diags: &mut Vec<Diagnostic>,
    seen: &mut HashSet<(u32, u32)>,
) {
    for st in body {
        match st {
            // **ST-844c3**: quét cả khối `let … else:` — closure/spawn trong else cũng phải kiểm.
            HStmt::Let { init, else_, .. } => {
                quet_spawn_expr(init, lams, symbols, diags, seen);
                if let Some(e) = else_ {
                    quet_spawn(&e.body, lams, symbols, diags, seen);
                }
            }
            HStmt::Var { init, .. }
            | HStmt::Assign { value: init, .. }
            | HStmt::Expr(init)
            | HStmt::Defer { expr: init, .. } => quet_spawn_expr(init, lams, symbols, diags, seen),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                quet_spawn_cond(cond, lams, symbols, diags, seen);
                quet_spawn(then, lams, symbols, diags, seen);
                for (c, b) in elifs {
                    quet_spawn_cond(c, lams, symbols, diags, seen);
                    quet_spawn(b, lams, symbols, diags, seen);
                }
                if let Some(b) = else_ {
                    quet_spawn(b, lams, symbols, diags, seen);
                }
            }
            HStmt::For { iter, body: b, .. } => {
                quet_spawn_expr(iter, lams, symbols, diags, seen);
                quet_spawn(b, lams, symbols, diags, seen);
            }
            HStmt::While { cond, body: b, .. } => {
                quet_spawn_cond(cond, lams, symbols, diags, seen);
                quet_spawn(b, lams, symbols, diags, seen);
            }
            HStmt::Loop { body: b, .. }
            | HStmt::Scope { body: b, .. }
            | HStmt::Block { body: b, .. } => quet_spawn(b, lams, symbols, diags, seen),
            HStmt::Return { value: Some(v), .. } => quet_spawn_expr(v, lams, symbols, diags, seen),
            HStmt::Match { subject, arms, .. } => {
                quet_spawn_expr(subject, lams, symbols, diags, seen);
                for a in arms {
                    if let Some(g) = &a.guard {
                        quet_spawn_expr(g, lams, symbols, diags, seen);
                    }
                    quet_spawn(&a.body, lams, symbols, diags, seen);
                }
            }
            _ => {}
        }
    }
}

/// Gán vào biến **không khai trong lambda** trong thân closure.
pub(super) fn ghi_trong_than(body: &HBody, declared: &Declared) -> Vec<(u32, Span)> {
    let mut targets = Vec::new();
    quet_assign_body(body, declared, &mut targets);
    targets
}

pub(super) fn bao_ghi(symbols: &Symbols, tsym: u32, span: Span, diags: &mut Vec<Diagnostic>) {
    let ten = symbols.name_of(tsym).unwrap_or("<biến>").to_string();
    let args = vec![ten.clone()];
    diags.push(Diagnostic {
        code: GAN_BAT_BIEN,
        message: vis_diag::msg_catalog_vi("t0347", &args).unwrap_or_else(|| {
            format!("`spawn` closure chỉ đọc capture; không gán `{ten}` bên trong closure")
        }),
        span,
        line: 0,
        col: 0,
        suggestion: None,
        msg_id: vis_diag::catalog_id("t0347").map(vis_diag::MsgId::Catalog),
        args,
    });
}

pub(super) fn quet_spawn_body(
    body: &HBody,
    lams: &HashMap<u32, Lam<'_>>,
    symbols: &Symbols,
    diags: &mut Vec<Diagnostic>,
    seen: &mut HashSet<(u32, u32)>,
) {
    match body {
        HBody::Expr(e) => quet_spawn_expr(e, lams, symbols, diags, seen),
        HBody::Stmts(st) => quet_spawn(st, lams, symbols, diags, seen),
    }
}

pub(super) fn quet_spawn_cond(
    c: &HCond,
    lams: &HashMap<u32, Lam<'_>>,
    symbols: &Symbols,
    diags: &mut Vec<Diagnostic>,
    seen: &mut HashSet<(u32, u32)>,
) {
    match c {
        HCond::Expr(e) => quet_spawn_expr(e, lams, symbols, diags, seen),
        HCond::Let { value, .. } => quet_spawn_expr(value, lams, symbols, diags, seen),
    }
}

pub(super) fn quet_spawn_expr(
    e: &HExpr,
    lams: &HashMap<u32, Lam<'_>>,
    symbols: &Symbols,
    diags: &mut Vec<Diagnostic>,
    seen: &mut HashSet<(u32, u32)>,
) {
    match e {
        HExpr::Spawn { callee, args, .. } => {
            match &**callee {
                HExpr::Var { sym: Some(sym), .. } => {
                    if let Some(lam) = lams.get(sym) {
                        for (tsym, span) in ghi_trong_than(lam.body, &lam.declared) {
                            if seen.insert((*sym, tsym)) {
                                bao_ghi(symbols, tsym, span, diags);
                            }
                        }
                    }
                }
                // **ST-844c2**: lambda inline `spawn (fn…)(…)` cũng chỉ đọc capture.
                HExpr::Lambda { params, body, .. } => {
                    let mut declared = collect_declared_body(body);
                    declared.extend(params.iter().map(|p| p.sym));
                    for (tsym, span) in ghi_trong_than(body, &declared) {
                        bao_ghi(symbols, tsym, span, diags);
                    }
                    // **ST-844c3**: spawn lồng trong thân lambda inline vẫn phải quét.
                    quet_spawn_body(body, lams, symbols, diags, seen);
                }
                _ => {}
            }
            for a in args {
                quet_spawn_expr(a, lams, symbols, diags, seen);
            }
        }
        HExpr::Lambda { body, .. } => {
            quet_spawn_body(body, lams, symbols, diags, seen);
        }
        HExpr::Bin { lhs, rhs, .. } => {
            quet_spawn_expr(lhs, lams, symbols, diags, seen);
            quet_spawn_expr(rhs, lams, symbols, diags, seen);
        }
        HExpr::Un { expr, .. }
        | HExpr::Field { base: expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Await { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Opt {
            value: Some(expr), ..
        }
        | HExpr::ChanNew { cap: expr, .. } => quet_spawn_expr(expr, lams, symbols, diags, seen),
        HExpr::Call {
            callee,
            args,
            named,
            ..
        } => {
            quet_spawn_expr(callee, lams, symbols, diags, seen);
            for a in args {
                quet_spawn_expr(a, lams, symbols, diags, seen);
            }
            for (_, a) in named {
                quet_spawn_expr(a, lams, symbols, diags, seen);
            }
        }
        HExpr::Index { base, index, .. } => {
            quet_spawn_expr(base, lams, symbols, diags, seen);
            quet_spawn_expr(index, lams, symbols, diags, seen);
        }
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for x in items {
                quet_spawn_expr(x, lams, symbols, diags, seen);
            }
        }
        HExpr::Map { entries, .. } => {
            for (k, v) in entries {
                quet_spawn_expr(k, lams, symbols, diags, seen);
                quet_spawn_expr(v, lams, symbols, diags, seen);
            }
        }
        HExpr::Record { fields, .. } => {
            for (_, v) in fields {
                quet_spawn_expr(v, lams, symbols, diags, seen);
            }
        }
        HExpr::EnumLit { args, .. } => {
            for a in args {
                quet_spawn_expr(a, lams, symbols, diags, seen);
            }
        }
        HExpr::With { base, fields, .. } => {
            quet_spawn_expr(base, lams, symbols, diags, seen);
            for (_, v) in fields {
                quet_spawn_expr(v, lams, symbols, diags, seen);
            }
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            quet_spawn_cond(cond, lams, symbols, diags, seen);
            quet_spawn(then, lams, symbols, diags, seen);
            for (c, b) in elifs {
                quet_spawn_cond(c, lams, symbols, diags, seen);
                quet_spawn(b, lams, symbols, diags, seen);
            }
            quet_spawn(else_, lams, symbols, diags, seen);
        }
        HExpr::Match { subject, arms, .. } => {
            quet_spawn_expr(subject, lams, symbols, diags, seen);
            for a in arms {
                if let Some(g) = &a.guard {
                    quet_spawn_expr(g, lams, symbols, diags, seen);
                }
                quet_spawn(&a.body, lams, symbols, diags, seen);
            }
        }
        HExpr::Interp { parts, .. } => {
            for p in parts {
                if let vis_hir::InterpPart::Expr(e)
                | vis_hir::InterpPart::ExprSpec { expr: e, .. } = p
                {
                    quet_spawn_expr(e, lams, symbols, diags, seen);
                }
            }
        }
        _ => {}
    }
}

/// Gán trong thân closure: target là biến **không khai trong closure** ⇒ capture bị ghi.
pub(super) fn quet_assign(body: &[HStmt], declared: &Declared, out: &mut Vec<(u32, Span)>) {
    for st in body {
        match st {
            HStmt::Assign { target, value, .. } => {
                if let Some(sym) = target_root(target) {
                    if !declared.contains(&sym) {
                        out.push((sym, target.span()));
                    }
                }
                quet_assign_expr(value, declared, out);
            }
            HStmt::Let { init, else_, .. } => {
                quet_assign_expr(init, declared, out);
                if let Some(e) = else_ {
                    quet_assign(&e.body, declared, out);
                }
            }
            HStmt::Var { init, .. } | HStmt::Expr(init) | HStmt::Defer { expr: init, .. } => {
                quet_assign_expr(init, declared, out)
            }
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                quet_assign_cond(cond, declared, out);
                quet_assign(then, declared, out);
                for (c, b) in elifs {
                    quet_assign_cond(c, declared, out);
                    quet_assign(b, declared, out);
                }
                if let Some(b) = else_ {
                    quet_assign(b, declared, out);
                }
            }
            HStmt::For { iter, body: b, .. } => {
                quet_assign_expr(iter, declared, out);
                quet_assign(b, declared, out);
            }
            HStmt::While { cond, body: b, .. } => {
                quet_assign_cond(cond, declared, out);
                quet_assign(b, declared, out);
            }
            HStmt::Loop { body: b, .. }
            | HStmt::Scope { body: b, .. }
            | HStmt::Block { body: b, .. } => quet_assign(b, declared, out),
            HStmt::Return { value: Some(v), .. } => quet_assign_expr(v, declared, out),
            HStmt::Match { subject, arms, .. } => {
                quet_assign_expr(subject, declared, out);
                for a in arms {
                    if let Some(g) = &a.guard {
                        quet_assign_expr(g, declared, out);
                    }
                    quet_assign(&a.body, declared, out);
                }
            }
            _ => {}
        }
    }
}

pub(super) fn quet_assign_cond(c: &HCond, declared: &Declared, out: &mut Vec<(u32, Span)>) {
    match c {
        HCond::Expr(e) => quet_assign_expr(e, declared, out),
        HCond::Let { value, .. } => quet_assign_expr(value, declared, out),
    }
}

pub(super) fn quet_assign_expr(e: &HExpr, declared: &Declared, out: &mut Vec<(u32, Span)>) {
    match e {
        HExpr::Bin { lhs, rhs, .. } => {
            quet_assign_expr(lhs, declared, out);
            quet_assign_expr(rhs, declared, out);
        }
        HExpr::Un { expr, .. }
        | HExpr::Field { base: expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Await { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Opt {
            value: Some(expr), ..
        }
        | HExpr::ChanNew { cap: expr, .. } => quet_assign_expr(expr, declared, out),
        HExpr::Call {
            callee,
            args,
            named,
            ..
        } => {
            quet_assign_expr(callee, declared, out);
            for a in args {
                quet_assign_expr(a, declared, out);
            }
            for (_, a) in named {
                quet_assign_expr(a, declared, out);
            }
        }
        HExpr::Index { base, index, .. } => {
            quet_assign_expr(base, declared, out);
            quet_assign_expr(index, declared, out);
        }
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for x in items {
                quet_assign_expr(x, declared, out);
            }
        }
        HExpr::Map { entries, .. } => {
            for (k, v) in entries {
                quet_assign_expr(k, declared, out);
                quet_assign_expr(v, declared, out);
            }
        }
        HExpr::Record { fields, .. } => {
            for (_, v) in fields {
                quet_assign_expr(v, declared, out);
            }
        }
        HExpr::EnumLit { args, .. } => {
            for a in args {
                quet_assign_expr(a, declared, out);
            }
        }
        HExpr::With { base, fields, .. } => {
            quet_assign_expr(base, declared, out);
            for (_, v) in fields {
                quet_assign_expr(v, declared, out);
            }
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            quet_assign_cond(cond, declared, out);
            quet_assign(then, declared, out);
            for (c, b) in elifs {
                quet_assign_cond(c, declared, out);
                quet_assign(b, declared, out);
            }
            quet_assign(else_, declared, out);
        }
        HExpr::Match { subject, arms, .. } => {
            quet_assign_expr(subject, declared, out);
            for a in arms {
                if let Some(g) = &a.guard {
                    quet_assign_expr(g, declared, out);
                }
                quet_assign(&a.body, declared, out);
            }
        }
        HExpr::Lambda { body, .. } => match body {
            HBody::Expr(e) => quet_assign_expr(e, declared, out),
            HBody::Stmts(st) => quet_assign(st, declared, out),
        },
        HExpr::Spawn { callee, args, .. } => {
            quet_assign_expr(callee, declared, out);
            for a in args {
                quet_assign_expr(a, declared, out);
            }
        }
        HExpr::Interp { parts, .. } => {
            for p in parts {
                if let vis_hir::InterpPart::Expr(e)
                | vis_hir::InterpPart::ExprSpec { expr: e, .. } = p
                {
                    quet_assign_expr(e, declared, out);
                }
            }
        }
        _ => {}
    }
}
