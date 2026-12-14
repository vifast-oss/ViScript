// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844c2 (ADR-022 §4)** — kiểm tĩnh capture **chỉ đọc** của `spawn <closure>`.
//!
//! `spawn f(…)` với `f` là `let/var f = fn…` chạy thân trong task: mọi phép gán vào biến
//! **không khai trong closure** (capture hoặc biến cấp tệp) là `VS0413` — tránh người dùng
//! tưởng ghi xuyên ra ngoài (runtime đã snapshot, nhưng lỗi tĩnh rõ hơn).
//!
//! Phạm vi: gán trực tiếp (`x = …`, `x.f = …`, `xs[0] = …`, tuple/list target). Ghi qua
//! method (`xs.push(v)`) và alias phức tạp thuộc nợ riêng — không hứa quá mạnh.

use std::collections::{HashMap, HashSet};

use vis_hir::hir::{HBody, HCond, HExpr, HItem, HPat, HStmt, Hir};
use vis_hir::Symbols;
use vis_syntax::{Diagnostic, Span};

use super::GAN_BAT_BIEN;

type Declared = HashSet<u32>;

struct Lam<'a> {
    declared: Declared,
    body: &'a HBody,
}

/// Duyệt toàn chương trình; báo `VS0413` cho mỗi `(closure, capture)` bị ghi.
pub(crate) fn kiem(hir: &Hir, symbols: &Symbols, diags: &mut Vec<Diagnostic>) {
    let mut bodies: Vec<&[HStmt]> = vec![&hir.stmts];
    for it in &hir.items {
        match it {
            HItem::Fn(f) => bodies.push(&f.body),
            HItem::Impl(im) => {
                for m in &im.methods {
                    bodies.push(&m.body);
                }
            }
            _ => {}
        }
    }
    // **ST-844c3**: gom **một lần toàn chương trình** — closure cấp tệp spawn trong hàm khác
    // vẫn thấy được; sau đó quét mọi thân (kể cả lambda inline) bằng cùng bảng.
    let mut lams: HashMap<u32, Lam<'_>> = HashMap::new();
    for body in &bodies {
        gom_lambda(body, &mut lams);
    }
    let mut seen: HashSet<(u32, u32)> = HashSet::new();
    for body in bodies {
        quet_spawn(body, &lams, symbols, diags, &mut seen);
    }
}

/// Thu mọi binding `let/var … = fn …` trong thân hàm (kể cả khối lồng).
fn gom_lambda<'a>(body: &'a [HStmt], out: &mut HashMap<u32, Lam<'a>>) {
    for st in body {
        match st {
            HStmt::Let {
                pat, init, else_, ..
            } => {
                if let HExpr::Lambda {
                    params, body: b, ..
                } = init
                {
                    let mut declared = collect_declared_body(b);
                    declared.extend(params.iter().map(|p| p.sym));
                    for s in pat_binds(pat) {
                        out.insert(
                            s,
                            Lam {
                                declared: declared.clone(),
                                body: b,
                            },
                        );
                    }
                }
                gom_lambda_expr(init, out);
                if let Some(e) = else_ {
                    gom_lambda(&e.body, out);
                }
            }
            HStmt::Var { sym, init, .. } => {
                if let HExpr::Lambda {
                    params, body: b, ..
                } = init
                {
                    let mut declared = collect_declared_body(b);
                    declared.extend(params.iter().map(|p| p.sym));
                    out.insert(*sym, Lam { declared, body: b });
                }
                gom_lambda_expr(init, out);
            }
            // **ST-844c3**: closure bị gán lại — cập nhật bảng theo lần gán cuối (tuần tự),
            // tránh dùng thân/param cũ gây `VS0413`/`VS0412` sai.
            HStmt::Assign { target, value, .. } => {
                if let (
                    HExpr::Var { sym: Some(sym), .. },
                    HExpr::Lambda {
                        params, body: b, ..
                    },
                ) = (target, value)
                {
                    let mut declared = collect_declared_body(b);
                    declared.extend(params.iter().map(|p| p.sym));
                    out.insert(*sym, Lam { declared, body: b });
                }
                gom_lambda_expr(value, out);
            }
            HStmt::Expr(value) => gom_lambda_expr(value, out),
            HStmt::If {
                then,
                elifs,
                else_,
                cond,
                ..
            } => {
                gom_lambda_cond(cond, out);
                gom_lambda(then, out);
                for (c, b) in elifs {
                    gom_lambda_cond(c, out);
                    gom_lambda(b, out);
                }
                if let Some(b) = else_ {
                    gom_lambda(b, out);
                }
            }
            HStmt::For { iter, body: b, .. } => {
                gom_lambda_expr(iter, out);
                gom_lambda(b, out);
            }
            HStmt::While { cond, body: b, .. } => {
                gom_lambda_cond(cond, out);
                gom_lambda(b, out);
            }
            HStmt::Loop { body: b, .. }
            | HStmt::Scope { body: b, .. }
            | HStmt::Block { body: b, .. } => gom_lambda(b, out),
            HStmt::Return { value: Some(v), .. } => gom_lambda_expr(v, out),
            HStmt::Match { subject, arms, .. } => {
                gom_lambda_expr(subject, out);
                for a in arms {
                    if let Some(g) = &a.guard {
                        gom_lambda_expr(g, out);
                    }
                    gom_lambda(&a.body, out);
                }
            }
            _ => {}
        }
    }
}

fn gom_lambda_cond<'a>(c: &'a HCond, out: &mut HashMap<u32, Lam<'a>>) {
    match c {
        HCond::Expr(e) => gom_lambda_expr(e, out),
        HCond::Let { value, .. } => gom_lambda_expr(value, out),
    }
}

fn gom_lambda_expr<'a>(e: &'a HExpr, out: &mut HashMap<u32, Lam<'a>>) {
    match e {
        HExpr::Lambda { body, .. } => match body {
            HBody::Expr(e) => gom_lambda_expr(e, out),
            HBody::Stmts(st) => gom_lambda(st, out),
        },
        HExpr::Bin { lhs, rhs, .. } => {
            gom_lambda_expr(lhs, out);
            gom_lambda_expr(rhs, out);
        }
        HExpr::Un { expr, .. }
        | HExpr::Field { base: expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Await { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Opt {
            value: Some(expr), ..
        }
        | HExpr::ChanNew { cap: expr, .. } => gom_lambda_expr(expr, out),
        HExpr::Call {
            callee,
            args,
            named,
            ..
        } => {
            gom_lambda_expr(callee, out);
            for a in args {
                gom_lambda_expr(a, out);
            }
            for (_, a) in named {
                gom_lambda_expr(a, out);
            }
        }
        HExpr::Index { base, index, .. } => {
            gom_lambda_expr(base, out);
            gom_lambda_expr(index, out);
        }
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for x in items {
                gom_lambda_expr(x, out);
            }
        }
        HExpr::Map { entries, .. } => {
            for (k, v) in entries {
                gom_lambda_expr(k, out);
                gom_lambda_expr(v, out);
            }
        }
        HExpr::Record { fields, .. } => {
            for (_, v) in fields {
                gom_lambda_expr(v, out);
            }
        }
        HExpr::EnumLit { args, .. } => {
            for a in args {
                gom_lambda_expr(a, out);
            }
        }
        HExpr::With { base, fields, .. } => {
            gom_lambda_expr(base, out);
            for (_, v) in fields {
                gom_lambda_expr(v, out);
            }
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            gom_lambda_cond(cond, out);
            gom_lambda(then, out);
            for (c, b) in elifs {
                gom_lambda_cond(c, out);
                gom_lambda(b, out);
            }
            gom_lambda(else_, out);
        }
        HExpr::Match { subject, arms, .. } => {
            gom_lambda_expr(subject, out);
            for a in arms {
                if let Some(g) = &a.guard {
                    gom_lambda_expr(g, out);
                }
                gom_lambda(&a.body, out);
            }
        }
        HExpr::Spawn { callee, args, .. } => {
            gom_lambda_expr(callee, out);
            for a in args {
                gom_lambda_expr(a, out);
            }
        }
        HExpr::Interp { parts, .. } => {
            for p in parts {
                if let vis_hir::InterpPart::Expr(e)
                | vis_hir::InterpPart::ExprSpec { expr: e, .. } = p
                {
                    gom_lambda_expr(e, out);
                }
            }
        }
        _ => {}
    }
}

/// Tìm `spawn <Var>` và kiểm thân closure tương ứng.
fn quet_spawn(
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
            HStmt::Var { init, .. } | HStmt::Assign { value: init, .. } | HStmt::Expr(init) => {
                quet_spawn_expr(init, lams, symbols, diags, seen)
            }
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
fn ghi_trong_than(body: &HBody, declared: &Declared) -> Vec<(u32, Span)> {
    let mut targets = Vec::new();
    quet_assign_body(body, declared, &mut targets);
    targets
}

fn bao_ghi(symbols: &Symbols, tsym: u32, span: Span, diags: &mut Vec<Diagnostic>) {
    let ten = symbols.name_of(tsym).unwrap_or("<biến>").to_string();
    diags.push(Diagnostic {
        code: GAN_BAT_BIEN,
        message: format!("`spawn` closure chỉ đọc capture; không gán `{ten}` bên trong closure"),
        span,
        line: 0,
        col: 0,
        suggestion: None,
        msg_id: None,
        args: Vec::new(),
    });
}

fn quet_spawn_body(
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

fn quet_spawn_cond(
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

fn quet_spawn_expr(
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
fn quet_assign(body: &[HStmt], declared: &Declared, out: &mut Vec<(u32, Span)>) {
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
            HStmt::Var { init, .. } | HStmt::Expr(init) => quet_assign_expr(init, declared, out),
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

fn quet_assign_cond(c: &HCond, declared: &Declared, out: &mut Vec<(u32, Span)>) {
    match c {
        HCond::Expr(e) => quet_assign_expr(e, declared, out),
        HCond::Let { value, .. } => quet_assign_expr(value, declared, out),
    }
}

fn quet_assign_expr(e: &HExpr, declared: &Declared, out: &mut Vec<(u32, Span)>) {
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

fn collect_declared_body(body: &HBody) -> Declared {
    let mut set = Declared::new();
    match body {
        HBody::Expr(e) => collect_declared_expr(e, &mut set),
        HBody::Stmts(st) => collect_declared_stmt(st, &mut set),
    }
    set
}

fn quet_assign_body(body: &HBody, declared: &Declared, out: &mut Vec<(u32, Span)>) {
    match body {
        HBody::Expr(e) => quet_assign_expr(e, declared, out),
        HBody::Stmts(st) => quet_assign(st, declared, out),
    }
}

fn collect_declared_stmt(body: &[HStmt], set: &mut Declared) {
    for st in body {
        match st {
            HStmt::Let {
                pat, init, else_, ..
            } => {
                set.extend(pat_binds(pat));
                collect_declared_expr(init, set);
                if let Some(e) = else_ {
                    if let Some(s) = e.bind_sym {
                        set.insert(s);
                    }
                    collect_declared_stmt(&e.body, set);
                }
            }
            HStmt::Var { sym, init, .. } => {
                set.insert(*sym);
                collect_declared_expr(init, set);
            }
            HStmt::Assign { value, .. } | HStmt::Expr(value) => collect_declared_expr(value, set),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                collect_declared_cond(cond, set);
                collect_declared_stmt(then, set);
                for (c, b) in elifs {
                    collect_declared_cond(c, set);
                    collect_declared_stmt(b, set);
                }
                if let Some(b) = else_ {
                    collect_declared_stmt(b, set);
                }
            }
            HStmt::For {
                pat, iter, body, ..
            } => {
                set.extend(pat_binds(pat));
                collect_declared_expr(iter, set);
                collect_declared_stmt(body, set);
            }
            HStmt::While { cond, body, .. } => {
                collect_declared_cond(cond, set);
                collect_declared_stmt(body, set);
            }
            HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
                collect_declared_stmt(body, set)
            }
            HStmt::Return { value: Some(v), .. } => collect_declared_expr(v, set),
            HStmt::Match { subject, arms, .. } => {
                collect_declared_expr(subject, set);
                for a in arms {
                    set.extend(pat_binds(&a.pat));
                    if let Some(g) = &a.guard {
                        collect_declared_expr(g, set);
                    }
                    collect_declared_stmt(&a.body, set);
                }
            }
            _ => {}
        }
    }
}

fn collect_declared_cond(c: &HCond, set: &mut Declared) {
    match c {
        HCond::Expr(e) => collect_declared_expr(e, set),
        HCond::Let { pat, value, .. } => {
            set.extend(pat_binds(pat));
            collect_declared_expr(value, set);
        }
    }
}

fn collect_declared_expr(e: &HExpr, set: &mut Declared) {
    match e {
        HExpr::Lambda { params, body, .. } => {
            set.extend(params.iter().map(|p| p.sym));
            match body {
                HBody::Expr(e) => collect_declared_expr(e, set),
                HBody::Stmts(st) => collect_declared_stmt(st, set),
            }
        }
        HExpr::Bin { lhs, rhs, .. } => {
            collect_declared_expr(lhs, set);
            collect_declared_expr(rhs, set);
        }
        HExpr::Un { expr, .. }
        | HExpr::Field { base: expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Await { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Opt {
            value: Some(expr), ..
        }
        | HExpr::ChanNew { cap: expr, .. } => collect_declared_expr(expr, set),
        HExpr::Call {
            callee,
            args,
            named,
            ..
        } => {
            collect_declared_expr(callee, set);
            for a in args {
                collect_declared_expr(a, set);
            }
            for (_, a) in named {
                collect_declared_expr(a, set);
            }
        }
        HExpr::Index { base, index, .. } => {
            collect_declared_expr(base, set);
            collect_declared_expr(index, set);
        }
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for x in items {
                collect_declared_expr(x, set);
            }
        }
        HExpr::Map { entries, .. } => {
            for (k, v) in entries {
                collect_declared_expr(k, set);
                collect_declared_expr(v, set);
            }
        }
        HExpr::Record { fields, .. } => {
            for (_, v) in fields {
                collect_declared_expr(v, set);
            }
        }
        HExpr::EnumLit { args, .. } => {
            for a in args {
                collect_declared_expr(a, set);
            }
        }
        HExpr::With { base, fields, .. } => {
            collect_declared_expr(base, set);
            for (_, v) in fields {
                collect_declared_expr(v, set);
            }
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            collect_declared_cond(cond, set);
            collect_declared_stmt(then, set);
            for (c, b) in elifs {
                collect_declared_cond(c, set);
                collect_declared_stmt(b, set);
            }
            collect_declared_stmt(else_, set);
        }
        HExpr::Match { subject, arms, .. } => {
            collect_declared_expr(subject, set);
            for a in arms {
                set.extend(pat_binds(&a.pat));
                if let Some(g) = &a.guard {
                    collect_declared_expr(g, set);
                }
                collect_declared_stmt(&a.body, set);
            }
        }
        HExpr::Spawn { callee, args, .. } => {
            collect_declared_expr(callee, set);
            for a in args {
                collect_declared_expr(a, set);
            }
        }
        HExpr::Interp { parts, .. } => {
            for p in parts {
                if let vis_hir::InterpPart::Expr(e)
                | vis_hir::InterpPart::ExprSpec { expr: e, .. } = p
                {
                    collect_declared_expr(e, set);
                }
            }
        }
        _ => {}
    }
}

fn pat_binds(pat: &HPat) -> Vec<u32> {
    let mut out = Vec::new();
    pat_binds_vao(pat, &mut out);
    out
}

fn pat_binds_vao(pat: &HPat, out: &mut Vec<u32>) {
    match pat {
        HPat::Bind { sym, .. } => out.push(*sym),
        HPat::Ctor { args, .. } | HPat::Tuple { items: args, .. } => {
            for p in args {
                pat_binds_vao(p, out);
            }
        }
        HPat::List { items, rest, .. } => {
            for p in items {
                pat_binds_vao(p, out);
            }
            if let Some(r) = rest {
                pat_binds_vao(r, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, p) in fields {
                if let Some(p) = p {
                    pat_binds_vao(p, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for p in alts {
                pat_binds_vao(p, out);
            }
        }
        _ => {}
    }
}

/// Sym gốc của đích gán: `x`, `x.f`, `xs[i]`, tuple/list đích.
fn target_root(target: &HExpr) -> Option<u32> {
    match target {
        HExpr::Var { sym, .. } => *sym,
        HExpr::Field { base, .. } | HExpr::Index { base, .. } => target_root(base),
        HExpr::Tuple { items, .. } | HExpr::List { items, .. } => {
            items.iter().find_map(target_root)
        }
        _ => None,
    }
}
