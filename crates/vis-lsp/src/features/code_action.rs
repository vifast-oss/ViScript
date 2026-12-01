// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-270 / ST-399c-d (ADR-007/008)** — `textDocument/codeAction` cho LSP.
//!
//! - `source.fixAll`: "Định dạng tài liệu" — full-document format bằng `vis_fmt::format_mode`.
//! - `quickfix`: thêm `use std.<mod>` cho module stdlib khi thiếu (VS0301 hoặc HIR).

use std::collections::BTreeSet;

use vis_core::value::Value;
use vis_hir::hir::{HExpr, HItem, HStmt};
use vis_syntax::Mode;

use super::dinh_dang::edit_toan_tep;
use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;

const TIEU_DE: &str = "Định dạng tài liệu";
const LOAI_FIXALL: &str = "source.fixAll";
const LOAI_QUICKFIX: &str = "quickfix";

/// `codeActionProvider` của `initialize`.
pub fn provider() -> Value {
    m(vec![(
        "codeActionKinds",
        Value::list(vec![s(LOAI_FIXALL), s(LOAI_QUICKFIX)]),
    )])
}

fn cho_phep(only: Option<&[String]>, kind: &str) -> bool {
    let Some(only) = only else {
        return true;
    };
    if only.is_empty() {
        return true;
    }
    only.iter().any(|o| {
        o == kind
            || kind.starts_with(&(o.clone() + "."))
            || o.starts_with(&(kind.to_string() + "."))
    })
}

fn da_co_use(text: &str, module: &str) -> bool {
    let needle = format!("use std.{module}");
    for line in text.lines() {
        let t = line.trim();
        if t == needle
            || t.starts_with(&format!("{needle} "))
            || t.starts_with(&format!("{needle}\t"))
        {
            return true;
        }
    }
    false
}

/// Vị trí chèn `use std.<mod>`: ngay sau các dòng `#` đầu tệp.
/// Trả `(line, character, new_text_prefix_newline)`.
fn vi_tri_chen_use(text: &str) -> (u32, u32, bool) {
    let mut dong: u32 = 0;
    let mut chi_comment = true;
    let mut thay_comment = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if trimmed.starts_with('#') {
            thay_comment = true;
            dong += 1;
        } else {
            chi_comment = false;
            break;
        }
    }
    if thay_comment && chi_comment && !text.is_empty() {
        // Toàn tệp là comment; nếu dòng cuối không có \n, chèn "\nuse ..." tại EOF.
        if !text.ends_with('\n') {
            let (l, c) = super::vi_tri::vi_tri_utf16(text, text.len());
            return (l, c, true);
        }
    }
    (dong, 0, false)
}

fn tao_quickfix(uri: &str, module: &str, text: &str) -> Value {
    let (line, character, prefix_nl) = vi_tri_chen_use(text);
    let new_text = if prefix_nl {
        format!("\nuse std.{module}\n")
    } else {
        format!("use std.{module}\n")
    };
    m(vec![
        ("title", s(&format!("Thêm `use std.{module}`"))),
        ("kind", s(LOAI_QUICKFIX)),
        (
            "edit",
            m(vec![(
                "changes",
                m(vec![(
                    uri,
                    Value::list(vec![m(vec![
                        (
                            "range",
                            m(vec![
                                (
                                    "start",
                                    m(vec![
                                        ("line", Value::Int(line as i64)),
                                        ("character", Value::Int(character as i64)),
                                    ]),
                                ),
                                (
                                    "end",
                                    m(vec![
                                        ("line", Value::Int(line as i64)),
                                        ("character", Value::Int(character as i64)),
                                    ]),
                                ),
                            ]),
                        ),
                        ("newText", s(&new_text)),
                    ])]),
                )]),
            )]),
        ),
    ])
}

fn quet_expr(e: &HExpr, out: &mut BTreeSet<String>) {
    match e {
        HExpr::Field { base, .. } => {
            if let HExpr::Var { name, sym, .. } = base.as_ref() {
                if sym.is_none() && vis_hir::stdlib::MODULES.contains(&name.as_str()) {
                    out.insert(name.clone());
                }
            }
            quet_expr(base, out);
        }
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
            for (_, v) in named {
                quet_expr(v, out);
            }
        }
        HExpr::Bin { lhs, rhs, .. } => {
            quet_expr(lhs, out);
            quet_expr(rhs, out);
        }
        HExpr::Un { expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Await { expr, .. } => quet_expr(expr, out),
        HExpr::Index { base, index, .. } => {
            quet_expr(base, out);
            quet_expr(index, out);
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            quet_cond(cond, out);
            for st in then {
                quet_stmt(st, out);
            }
            for (c, b) in elifs {
                quet_cond(c, out);
                for st in b {
                    quet_stmt(st, out);
                }
            }
            for st in else_ {
                quet_stmt(st, out);
            }
        }
        HExpr::Match { subject, arms, .. } => {
            quet_expr(subject, out);
            for a in arms {
                for st in &a.body {
                    quet_stmt(st, out);
                }
            }
        }
        HExpr::Lambda { body, .. } => match body {
            vis_hir::hir::HBody::Expr(e) => quet_expr(e, out),
            vis_hir::hir::HBody::Stmts(stmts) => {
                for s in stmts {
                    quet_stmt(s, out);
                }
            }
        },
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for i in items {
                quet_expr(i, out);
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
        HExpr::Opt { value, .. } => {
            if let Some(v) = value {
                quet_expr(v, out);
            }
        }
        HExpr::With { base, fields, .. } => {
            quet_expr(base, out);
            for (_, v) in fields {
                quet_expr(v, out);
            }
        }
        HExpr::Spawn {
            callee,
            args,
            named,
            ..
        } => {
            quet_expr(callee, out);
            for a in args {
                quet_expr(a, out);
            }
            for (_, v) in named {
                quet_expr(v, out);
            }
        }
        HExpr::ChanNew { cap, .. } => quet_expr(cap, out),
        HExpr::Interp { parts, .. } => {
            for p in parts {
                match p {
                    vis_hir::hir::InterpPart::Expr(e)
                    | vis_hir::hir::InterpPart::ExprSpec { expr: e, .. } => quet_expr(e, out),
                    vis_hir::hir::InterpPart::Str(_) => {}
                }
            }
        }
        HExpr::Lit { .. } | HExpr::Var { .. } | HExpr::CmdBlock { .. } | HExpr::Error { .. } => {}
    }
}

fn quet_cond(c: &vis_hir::hir::HCond, out: &mut BTreeSet<String>) {
    match c {
        vis_hir::hir::HCond::Expr(e) => quet_expr(e, out),
        vis_hir::hir::HCond::Let { value, .. } => quet_expr(value, out),
    }
}

fn quet_stmt(st: &HStmt, out: &mut BTreeSet<String>) {
    match st {
        HStmt::Let { init, else_, .. } => {
            quet_expr(init, out);
            if let Some(e) = else_ {
                for s in &e.body {
                    quet_stmt(s, out);
                }
            }
        }
        HStmt::Var { init, .. } => quet_expr(init, out),
        HStmt::Assign { target, value, .. } => {
            quet_expr(target, out);
            quet_expr(value, out);
        }
        HStmt::Expr(e) => quet_expr(e, out),
        HStmt::Return { value, .. } => {
            if let Some(e) = value {
                quet_expr(e, out);
            }
        }
        HStmt::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            quet_cond(cond, out);
            for s in then {
                quet_stmt(s, out);
            }
            for (c, b) in elifs {
                quet_cond(c, out);
                for s in b {
                    quet_stmt(s, out);
                }
            }
            if let Some(b) = else_ {
                for s in b {
                    quet_stmt(s, out);
                }
            }
        }
        HStmt::For { iter, body, .. } => {
            quet_expr(iter, out);
            for s in body {
                quet_stmt(s, out);
            }
        }
        HStmt::While { cond, body, .. } => {
            quet_cond(cond, out);
            for s in body {
                quet_stmt(s, out);
            }
        }
        HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
            for s in body {
                quet_stmt(s, out);
            }
        }
        HStmt::Match { subject, arms, .. } => {
            quet_expr(subject, out);
            for a in arms {
                for s in &a.body {
                    quet_stmt(s, out);
                }
            }
        }
        HStmt::Break { .. } | HStmt::Continue { .. } => {}
    }
}

fn quet_hir_modules(kq: &KetQua, mode: Mode) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if matches!(mode, Mode::Command) {
        return out;
    }
    for it in &kq.hir.items {
        match it {
            HItem::Fn(f) => {
                for s in &f.body {
                    quet_stmt(s, &mut out);
                }
            }
            HItem::Trait(t) => {
                for me in &t.methods {
                    for s in &me.body {
                        quet_stmt(s, &mut out);
                    }
                }
            }
            HItem::Impl(i) => {
                for me in &i.methods {
                    for s in &me.body {
                        quet_stmt(s, &mut out);
                    }
                }
            }
            _ => {}
        }
    }
    for s in &kq.hir.stmts {
        quet_stmt(s, &mut out);
    }
    out.retain(|m| !da_co_use(&kq.text, m));
    out
}

fn quickfix_use_std(kq: &KetQua, uri: &str, mode: Mode, ctx_diags: &[Value]) -> Vec<Value> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut actions = Vec::new();
    let mut pairs: Vec<(String, String)> = kq
        .ds
        .iter()
        .map(|d| (d.ma.to_string(), d.message.clone()))
        .collect();
    for v in ctx_diags {
        if let Value::Map(m) = v {
            let ma = super::jsonrpc::lay(m, "code")
                .and_then(|c| match c {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            let msg = super::jsonrpc::lay(m, "message")
                .and_then(|c| match c {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            if !ma.is_empty() || !msg.is_empty() {
                pairs.push((ma, msg));
            }
        }
    }
    for (ma, msg) in &pairs {
        if ma != "VS0301" {
            continue;
        }
        for module in vis_hir::stdlib::MODULES {
            let pat = format!("std.{module}");
            if !msg.contains(&pat) {
                continue;
            }
            if da_co_use(&kq.text, module) {
                continue;
            }
            seen.insert(module.to_string());
        }
    }
    for module in quet_hir_modules(kq, mode) {
        seen.insert(module);
    }
    for module in seen {
        actions.push(tao_quickfix(uri, &module, &kq.text));
    }
    actions
}

/// Phản hồi `textDocument/codeAction`.
pub fn tra_loi(
    kq: &KetQua,
    uri: &str,
    mode: Mode,
    only: Option<&[String]>,
    ctx_diags: &[Value],
    id: &Value,
) -> Vec<u8> {
    let mut actions: Vec<Value> = Vec::new();

    if cho_phep(only, LOAI_FIXALL) {
        if let Some(edit) = edit_toan_tep(kq, mode) {
            actions.push(m(vec![
                ("title", s(TIEU_DE)),
                ("kind", s(LOAI_FIXALL)),
                (
                    "edit",
                    m(vec![("changes", m(vec![(uri, Value::list(vec![edit]))]))]),
                ),
            ]));
        }
    }

    if cho_phep(only, LOAI_QUICKFIX) {
        actions.extend(quickfix_use_std(kq, uri, mode, ctx_diags));
    }

    phan_hoi(id, Value::list(actions))
}
