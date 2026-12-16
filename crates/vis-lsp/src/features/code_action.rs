// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-270 / ST-399c-d (ADR-007/008)** — `textDocument/codeAction` cho LSP.
//!
//! - `source.fixAll`: "Định dạng tài liệu" — full-document format bằng `vis_fmt::format_mode`.
//! - `quickfix`: thêm `use std/<mod>` cho module stdlib khi thiếu (VS0301 hoặc HIR).

use std::collections::BTreeSet;

use vis_core::value::Value;
use vis_hir::hir::{FnKind, HExpr, HItem, HStmt};
use vis_hir::ty::Type;
use vis_syntax::{Kind, Mode};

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

/// **ST-868 (VD-894)**: đã có namespace `std/<module>` chưa (kể cả `use std: a, b`,
/// `use std/a, std/b`, `as` hay khối thụt lề) — đọc từ `HItem::Use` thay vì quét dòng.
fn da_co_use(kq: &KetQua, module: &str) -> bool {
    kq.hir.items.iter().any(|it| {
        matches!(
            it,
            HItem::Use(u)
                if u.mode == vis_hir::hir::UseMode::Namespace
                    && u.path.first().map(String::as_str) == Some("std")
                    && u.path.get(1).map(String::as_str) == Some(module)
        )
    })
}

/// Ánh xạ bí danh namespace → module `std/<m>` (`use std/fs as f` ⇒ `f -> fs`).
fn std_ns_map(kq: &KetQua) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    for it in &kq.hir.items {
        if let HItem::Use(u) = it {
            if u.mode == vis_hir::hir::UseMode::Namespace
                && u.path.first().map(String::as_str) == Some("std")
            {
                if let Some(m) = u.path.get(1) {
                    let alias = u.alias.clone().unwrap_or_else(|| m.clone());
                    out.insert(alias, m.clone());
                }
            }
        }
    }
    out
}

/// Vị trí chèn `use std/<mod>`: ngay sau các dòng `#` đầu tệp.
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
        format!("\nuse std/{module}\n")
    } else {
        format!("use std/{module}\n")
    };
    m(vec![
        ("title", s(&format!("Thêm `use std/{module}`"))),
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
    out.retain(|m| !da_co_use(kq, m));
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
            let pat = format!("std/{module}");
            if !msg.contains(&pat) {
                continue;
            }
            if da_co_use(kq, module) {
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

/// Loại `cap[...]` của một kiểu tham số đã resolve (`cap[Dir]` ⇒ `Some("Dir")`).
fn cap_kind(ty: &Type) -> Option<&str> {
    let Type::TypeRef { name, args } = ty else {
        return None;
    };
    if name != "cap" || args.len() != 1 {
        return None;
    }
    match &args[0] {
        Type::TypeRef { name, args } if args.is_empty() => Some(name.as_str()),
        _ => None,
    }
}

/// Tên tham số chưa dùng: `base`, `base2`, `base3`…
fn ten_chua_dung(base: &str, da_dung: &mut BTreeSet<String>) -> String {
    if da_dung.insert(base.to_string()) {
        return base.to_string();
    }
    let mut i = 2u32;
    loop {
        let ten = format!("{base}{i}");
        if da_dung.insert(ten.clone()) {
            return ten;
        }
        i += 1;
    }
}

/// Khai báo cap an toàn mặc định: Dir = cwd, Net = loopback, Proc = không allowlist.
fn cap_decl(kind: &str, ten: &str) -> Option<String> {
    match kind {
        "Dir" => Some(format!("{ten}: cap[Dir] @ p\".\"")),
        "Net" => Some(format!("{ten}: cap[Net] @ \"localhost\"")),
        "Proc" => Some(format!("{ten}: cap[Proc]")),
        _ => None,
    }
}

/// **B5b (VD-764)** — quick-fix thêm tham số `cap[...]` còn thiếu cho `main` khi thân hàm gọi
/// `fs.*`/`net.*`/`proc.*`. Trả `(byte chèn, có tham số sẵn, các loại cap thiếu)`.
fn cap_con_thieu(kq: &KetQua, mode: Mode) -> Option<(usize, bool, Vec<&'static str>)> {
    if matches!(mode, Mode::Command) {
        return None;
    }
    let f = kq.hir.items.iter().find_map(|it| match it {
        HItem::Fn(f) if f.name == "main" && f.kind == FnKind::Fn => Some(f),
        _ => None,
    })?;
    let mut da_khai: BTreeSet<&str> = BTreeSet::new();
    for p in &f.params {
        if let Some(k) = cap_kind(&p.ty) {
            da_khai.insert(k);
        }
    }
    let parsed = vis_syntax::parse(&kq.text, mode);
    let toks = &parsed.cst.tokens;
    let ns_map = std_ns_map(kq);
    let mut thay_main = false;
    let mut chen: Option<usize> = None;
    let mut sau_chen = 0usize;
    let mut can: BTreeSet<&'static str> = BTreeSet::new();
    for (i, t) in toks.iter().enumerate() {
        if t.span.start < f.span.start || t.span.end > f.span.end {
            continue;
        }
        if !thay_main && t.kind == Kind::Ident && t.text == "main" {
            thay_main = true;
            continue;
        }
        if thay_main && chen.is_none() && t.is_punct("(") {
            chen = Some(t.span.end);
            sau_chen = i + 1;
            continue;
        }
        if !thay_main || t.kind != Kind::Ident {
            continue;
        }
        let Some(dot) = toks.get(i + 1) else { continue };
        let Some(ham) = toks.get(i + 2) else { continue };
        if !dot.is_punct(".") || ham.kind != Kind::Ident {
            continue;
        }
        // Bỏ qua `obj.fs.read` (không phải module toàn cục) và module **chưa** `use`
        // (khi đó quick-fix `use std/<m>` mới là sửa đúng, không thêm cap nửa vời).
        if i > 0 && toks[i - 1].is_punct(".") {
            continue;
        }
        let Some(module) = ns_map.get(&t.text) else {
            continue;
        };
        match module.as_str() {
            "fs" => {
                can.insert("Dir");
            }
            "net" => {
                can.insert("Net");
            }
            "proc" => {
                can.insert("Proc");
            }
            _ => {}
        }
    }
    let chen = chen?;
    let thieu: Vec<&'static str> = can.into_iter().filter(|k| !da_khai.contains(k)).collect();
    if thieu.is_empty() {
        return None;
    }
    let co_san = toks
        .get(sau_chen)
        .map(|t| !t.is_punct(")"))
        .unwrap_or(false);
    Some((chen, co_san, thieu))
}

/// **B5b (VD-764)** — một quick-fix gộp mọi `cap[...]` còn thiếu vào chữ ký `main`.
fn quickfix_cap(kq: &KetQua, uri: &str, mode: Mode) -> Vec<Value> {
    let Some((byte, co_san, thieu)) = cap_con_thieu(kq, mode) else {
        return Vec::new();
    };
    let mut da_dung: BTreeSet<String> = kq
        .hir
        .items
        .iter()
        .find_map(|it| match it {
            HItem::Fn(f) if f.name == "main" => Some(f),
            _ => None,
        })
        .map(|f| f.params.iter().map(|p| p.name.clone()).collect())
        .unwrap_or_default();
    let mut decls = Vec::new();
    let mut nhan = Vec::new();
    for kind in &thieu {
        let base = match *kind {
            "Dir" => "dir",
            "Net" => "net_cap",
            _ => "proc_cap",
        };
        let ten = ten_chua_dung(base, &mut da_dung);
        if let Some(d) = cap_decl(kind, &ten) {
            decls.push(d);
            nhan.push(format!("cap[{kind}]"));
        }
    }
    if decls.is_empty() {
        return Vec::new();
    }
    let new_text = if co_san {
        format!("{}, ", decls.join(", "))
    } else {
        decls.join(", ")
    };
    let (line, character) = super::vi_tri::vi_tri_utf16(&kq.text, byte);
    let edit = m(vec![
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
    ]);
    vec![m(vec![
        ("title", s(&format!("Thêm {} cho `main`", nhan.join(" + ")))),
        ("kind", s(LOAI_QUICKFIX)),
        (
            "edit",
            m(vec![("changes", m(vec![(uri, Value::list(vec![edit]))]))]),
        ),
    ])]
}

/// **B5c (VD-764)** — `TextEdit` thay đúng span gợi ý của chẩn đoán.
fn edit_goi_y(text: &str, span: vis_syntax::Span, replacement: &str) -> Option<Value> {
    if span.start > span.end || span.end > text.len() {
        return None;
    }
    if text.get(span.start..span.end) == Some(replacement) {
        return None;
    }
    let (l0, c0) = super::vi_tri::vi_tri_utf16(text, span.start);
    let (l1, c1) = super::vi_tri::vi_tri_utf16(text, span.end);
    Some(m(vec![
        (
            "range",
            m(vec![
                (
                    "start",
                    m(vec![
                        ("line", Value::Int(l0 as i64)),
                        ("character", Value::Int(c0 as i64)),
                    ]),
                ),
                (
                    "end",
                    m(vec![
                        ("line", Value::Int(l1 as i64)),
                        ("character", Value::Int(c1 as i64)),
                    ]),
                ),
            ]),
        ),
        ("newText", s(replacement)),
    ]))
}

/// **B5c (VD-764)** — quick-fix từ gợi ý **có cấu trúc** do tầng kiểm sinh ra.
fn quickfix_goi_y(kq: &KetQua, uri: &str) -> Vec<Value> {
    let mut da: BTreeSet<(String, usize, usize, String)> = BTreeSet::new();
    let mut actions = Vec::new();
    for d in &kq.ds {
        let Some(g) = &d.suggestion else {
            continue;
        };
        let Some(edit) = edit_goi_y(&kq.text, g.span, &g.replacement) else {
            continue;
        };
        if !da.insert((
            g.title.clone(),
            g.span.start,
            g.span.end,
            g.replacement.clone(),
        )) {
            continue;
        }
        actions.push(m(vec![
            ("title", s(&g.title)),
            ("kind", s(LOAI_QUICKFIX)),
            (
                "edit",
                m(vec![("changes", m(vec![(uri, Value::list(vec![edit]))]))]),
            ),
        ]));
    }
    actions
}

/// **ST-835 (`VD-859`#3)** — quick-fix `VS0402` trên **CST** (không quét chuỗi):
/// - định vị `MatchExpr`/`MatchStmt` sâu nhất chứa `diag.span.start` rồi lấy `Suite` của nó;
/// - danh sách nhánh thiếu đọc từ `ChanDoan.msg_id`/`msg_args` (`MatchMissing`), không bóc
///   câu tiếng Việt;
/// - EOL thật lấy từ `KetQua.eol` (buffer CRLF đã chuẩn hoá ở `text`), thụt lề lấy nguyên
///   văn dòng của arm cuối;
/// - chèn ngay sau dòng cuối của arm cuối, thân arm lấy **dòng đầu** của suite qua span CST
///   nên không cắt nhầm ở `:` trong comment/guard/record pattern.
fn quickfix_match(kq: &KetQua, mode: Mode, uri: &str) -> Vec<Value> {
    if !kq.ds.iter().any(|d| d.ma == "VS0402") {
        return Vec::new();
    }
    let parsed = vis_syntax::parse(&kq.text, mode);
    let cst = parsed.cst;
    let mut da: BTreeSet<(usize, String)> = BTreeSet::new();
    let mut actions = Vec::new();
    for d in kq.ds.iter().filter(|d| d.ma == "VS0402") {
        let Some(mat) = tim_match(&cst.root, d.span.start) else {
            continue;
        };
        let Some(suite) = mat.child(vis_syntax::NodeKind::Suite) else {
            continue;
        };
        let arms: Vec<&vis_syntax::Node> = suite
            .children()
            .filter(|n| n.kind == vis_syntax::NodeKind::MatchArm)
            .collect();
        let Some(last) = arms.last() else {
            continue;
        };
        let ds_ten = nhan_thieu(d);
        if ds_ten.is_empty() {
            continue;
        }
        let pats: Vec<String> = ds_ten.iter().map(|n| pattern_match(kq, n)).collect();
        let le_arm = thut_le_arm(&kq.text, mat, last);
        let than = than_arm(&kq.text, last);
        let Some(chen) = cuoi_dong_arm(&kq.text, last) else {
            continue;
        };
        if !da.insert((chen, pats.join(", "))) {
            continue;
        }
        let mut moi = String::new();
        for p in &pats {
            moi.push_str(kq.eol);
            moi.push_str(&le_arm);
            moi.push_str(p);
            moi.push_str(": ");
            moi.push_str(&than);
        }
        let Some(edit) = edit_goi_y(&kq.text, vis_syntax::Span::new(chen, chen), &moi) else {
            continue;
        };
        let tieu_de = if pats.len() == 1 {
            format!("Thêm nhánh `{}` cho `match`", pats[0])
        } else {
            format!("Thêm {} nhánh còn thiếu cho `match`", pats.len())
        };
        actions.push(m(vec![
            ("title", s(&tieu_de)),
            ("kind", s(LOAI_QUICKFIX)),
            (
                "edit",
                m(vec![("changes", m(vec![(uri, Value::list(vec![edit]))]))]),
            ),
        ]));
    }
    actions
}

/// Node `match` sâu nhất chứa `pos` (byte, văn bản đã chuẩn hoá).
fn tim_match(n: &vis_syntax::Node, pos: usize) -> Option<&vis_syntax::Node> {
    if pos < n.span.start || pos >= n.span.end {
        return None;
    }
    for c in n.children() {
        if let Some(m) = tim_match(c, pos) {
            return Some(m);
        }
    }
    matches!(
        n.kind,
        vis_syntax::NodeKind::MatchExpr | vis_syntax::NodeKind::MatchStmt
    )
    .then_some(n)
}

/// Tên nhánh thiếu từ mẫu câu có cấu trúc (`MatchMissing`) hoặc nhánh `_` cho subject
/// chưa xác định (`MatchUndetermined`/`MatchGenericUndetermined`).
fn nhan_thieu(d: &super::phan_tich::ChanDoan) -> Vec<String> {
    match d.msg_id {
        Some(vis_diag::MsgId::MatchMissing) => d
            .msg_args
            .first()
            .map(|s| {
                s.split(',')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        Some(vis_diag::MsgId::MatchUndetermined | vis_diag::MsgId::MatchGenericUndetermined) => {
            vec!["_".to_string()]
        }
        _ => Vec::new(),
    }
}

/// Pattern cho một tên biến thể: tra enum cùng tệp để lấy arity; `Option`/`Result`/`bool`
/// dùng bảng cứng; không rõ ⇒ tên trần.
fn pattern_match(kq: &KetQua, ten: &str) -> String {
    for it in &kq.hir.items {
        if let HItem::Enum(e) = it {
            if let Some(v) = e.variants.iter().find(|v| v.name == ten) {
                return if v.fields.is_empty() {
                    ten.to_string()
                } else {
                    let ds = vec!["_"; v.fields.len()].join(", ");
                    format!("{ten}({ds})")
                };
            }
        }
    }
    match ten {
        "Some" => "Some(_)".to_string(),
        "Ok" => "Ok(_)".to_string(),
        "Err" => "Err(_)".to_string(),
        "True" => "true".to_string(),
        "False" => "false".to_string(),
        _ => ten.to_string(),
    }
}

/// Thụt lề **nguyên văn** của arm cuối (so với dòng chứa `match`); fallback 4 dấu cách.
fn thut_le_arm(text: &str, mat: &vis_syntax::Node, last: &vis_syntax::Node) -> String {
    let le_match = thut_le_dong(text, mat.span.start);
    let le_arm = thut_le_dong(text, last.span.start);
    if le_arm.len() > le_match.len() && le_arm.starts_with(&le_match) {
        le_arm
    } else {
        format!("{le_match}    ")
    }
}

/// Chuỗi khoảng trắng/tab đầu dòng chứa `pos`.
fn thut_le_dong(text: &str, pos: usize) -> String {
    let dau = text[..pos].rfind('\n').map_or(0, |i| i + 1);
    text[dau..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect()
}

/// Byte cuối dòng vật lý của arm cuối (ngay trước `\n`, hoặc EOF) — nơi chèn arm mới.
fn cuoi_dong_arm(text: &str, last: &vis_syntax::Node) -> Option<usize> {
    if last.span.end > text.len() {
        return None;
    }
    let mut pos = last.span.end;
    // Suite một-dòng nuốt luôn NEWLINE cuối ⇒ lùi về trước nó để chèn **trước** EOL,
    // không tạo dòng trống (đặc biệt với CRLF, nơi `\r` không có trong `text` đã chuẩn hoá).
    if pos > 0 && text[..pos].ends_with('\n') {
        pos -= 1;
    }
    while pos < text.len() && !text[pos..].starts_with('\n') {
        pos += 1;
    }
    Some(pos)
}

/// Dòng đầu có nội dung của suite arm (qua span CST, không tách theo `:`).
fn than_arm(text: &str, arm: &vis_syntax::Node) -> String {
    let Some(suite) = arm.child(vis_syntax::NodeKind::Suite) else {
        return "0".to_string();
    };
    let Some(raw) = text.get(suite.span.start..suite.span.end) else {
        return "0".to_string();
    };
    for dong in raw.lines() {
        let t = dong.trim();
        if !t.is_empty() && !t.starts_with('#') {
            return t.to_string();
        }
    }
    "0".to_string()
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
        actions.extend(quickfix_cap(kq, uri, mode));
        actions.extend(quickfix_goi_y(kq, uri));
        actions.extend(quickfix_match(kq, mode, uri));
    }

    phan_hoi(id, Value::list(actions))
}
