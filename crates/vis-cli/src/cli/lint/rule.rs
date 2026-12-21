// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1371 (0.13-6a)** — các rule lint của `vis lint`: `unused-var`, `unreachable-code`,
//! `unused-import`, `trailing-whitespace`, `must-use` (dựa trên `VS0417` của bộ kiểm kiểu).
//!
//! Rule dùng HIR/CST/token của `vis-hir`/`vis-syntax`, không regex ngoài; vị trí `dòng:cột`
//! 1-based, cột theo scalar (tab = 4 như `vis check`).

use std::collections::HashSet;

use vis_diag::Lang;
use vis_hir::{HBody, HCond, HExpr, HItem, HPat, HStmt, Hir};
use vis_syntax::lex::token::{Kind, Span};
use vis_syntax::{NodeKind, ParseOutput};

/// Thông tin một rule ổn định (mã + tên + mô tả vi/en).
#[derive(Debug, Clone, Copy)]
pub(crate) struct RuleInfo {
    pub code: &'static str,
    pub name: &'static str,
    pub desc_vi: &'static str,
    pub desc_en: &'static str,
}

pub(crate) const RULES: [RuleInfo; 5] = [
    RuleInfo {
        code: "L001",
        name: "unused-var",
        desc_vi: "Biến `let`/`var` không được dùng trong phạm vi",
        desc_en: "Unused `let`/`var` binding",
    },
    RuleInfo {
        code: "L002",
        name: "unreachable-code",
        desc_vi: "Câu lệnh không thể chạy tới sau `return`/`break`/`continue`/`panic`",
        desc_en: "Unreachable statement after `return`/`break`/`continue`/`panic`",
    },
    RuleInfo {
        code: "L003",
        name: "unused-import",
        desc_vi: "Mục `use`/`from ... use` không được dùng",
        desc_en: "Unused `use`/`from ... use` import",
    },
    RuleInfo {
        code: "L004",
        name: "trailing-whitespace",
        desc_vi: "Khoảng trắng thừa ở cuối dòng",
        desc_en: "Trailing whitespace at end of line",
    },
    RuleInfo {
        code: "L005",
        name: "must-use",
        desc_vi: "Bỏ qua giá trị trả về của lời gọi/phương thức thuần (must_use, VS0417)",
        desc_en: "Ignored return value of a pure call/method (must_use, VS0417)",
    },
];

/// Định danh rule từ mã (`L001`), tên canonical (`unused-var`) hoặc bí danh thân thiện.
/// Trả `None` nếu không khớp rule nào.
pub(crate) fn tim_rule(spec: &str) -> Option<usize> {
    let s = spec.trim().to_ascii_lowercase();
    let idx = match s.as_str() {
        "l001" | "unused-var" | "unused-let" => 0,
        "l002" | "unreachable-code" | "unreachable" => 1,
        "l003" | "unused-import" => 2,
        "l004" | "trailing-whitespace" | "trailing-space" => 3,
        "l005" | "must-use" | "must-use-result" | "discarded-result" => 4,
        _ => return None,
    };
    Some(idx)
}

/// Gợi ý sửa **máy đọc được** (dùng cho `vis lint --fix`; offset byte trên văn bản gốc).
#[derive(Debug, Clone)]
pub(crate) struct Sua {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
    pub line: u32,
    pub col: u32,
    pub end_line: u32,
    pub end_col: u32,
}

/// Một chẩn đoán lint trước khi áp cấu hình allow/deny.
#[derive(Debug, Clone)]
pub(crate) struct ChanDoanLint {
    pub rule: usize,
    pub line: u32,
    pub col: u32,
    pub message: String,
    pub fix: Option<Sua>,
}

/// Kết quả phân tích HIR của một tệp: chẩn đoán + tên trường/biến đã dùng (cho rule import).
pub(crate) struct KetQuaHir {
    pub chan_doan: Vec<ChanDoanLint>,
    pub field_names: HashSet<String>,
    pub var_names: HashSet<String>,
}

fn cot_trong_dong(line: &str, byte_idx: usize) -> u32 {
    let mut col = 1u32;
    for (i, ch) in line.char_indices() {
        if i >= byte_idx {
            break;
        }
        col += if ch == '\t' { 4 } else { 1 };
    }
    col
}

fn thong_diep(lang: Lang, vi: String, en: String) -> String {
    match lang {
        Lang::En => en,
        _ => vi,
    }
}

// ===========================================================================
// Phân tích HIR: unused-var + unreachable-code
// ===========================================================================

#[derive(Clone, Copy)]
enum DeclKind {
    Let,
    Var,
}

struct Decl {
    sym: u32,
    name: String,
    span: Span,
    kind: DeclKind,
}

#[derive(Clone, Copy)]
enum Term {
    Return,
    Break,
    Continue,
    Panic,
    Branches,
}

impl Term {
    fn vi(self) -> &'static str {
        match self {
            Term::Return => "sau `return`",
            Term::Break => "sau `break`",
            Term::Continue => "sau `continue`",
            Term::Panic => "sau `panic`",
            Term::Branches => "sau nhánh luôn thoát",
        }
    }

    fn en(self) -> &'static str {
        match self {
            Term::Return => "after `return`",
            Term::Break => "after `break`",
            Term::Continue => "after `continue`",
            Term::Panic => "after `panic`",
            Term::Branches => "after a branch that always exits",
        }
    }
}

struct Analyzer {
    decls: Vec<Decl>,
    declared_syms: HashSet<u32>,
    used_syms: HashSet<u32>,
    unreachable: Vec<(Span, Term)>,
    field_names: HashSet<String>,
    var_names: HashSet<String>,
}

impl Analyzer {
    fn new() -> Self {
        Self {
            decls: Vec::new(),
            declared_syms: HashSet::new(),
            used_syms: HashSet::new(),
            unreachable: Vec::new(),
            field_names: HashSet::new(),
            var_names: HashSet::new(),
        }
    }

    fn collect_pat(&mut self, pat: &HPat, kind: DeclKind) {
        match pat {
            HPat::Bind { name, span, sym } => {
                if self.declared_syms.insert(*sym) {
                    self.decls.push(Decl {
                        sym: *sym,
                        name: name.clone(),
                        span: *span,
                        kind,
                    });
                }
            }
            HPat::Ctor { args, .. } => {
                for a in args {
                    self.collect_pat(a, kind);
                }
            }
            HPat::Tuple { items, .. } => {
                for p in items {
                    self.collect_pat(p, kind);
                }
            }
            HPat::List { items, rest, .. } => {
                for p in items {
                    self.collect_pat(p, kind);
                }
                if let Some(r) = rest {
                    self.collect_pat(r, kind);
                }
            }
            HPat::Record { fields, .. } => {
                for (_, p) in fields {
                    if let Some(p) = p {
                        self.collect_pat(p, kind);
                    }
                }
            }
            HPat::Or { alts, .. } => {
                for a in alts {
                    self.collect_pat(a, kind);
                }
            }
            HPat::Range { lo, hi, .. } => {
                if let Some(p) = lo {
                    self.collect_pat(p, kind);
                }
                if let Some(p) = hi {
                    self.collect_pat(p, kind);
                }
            }
            HPat::Wild { .. } | HPat::Lit { .. } | HPat::Rest { .. } => {}
        }
    }

    fn walk_cond(&mut self, cond: &HCond) {
        match cond {
            HCond::Expr(e) => self.walk_expr(e),
            HCond::Let { value, .. } => self.walk_expr(value),
        }
    }

    fn walk_block(&mut self, body: &[HStmt]) {
        let mut term: Option<Term> = None;
        for s in body {
            if let Some(t) = term {
                self.unreachable.push((s.span(), t));
                break;
            }
            self.walk_stmt(s);
            term = terminator_of(s);
        }
    }

    fn walk_stmt(&mut self, s: &HStmt) {
        match s {
            HStmt::Let {
                pat, init, else_, ..
            } => {
                self.collect_pat(pat, DeclKind::Let);
                self.walk_expr(init);
                if let Some(el) = else_ {
                    self.walk_block(&el.body);
                }
            }
            HStmt::Var {
                name,
                span,
                sym,
                init,
                is_self,
                ..
            } => {
                if !*is_self && !name.is_empty() && *sym != 0 && self.declared_syms.insert(*sym) {
                    self.decls.push(Decl {
                        sym: *sym,
                        name: name.clone(),
                        span: *span,
                        kind: DeclKind::Var,
                    });
                }
                self.walk_expr(init);
            }
            HStmt::Assign { target, value, .. } => {
                self.walk_expr(target);
                self.walk_expr(value);
            }
            HStmt::Expr(e) => self.walk_expr(e),
            HStmt::Defer { expr, .. } => self.walk_expr(expr),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.walk_cond(cond);
                self.walk_block(then);
                for (c, b) in elifs {
                    self.walk_cond(c);
                    self.walk_block(b);
                }
                if let Some(b) = else_ {
                    self.walk_block(b);
                }
            }
            HStmt::For { iter, body, .. } => {
                self.walk_expr(iter);
                self.walk_block(body);
            }
            HStmt::While { cond, body, .. } => {
                self.walk_cond(cond);
                self.walk_block(body);
            }
            HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
                self.walk_block(body);
            }
            HStmt::Return { value, .. } => {
                if let Some(v) = value {
                    self.walk_expr(v);
                }
            }
            HStmt::Break { .. } | HStmt::Continue { .. } => {}
            HStmt::Match { subject, arms, .. } => {
                self.walk_expr(subject);
                for arm in arms {
                    if let Some(g) = &arm.guard {
                        self.walk_expr(g);
                    }
                    self.walk_block(&arm.body);
                }
            }
        }
    }

    fn walk_expr(&mut self, e: &HExpr) {
        match e {
            HExpr::Lit { .. } | HExpr::CmdBlock { .. } | HExpr::Error { .. } => {}
            HExpr::Var { name, sym, .. } => {
                if let Some(s) = sym {
                    self.used_syms.insert(*s);
                }
                self.var_names.insert(name.clone());
            }
            HExpr::Bin { lhs, rhs, .. } => {
                self.walk_expr(lhs);
                self.walk_expr(rhs);
            }
            HExpr::Un { expr, .. }
            | HExpr::Try { expr, .. }
            | HExpr::Ref { expr, .. }
            | HExpr::Await { expr, .. } => self.walk_expr(expr),
            HExpr::Call {
                callee,
                args,
                named,
                ..
            } => {
                self.walk_expr(callee);
                for a in args {
                    self.walk_expr(a);
                }
                for (_, v) in named {
                    self.walk_expr(v);
                }
            }
            HExpr::Field { base, name, .. } => {
                self.field_names.insert(name.clone());
                self.walk_expr(base);
            }
            HExpr::Index { base, index, .. } => {
                self.walk_expr(base);
                self.walk_expr(index);
            }
            HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
                for x in items {
                    self.walk_expr(x);
                }
            }
            HExpr::Map { entries, .. } => {
                for (k, v) in entries {
                    self.walk_expr(k);
                    self.walk_expr(v);
                }
            }
            HExpr::Record { fields, .. } => {
                for (_, v) in fields {
                    self.walk_expr(v);
                }
            }
            HExpr::EnumLit { args, .. } => {
                for a in args {
                    self.walk_expr(a);
                }
            }
            HExpr::Opt { value, .. } => {
                if let Some(v) = value {
                    self.walk_expr(v);
                }
            }
            HExpr::With { base, fields, .. } => {
                self.walk_expr(base);
                for (_, v) in fields {
                    self.walk_expr(v);
                }
            }
            HExpr::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.walk_cond(cond);
                self.walk_block(then);
                for (c, b) in elifs {
                    self.walk_cond(c);
                    self.walk_block(b);
                }
                self.walk_block(else_);
            }
            HExpr::Match { subject, arms, .. } => {
                self.walk_expr(subject);
                for arm in arms {
                    if let Some(g) = &arm.guard {
                        self.walk_expr(g);
                    }
                    self.walk_block(&arm.body);
                }
            }
            HExpr::Lambda { params, body, .. } => {
                for p in params {
                    if let Some(d) = &p.default {
                        self.walk_expr(d);
                    }
                }
                match body {
                    HBody::Expr(x) => self.walk_expr(x),
                    HBody::Stmts(stmts) => self.walk_block(stmts),
                }
            }
            HExpr::ChanNew { cap, .. } => self.walk_expr(cap),
            HExpr::Spawn {
                callee,
                args,
                named,
                ..
            } => {
                self.walk_expr(callee);
                for a in args {
                    self.walk_expr(a);
                }
                for (_, v) in named {
                    self.walk_expr(v);
                }
            }
            HExpr::Interp { parts, .. } => {
                for p in parts {
                    match p {
                        vis_hir::InterpPart::Str(_) => {}
                        vis_hir::InterpPart::Expr(x)
                        | vis_hir::InterpPart::ExprSpec { expr: x, .. } => self.walk_expr(x),
                    }
                }
            }
        }
    }

    fn walk_fn(&mut self, f: &vis_hir::HFn) {
        for p in &f.params {
            if let Some(d) = &p.default {
                self.walk_expr(d);
            }
        }
        self.walk_block(&f.body);
    }

    fn walk_item(&mut self, it: &HItem) {
        match it {
            HItem::Fn(f) => self.walk_fn(f),
            HItem::Impl(i) => {
                for m in &i.methods {
                    self.walk_fn(m);
                }
            }
            HItem::Trait(t) => {
                for m in &t.methods {
                    self.walk_fn(m);
                }
            }
            HItem::Const(c) => self.walk_expr(&c.value),
            HItem::Rec(r) => {
                for f in &r.fields {
                    if let Some(d) = &f.default {
                        self.walk_expr(d);
                    }
                }
            }
            HItem::Enum(e) => {
                for v in &e.variants {
                    for f in &v.fields {
                        if let Some(d) = &f.default {
                            self.walk_expr(d);
                        }
                    }
                }
            }
            HItem::Extern(x) => {
                for p in &x.params {
                    if let Some(d) = &p.default {
                        self.walk_expr(d);
                    }
                }
            }
            HItem::Alias(_) | HItem::Use(_) => {}
        }
    }
}

fn call_panic(e: &HExpr) -> bool {
    if let HExpr::Call { callee, .. } = e {
        if let HExpr::Var { name, .. } = &**callee {
            return name == "panic";
        }
    }
    false
}

fn terminator_of(s: &HStmt) -> Option<Term> {
    match s {
        HStmt::Return { .. } => Some(Term::Return),
        HStmt::Break { .. } => Some(Term::Break),
        HStmt::Continue { .. } => Some(Term::Continue),
        HStmt::Expr(e) if call_panic(e) => Some(Term::Panic),
        HStmt::If {
            then,
            elifs,
            else_: Some(el),
            ..
        } if !then.is_empty()
            && block_terminates(then)
            && elifs.iter().all(|(_, b)| block_terminates(b))
            && block_terminates(el) =>
        {
            Some(Term::Branches)
        }
        HStmt::Match { arms, .. }
            if !arms.is_empty() && arms.iter().all(|a| block_terminates(&a.body)) =>
        {
            Some(Term::Branches)
        }
        HStmt::Block { body, .. } if block_terminates(body) => Some(Term::Branches),
        _ => None,
    }
}

fn block_terminates(body: &[HStmt]) -> bool {
    body.last().is_some_and(|s| terminator_of(s).is_some())
}

/// **ST-1431** — `HStmt::Var` chỉ mang span cả câu; tìm đúng span tên biến trong câu
/// (`var <tên> = …`) để gợi ý `--fix` thay đúng định danh.
fn ten_var_trong_span(text: &str, sp: Span, name: &str) -> Option<(usize, usize)> {
    let s = sp.start.min(text.len());
    let e = sp.end.min(text.len());
    if s > e || !text.is_char_boundary(s) || !text.is_char_boundary(e) || name.is_empty() {
        return None;
    }
    let sub = &text[s..e];
    for (pos, _) in sub.char_indices() {
        if !sub[pos..].starts_with(name) {
            continue;
        }
        let end = pos + name.len();
        let truoc = sub[..pos].chars().next_back();
        let sau = sub[end..].chars().next();
        let ok_truoc = truoc.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let ok_sau = sau.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if ok_truoc && ok_sau {
            return Some((s + pos, s + end));
        }
    }
    None
}

/// Phân tích HIR của **một tệp** (item có `item_rel[i] == rel` + stmt cấp tệp chính).
pub(crate) fn phan_tich_hir(
    hir: &Hir,
    item_rel: &[String],
    rel: &str,
    text: &str,
    lang: Lang,
) -> KetQuaHir {
    let mut a = Analyzer::new();
    for (it, r) in hir.items.iter().zip(item_rel.iter()) {
        if r == rel {
            a.walk_item(it);
        }
    }
    a.walk_block(&hir.stmts);

    let mut chan_doan = Vec::new();
    for d in &a.decls {
        if d.name.is_empty() || d.name.starts_with('_') || a.used_syms.contains(&d.sym) {
            continue;
        }
        let (line, col) = vis_loader::modules::vi_tri(text, d.span);
        let kind = match d.kind {
            DeclKind::Let => "let",
            DeclKind::Var => "var",
        };
        let name = &d.name;
        let message = thong_diep(
            lang,
            format!("biến `{kind} {name}` không được dùng"),
            format!("unused `{kind} {name}` binding"),
        );
        // **ST-1431**: gợi ý đổi tên thành `_name` (biến chưa dùng, an toàn với cả `let`/`var`).
        let fix_span = match d.kind {
            DeclKind::Let => Some((d.span.start, d.span.end)),
            DeclKind::Var => ten_var_trong_span(text, d.span, name),
        };
        let fix = fix_span.map(|(start, end)| {
            let end_sp = Span {
                start: end,
                end,
                file: d.span.file,
            };
            let (end_line, end_col) = vis_loader::modules::vi_tri(text, end_sp);
            Sua {
                start,
                end,
                replacement: format!("_{name}"),
                line,
                col,
                end_line,
                end_col,
            }
        });
        chan_doan.push(ChanDoanLint {
            rule: 0,
            line,
            col,
            message,
            fix,
        });
    }
    for (span, term) in &a.unreachable {
        let (line, col) = vis_loader::modules::vi_tri(text, *span);
        let message = thong_diep(
            lang,
            format!("câu lệnh không thể chạy tới (unreachable {})", term.vi()),
            format!("unreachable statement ({})", term.en()),
        );
        chan_doan.push(ChanDoanLint {
            rule: 1,
            line,
            col,
            message,
            fix: None,
        });
    }
    KetQuaHir {
        chan_doan,
        field_names: a.field_names,
        var_names: a.var_names,
    }
}

// ===========================================================================
// unused-import
// ===========================================================================

fn std_module_used(m: &str, fields: &HashSet<String>, vars: &HashSet<String>) -> bool {
    let prefix = format!("std/{m}");
    let dot = format!("{prefix}.");
    if vars.iter().any(|v| v == &prefix || v.starts_with(&dot)) {
        return true;
    }
    vis_hir::stdlib::funcs_cua(m).any(|f| {
        f.name
            .split_once('.')
            .is_some_and(|(_, ten)| fields.contains(ten))
    })
}

/// Rule `unused-import` từ CST/token của tệp (bỏ qua `pub use`/`pub(pkg) use`, vì đó là API).
pub(crate) fn rule_unused_import(
    po: &ParseOutput,
    fields: &HashSet<String>,
    vars: &HashSet<String>,
    lang: Lang,
) -> Vec<ChanDoanLint> {
    let bindings = vis_syntax::use_spec::doc_use(&po.cst.root, &po.cst.tokens, &po.text);
    if bindings.is_empty() {
        return Vec::new();
    }
    let use_spans: Vec<Span> = po
        .cst
        .root
        .children()
        .filter(|n| matches!(n.kind, NodeKind::UseDecl | NodeKind::FromUseDecl))
        .map(|n| n.span)
        .collect();
    let mut idents: HashSet<&str> = HashSet::new();
    for t in po.cst.tokens.iter() {
        if t.kind == Kind::Ident
            && !use_spans
                .iter()
                .any(|s| t.span.start >= s.start && t.span.end <= s.end)
        {
            idents.insert(t.text.as_str());
        }
    }
    let mut out = Vec::new();
    let mut seen: HashSet<(usize, String)> = HashSet::new();
    for (bi, b) in bindings.iter().enumerate() {
        if b.vis.khong_private() {
            continue;
        }
        let local = b.local_name();
        if local.is_empty() || !seen.insert((b.span.start, local.clone())) {
            continue;
        }
        let mut used = idents.contains(local.as_str());
        if !used
            && matches!(b.mode, vis_syntax::use_spec::UseMode::Namespace)
            && b.path.first().map(String::as_str) == Some("std")
        {
            if let Some(m) = b.path.get(1) {
                used = std_module_used(m, fields, vars);
            }
        }
        if used {
            continue;
        }
        let (line, col) = vis_loader::modules::vi_tri(&po.text, b.span);
        let message = thong_diep(
            lang,
            format!("mục nhập `{local}` không được dùng"),
            format!("unused import `{local}`"),
        );
        // **ST-1455 (VD-1048)** — gợi ý sửa an toàn khi cả câu `use`/`from ... use` chỉ có
        // đúng mục này và chiếm trọn một dòng (chỉ khoảng trắng trước/sau, không chú thích).
        let cung_node: Vec<&vis_syntax::use_spec::UseBinding> = bindings
            .iter()
            .filter(|x| {
                use_spans.iter().any(|s| {
                    s.start <= x.span.start
                        && x.span.end <= s.end
                        && s.start <= b.span.start
                        && b.span.end <= s.end
                })
            })
            .collect();
        let fix = if cung_node.len() == 1 && bi < bindings.len() {
            sua_xoa_dong_use(po, b.span).map(|(start, end)| {
                let end_sp = Span {
                    start: end,
                    end,
                    file: b.span.file,
                };
                let (end_line, end_col) = vis_loader::modules::vi_tri(&po.text, end_sp);
                Sua {
                    start,
                    end,
                    replacement: String::new(),
                    line,
                    col,
                    end_line,
                    end_col,
                }
            })
        } else {
            None
        };
        out.push(ChanDoanLint {
            rule: 2,
            line,
            col,
            message,
            fix,
        });
    }
    out
}

/// **ST-1455** — khoảng `(bắt_đầu_dòng, kết_thúc_dòng_kèm_newline)` của dòng chứa câu
/// `use`/`from ... use` duy nhất nếu câu đó chiếm trọn một dòng (chỉ khoảng trắng hai bên).
/// `None` khi câu trải nhiều dòng, dùng chung dòng với mã/chú thích khác, hoặc span hỏng.
fn sua_xoa_dong_use(po: &ParseOutput, binding_span: Span) -> Option<(usize, usize)> {
    let node = po.cst.root.children().find(|n| {
        matches!(n.kind, NodeKind::UseDecl | NodeKind::FromUseDecl)
            && n.span.start <= binding_span.start
            && binding_span.end <= n.span.end
    })?;
    let text = &po.text;
    if node.span.start > text.len()
        || node.span.end > text.len()
        || !text.is_char_boundary(node.span.start)
        || !text.is_char_boundary(node.span.end)
        || text[node.span.start..node.span.end].contains('\n')
    {
        return None;
    }
    let start = text[..node.span.start]
        .rfind('\n')
        .map(|i| i + 1)
        .unwrap_or(0);
    let line_end = text[node.span.end..]
        .find('\n')
        .map(|i| node.span.end + i)
        .unwrap_or(text.len());
    if !text[start..node.span.start].trim().is_empty()
        || !text[node.span.end..line_end].trim().is_empty()
    {
        return None;
    }
    let end = if line_end < text.len() {
        line_end + 1
    } else {
        line_end
    };
    Some((start, end))
}

// ===========================================================================
// trailing-whitespace
// ===========================================================================

/// Rule `trailing-whitespace` trên văn bản **gốc** (offset `Sua` trỏ đúng byte gốc để `--fix`).
pub(crate) fn rule_trailing_whitespace(raw: &str, lang: Lang) -> Vec<ChanDoanLint> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for (line_no, chunk) in (1u32..).zip(raw.split_inclusive('\n')) {
        let content_end = if chunk.ends_with("\r\n") {
            chunk.len() - 2
        } else if chunk.ends_with('\n') {
            chunk.len() - 1
        } else {
            chunk.len()
        };
        let bytes = chunk.as_bytes();
        let mut cut = content_end;
        while cut > 0 && matches!(bytes[cut - 1], b' ' | b'\t') {
            cut -= 1;
        }
        if cut < content_end {
            let col = cot_trong_dong(chunk, cut);
            let end_col = cot_trong_dong(chunk, content_end);
            let message = thong_diep(
                lang,
                "khoảng trắng thừa ở cuối dòng".to_string(),
                "trailing whitespace at end of line".to_string(),
            );
            out.push(ChanDoanLint {
                rule: 3,
                line: line_no,
                col,
                message,
                fix: Some(Sua {
                    start: offset + cut,
                    end: offset + content_end,
                    replacement: String::new(),
                    line: line_no,
                    col,
                    end_line: line_no,
                    end_col,
                }),
            });
        }
        offset += chunk.len();
    }
    out
}
