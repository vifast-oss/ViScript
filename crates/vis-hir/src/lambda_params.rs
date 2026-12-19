// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844c2 (ADR-022 §4)** — tham số của lambda đã buộc (`let f = fn…`) và xếp đối số
//! `--tên` cho `spawn <closure>`.
//!
//! Bộ hạ HIR không mang "bảng lambda" riêng; tyck, codegen và interp cùng quét HIR bằng
//! [`gom`] để biết thứ tự tham số của closure. Quy ước khớp hàm thường: đối số vị trí đứng
//! trước, đối số `--tên` khớp theo **tên khai báo**, thiếu thì dùng `default` của lambda.

use std::collections::HashMap;

use crate::hir::{HBody, HCond, HExpr, HItem, HParam, HPat, HStmt, Hir};

/// Quét mọi thân hàm/method cấp tệp (và câu lệnh cấp tệp) để gom `sym → tham số lambda`.
///
/// Chỉ nhận binding **trực tiếp** `let/var <pat> = fn …` (đúng dạng `spawn f(…)` dùng được);
/// lambda lồng trong biểu thức khác không có tên ổn định nên bỏ qua.
pub fn gom(hir: &Hir) -> HashMap<u32, Vec<HParam>> {
    let mut out = HashMap::new();
    quet_stmts(&hir.stmts, &mut out);
    for it in &hir.items {
        match it {
            HItem::Fn(f) => quet_stmts(&f.body, &mut out),
            HItem::Impl(im) => {
                for m in &im.methods {
                    quet_stmts(&m.body, &mut out);
                }
            }
            HItem::Const(c) => quet_expr(&c.value, &mut out),
            _ => {}
        }
    }
    out
}

fn quet_stmts(body: &[HStmt], out: &mut HashMap<u32, Vec<HParam>>) {
    for st in body {
        match st {
            HStmt::Let {
                pat, init, else_, ..
            } => {
                dang_ky(pat, init, out);
                quet_expr(init, out);
                if let Some(e) = else_ {
                    quet_stmts(&e.body, out);
                }
            }
            HStmt::Var { sym, init, .. } => {
                if let HExpr::Lambda { params, .. } = init {
                    out.insert(*sym, params.clone());
                }
                quet_expr(init, out);
            }
            // **ST-844c3**: closure gán lại — bảng theo lần gán cuối (tuần tự).
            HStmt::Assign { target, value, .. } => {
                if let (HExpr::Var { sym: Some(sym), .. }, HExpr::Lambda { params, .. }) =
                    (target, value)
                {
                    out.insert(*sym, params.clone());
                }
                quet_expr(value, out);
            }
            HStmt::Expr(value) | HStmt::Defer { expr: value, .. } => quet_expr(value, out),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                quet_cond(cond, out);
                quet_stmts(then, out);
                for (c, b) in elifs {
                    quet_cond(c, out);
                    quet_stmts(b, out);
                }
                if let Some(b) = else_ {
                    quet_stmts(b, out);
                }
            }
            HStmt::For { iter, body: b, .. } => {
                quet_expr(iter, out);
                quet_stmts(b, out);
            }
            HStmt::While { cond, body: b, .. } => {
                quet_cond(cond, out);
                quet_stmts(b, out);
            }
            HStmt::Loop { body: b, .. }
            | HStmt::Scope { body: b, .. }
            | HStmt::Block { body: b, .. } => quet_stmts(b, out),
            HStmt::Return { value: Some(v), .. } => quet_expr(v, out),
            HStmt::Match { subject, arms, .. } => {
                quet_expr(subject, out);
                for a in arms {
                    if let Some(g) = &a.guard {
                        quet_expr(g, out);
                    }
                    quet_stmts(&a.body, out);
                }
            }
            _ => {}
        }
    }
}

fn dang_ky(pat: &HPat, init: &HExpr, out: &mut HashMap<u32, Vec<HParam>>) {
    let HExpr::Lambda { params, .. } = init else {
        return;
    };
    let mut syms = Vec::new();
    pat_syms(pat, &mut syms);
    for s in syms {
        out.insert(s, params.clone());
    }
}

fn quet_cond(c: &HCond, out: &mut HashMap<u32, Vec<HParam>>) {
    match c {
        HCond::Expr(e) => quet_expr(e, out),
        HCond::Let { value, .. } => quet_expr(value, out),
    }
}

fn quet_expr(e: &HExpr, out: &mut HashMap<u32, Vec<HParam>>) {
    match e {
        HExpr::Bin { lhs, rhs, .. } => {
            quet_expr(lhs, out);
            quet_expr(rhs, out);
        }
        HExpr::Un { expr, .. }
        | HExpr::Field { base: expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Await { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Opt {
            value: Some(expr), ..
        }
        | HExpr::ChanNew { cap: expr, .. } => quet_expr(expr, out),
        HExpr::Call {
            callee,
            args,
            named,
            ..
        } => {
            quet_expr(callee, out);
            for a in args {
                quet_expr(a, out);
            }
            for (_, a) in named {
                quet_expr(a, out);
            }
        }
        HExpr::Index { base, index, .. } => {
            quet_expr(base, out);
            quet_expr(index, out);
        }
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for x in items {
                quet_expr(x, out);
            }
        }
        HExpr::Map { entries, .. } => {
            for (k, v) in entries {
                quet_expr(k, out);
                quet_expr(v, out);
            }
        }
        HExpr::Record { fields, .. } => {
            for (_, v) in fields {
                quet_expr(v, out);
            }
        }
        HExpr::EnumLit { args, .. } => {
            for a in args {
                quet_expr(a, out);
            }
        }
        HExpr::With { base, fields, .. } => {
            quet_expr(base, out);
            for (_, v) in fields {
                quet_expr(v, out);
            }
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            quet_cond(cond, out);
            quet_stmts(then, out);
            for (c, b) in elifs {
                quet_cond(c, out);
                quet_stmts(b, out);
            }
            quet_stmts(else_, out);
        }
        HExpr::Match { subject, arms, .. } => {
            quet_expr(subject, out);
            for a in arms {
                if let Some(g) = &a.guard {
                    quet_expr(g, out);
                }
                quet_stmts(&a.body, out);
            }
        }
        HExpr::Lambda { body, .. } => match body {
            HBody::Expr(e) => quet_expr(e, out),
            HBody::Stmts(st) => quet_stmts(st, out),
        },
        HExpr::Spawn { callee, args, .. } => {
            quet_expr(callee, out);
            for a in args {
                quet_expr(a, out);
            }
        }
        HExpr::Interp { parts, .. } => {
            for p in parts {
                if let crate::hir::InterpPart::Expr(e)
                | crate::hir::InterpPart::ExprSpec { expr: e, .. } = p
                {
                    quet_expr(e, out);
                }
            }
        }
        _ => {}
    }
}

fn pat_syms(pat: &HPat, out: &mut Vec<u32>) {
    match pat {
        HPat::Bind { sym, .. } => out.push(*sym),
        HPat::Ctor { args, .. } | HPat::Tuple { items: args, .. } => {
            for p in args {
                pat_syms(p, out);
            }
        }
        HPat::List { items, rest, .. } => {
            for p in items {
                pat_syms(p, out);
            }
            if let Some(r) = rest {
                pat_syms(r, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, p) in fields {
                if let Some(p) = p {
                    pat_syms(p, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for p in alts {
                pat_syms(p, out);
            }
        }
        _ => {}
    }
}

/// Xếp đối số của `spawn <closure>` theo thứ tự tham số khai báo.
///
/// Trả **một biểu thức cho mỗi tham số** (kể cả `default` khi người gọi bỏ trống), nên nơi
/// gọi chỉ cần đánh giá tuần tự danh sách này — không cần bảng tên lúc chạy.
/// **ST-1242** — lỗi xếp đối số closure có khoá mẫu catalog + args (đủ 5 ngữ ở `vis-diag`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoiXep {
    pub key: &'static str,
    pub args: Vec<String>,
}

pub fn xep_tham_so(
    params: &[HParam],
    args: &[HExpr],
    named: &[(String, HExpr)],
) -> Result<Vec<HExpr>, LoiXep> {
    if args.len() > params.len() {
        return Err(LoiXep {
            key: "t0319",
            args: vec![params.len().to_string(), args.len().to_string()],
        });
    }
    let mut theo_ten: HashMap<&str, HExpr> = HashMap::new();
    for (n, e) in named {
        if !params.iter().any(|p| p.name == *n) {
            return Err(LoiXep {
                key: "t0320",
                args: vec![n.clone()],
            });
        }
        if params.iter().take(args.len()).any(|p| p.name == *n) {
            return Err(LoiXep {
                key: "t0321",
                args: vec![n.clone()],
            });
        }
        if theo_ten.insert(n.as_str(), e.clone()).is_some() {
            return Err(LoiXep {
                key: "t0322",
                args: vec![n.clone()],
            });
        }
    }
    let mut out = Vec::with_capacity(params.len());
    for (i, p) in params.iter().enumerate() {
        if let Some(e) = args.get(i) {
            out.push(e.clone());
        } else if let Some(e) = theo_ten.get(p.name.as_str()) {
            out.push(e.clone());
        } else if let Some(d) = &p.default {
            out.push(d.clone());
        } else {
            return Err(LoiXep {
                key: "t0323",
                args: vec![p.name.clone()],
            });
        }
    }
    Ok(out)
}

/// **ST-844c3** — hoán vị để giữ **thứ tự đánh giá nguồn** (SPEC §4.6: vị trí trước, tên sau,
/// giữ nguyên thứ tự viết) rồi xếp giá trị theo tham số khai báo.
///
/// Trả `map[tham_số] = chỉ số trong dãy nguồn` (`args` nối `named`). Không hỗ trợ `default`
/// (lambda hiện chưa có default); thiếu tham số ⇒ lỗi.
pub fn xep_nguon(
    params: &[HParam],
    args: &[HExpr],
    named: &[(String, HExpr)],
) -> Result<Vec<usize>, String> {
    if args.len() > params.len() {
        return Err(format!(
            "closure cần tối đa {} đối số, được {} đối số vị trí",
            params.len(),
            args.len()
        ));
    }
    let mut theo_ten: HashMap<&str, usize> = HashMap::new();
    for (i, (n, _)) in named.iter().enumerate() {
        if !params.iter().any(|p| p.name == *n) {
            return Err(format!("closure không có tham số `{n}`"));
        }
        if params.iter().take(args.len()).any(|p| p.name == *n) {
            return Err(format!("tham số `{n}` vừa truyền vị trí vừa truyền tên"));
        }
        if theo_ten.insert(n.as_str(), args.len() + i).is_some() {
            return Err(format!("tham số `{n}` truyền tên hai lần"));
        }
    }
    let mut out = Vec::with_capacity(params.len());
    for (i, p) in params.iter().enumerate() {
        if i < args.len() {
            out.push(i);
        } else if let Some(k) = theo_ten.get(p.name.as_str()) {
            out.push(*k);
        } else if p.default.is_some() {
            return Err(format!(
                "tham số `{}` có default chưa hỗ trợ trong `spawn` closure",
                p.name
            ));
        } else {
            return Err(format!("thiếu đối số `{}` của closure", p.name));
        }
    }
    Ok(out)
}
