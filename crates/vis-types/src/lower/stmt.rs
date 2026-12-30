// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hạ **câu lệnh** CST → [`HStmt`] (ST-11) — phần đuôi của [`crate::lower`].

use vis_syntax::{Elem, Kind, Node, NodeKind, Span};

use super::{FrameKind, Lowerer, SymKind, NAME_CODES};
use vis_hir::hir::{AssignOp, HArm, HCond, HElse, HExpr, HPat, HStmt};
use vis_hir::ty::Type;

impl<'a> Lowerer<'a> {
    // ----- câu lệnh -----

    pub(super) fn lower_suite(&mut self, node: &Node) -> Vec<HStmt> {
        self.push_frame(FrameKind::Block, node.span);
        let mut out = Vec::new();
        for child in node.children() {
            if let Some(s) = self.lower_stmt(child) {
                out.push(s);
            }
        }
        self.pop_frame();
        out
    }

    /// **VD-263** — như [`Lowerer::lower_suite`] nhưng biểu thức **cuối** nhận kiểu trả về của
    /// hàm làm kiểu mong đợi (constructor mang instantiation ở `fn f() -> Box[int?]`).
    ///
    /// **VD-265**: câu cuối là `if`/`match`/khối **dạng câu lệnh** cũng là giá trị của thân ⇒
    /// truyền kiểu mong đợi xuống nhánh cuối của nó (trước đây chỉ `ExprStmt`).
    pub(super) fn lower_suite_ret(&mut self, node: &Node, ret: Option<Type>) -> Vec<HStmt> {
        self.push_frame(FrameKind::Block, node.span);
        let kids: Vec<&Node> = node.children().collect();
        let cuoi = kids.len().saturating_sub(1);
        let mut out = Vec::new();
        for (i, child) in kids.into_iter().enumerate() {
            if i == cuoi && child.kind == NodeKind::ExprStmt {
                let e = child
                    .children()
                    .next()
                    .map(|c| self.lower_expr_as(c, ret.clone()))
                    .unwrap_or(HExpr::Error { span: child.span });
                out.push(HStmt::Expr(e));
            } else if i == cuoi && child.kind == NodeKind::IfStmt {
                out.push(self.lower_if(child, ret.clone()));
            } else if i == cuoi && child.kind == NodeKind::MatchStmt {
                out.push(self.lower_match(child, ret.clone()));
            } else if i == cuoi && child.kind == NodeKind::Suite {
                out.push(self.lower_block_ret(child, ret.clone()));
            } else if let Some(s) = self.lower_stmt(child) {
                out.push(s);
            }
        }
        self.pop_frame();
        out
    }

    pub(super) fn lower_stmt(&mut self, node: &Node) -> Option<HStmt> {
        match node.kind {
            NodeKind::LetStmt => Some(self.lower_let(node)),
            NodeKind::VarStmt => Some(self.lower_var(node)),
            NodeKind::AssignStmt => Some(self.lower_assign(node)),
            NodeKind::ReturnStmt => {
                // **VD-263**: `return Ctor(…)` dưới `-> Box[int?]` dựng đúng instantiation.
                let value = node
                    .children()
                    .next()
                    .map(|c| self.lower_expr_as(c, self.cur_ret.clone()));
                Some(HStmt::Return {
                    value,
                    span: node.span,
                })
            }
            NodeKind::BreakStmt => Some(HStmt::Break {
                label: self.first_ident(node).map(|(n, _)| n),
                span: node.span,
            }),
            NodeKind::ContinueStmt => Some(HStmt::Continue {
                label: self.first_ident(node).map(|(n, _)| n),
                span: node.span,
            }),
            NodeKind::DeferStmt => {
                let expr = node
                    .children()
                    .next()
                    .map(|c| self.lower_expr(c))
                    .unwrap_or(HExpr::Error { span: node.span });
                Some(HStmt::Defer {
                    expr,
                    span: node.span,
                })
            }
            NodeKind::ForStmt => {
                let iter = node
                    .children()
                    .find(|c| c.kind != NodeKind::Pattern && c.kind != NodeKind::Suite)
                    .map(|c| self.lower_expr(c))
                    .unwrap_or(HExpr::Error { span: node.span });
                self.push_frame(FrameKind::Block, node.span);
                let pat = node
                    .child(NodeKind::Pattern)
                    .map(|p| self.lower_pat(p))
                    .unwrap_or(HPat::Wild { span: node.span });
                // ST-412c: gắn kiểu phần tử cho biến lặp để dispatch dyn Trait hoạt động.
                if let HPat::Bind { sym, .. } = &pat {
                    if let Some(it_ty) = self.static_ty(&iter) {
                        let elem = match it_ty {
                            Type::List(e) | Type::Set(e) | Type::Stream(e) => Some(*e),
                            Type::Str => Some(Type::Char),
                            Type::Map(k, v) => Some(Type::TypeRef {
                                name: "tuple".into(),
                                args: vec![*k, *v],
                            }),
                            _ => None,
                        };
                        if let Some(e) = elem {
                            if !matches!(e, Type::Error) {
                                self.type_env.insert(*sym, e);
                            }
                        }
                    }
                } else if let Some(it_ty) = self.static_ty(&iter) {
                    // Pattern lồng (record/list/tuple): cùng walker với match/let.
                    let elem = match it_ty {
                        Type::List(e) | Type::Set(e) | Type::Stream(e) => Some(*e),
                        Type::Str => Some(Type::Char),
                        Type::Map(k, v) => Some(Type::TypeRef {
                            name: "tuple".into(),
                            args: vec![*k, *v],
                        }),
                        _ => None,
                    };
                    if let Some(e) = elem {
                        self.gan_kieu_pat_ha(&pat, &e);
                    }
                }
                let body = node
                    .child(NodeKind::Suite)
                    .map(|s| self.lower_suite(s))
                    .unwrap_or_default();
                self.pop_frame();
                Some(HStmt::For {
                    pat,
                    iter,
                    body,
                    label: self.first_ident(node).map(|(n, _)| n),
                    span: node.span,
                })
            }
            NodeKind::WhileStmt => {
                // **ST-226 (R18b)**: `while let PAT = EXPR:` — cũng lĩnh pattern như `if let`.
                let cond_node = node.children().find(|c| c.kind != NodeKind::Suite);
                let (cond, body) = match cond_node {
                    Some(c) => {
                        let is_let = self.is_let_cond(c);
                        if is_let {
                            self.push_frame(FrameKind::Block, c.span);
                        }
                        let cond = self.lower_cond(c);
                        let body = node
                            .child(NodeKind::Suite)
                            .map(|s| self.lower_suite(s))
                            .unwrap_or_default();
                        if is_let {
                            self.pop_frame();
                        }
                        (cond, body)
                    }
                    None => (
                        HCond::Expr(HExpr::Error { span: node.span }),
                        node.child(NodeKind::Suite)
                            .map(|s| self.lower_suite(s))
                            .unwrap_or_default(),
                    ),
                };
                Some(HStmt::While {
                    cond,
                    body,
                    label: self.first_ident(node).map(|(n, _)| n),
                    span: node.span,
                })
            }
            NodeKind::LoopStmt => {
                let body = node
                    .child(NodeKind::Suite)
                    .map(|s| self.lower_suite(s))
                    .unwrap_or_default();
                Some(HStmt::Loop {
                    body,
                    label: self.first_ident(node).map(|(n, _)| n),
                    span: node.span,
                })
            }
            NodeKind::ScopeStmt => {
                self.push_frame(FrameKind::Block, node.span);
                let label = self.first_ident(node).map(|(n, sp)| {
                    self.declare(&n, SymKind::ScopeBind, sp, None);
                    n
                });
                let body = node
                    .child(NodeKind::Suite)
                    .map(|s| self.lower_suite(s))
                    .unwrap_or_default();
                self.pop_frame();
                Some(HStmt::Scope {
                    label,
                    body,
                    span: node.span,
                })
            }
            NodeKind::IfStmt => Some(self.lower_if(node, None)),
            NodeKind::MatchStmt => Some(self.lower_match(node, None)),
            NodeKind::SelectStmt => Some(self.lower_select(node)),
            NodeKind::ExprStmt => {
                let e = node
                    .children()
                    .next()
                    .map(|c| self.lower_expr(c))
                    .unwrap_or(HExpr::Error { span: node.span });
                Some(HStmt::Expr(e))
            }
            // **ST-83 (VD-109)**: `assert <expr>` ⇒ `Call(assert, [expr])` (giữ `assert(expr)` cũ).
            NodeKind::AssertStmt => {
                // **R20a (VD-178)**: `assert cond, "thông điệp"` — đối số thứ hai tuỳ chọn.
                let args: Vec<HExpr> = node.children().map(|c| self.lower_expr(c)).collect();
                let args = if args.is_empty() {
                    vec![HExpr::Error { span: node.span }]
                } else {
                    args
                };
                Some(HStmt::Expr(HExpr::Call {
                    callee: Box::new(HExpr::Var {
                        name: "assert".to_string(),
                        sym: None,
                        span: node.span,
                    }),
                    args,
                    named: Vec::new(),
                    span: node.span,
                }))
            }
            NodeKind::Suite => Some(HStmt::Block {
                body: self.lower_suite(node),
                span: node.span,
            }),
            _ => None,
        }
    }

    fn lower_let(&mut self, node: &Node) -> HStmt {
        // §4.1: hạ **giá trị trước**, rồi mới khai tên — `let x = x + 1` phải thấy `x` **ngoài**;
        // `let x = 1` ngoài + `let x = x + 1` trong khối thì RHS trỏ `x` khung **ngoài**.
        let ty = node.child(NodeKind::Type).map(|t| self.resolve_type(t));
        let init = node
            .children()
            .filter(|c| !matches!(c.kind, NodeKind::Pattern | NodeKind::Type | NodeKind::Suite))
            .last()
            // **VD-263**: annot `let` là **kiểu mong đợi** — constructor bên trong mang đúng
            // instantiation (`Some(G(f: …))` dưới `G[int?]?`).
            .map(|c| self.lower_expr_as(c, ty.clone()))
            .unwrap_or(HExpr::Error { span: node.span });
        // **VD-263**: hạ khối `else` **trước** khi khai tên của pattern — tên trong pattern
        // không được rò vào `else`; ở đó cùng tên chỉ có thể trỏ biến **ngoài** (nếu có).
        let else_ = self.lower_let_else(node);
        let pat = node
            .child(NodeKind::Pattern)
            .map(|p| self.lower_pat(p))
            .unwrap_or(HPat::Wild { span: node.span });
        // Điền kiểu tĩnh cho biến bind của pattern (kể cả lồng) từ annot/init.
        if let Some(t) = ty.clone().or_else(|| self.static_ty(&init)) {
            self.gan_kieu_pat_ha(&pat, &t);
        }
        // ST-29: ghi kiểu tĩnh của biến khi có **chú thích** (`let h: Hop = …`).
        if let Some(t) = &ty {
            if let HPat::Bind { sym, .. } = &pat {
                if !matches!(t, Type::Error) {
                    self.type_env.insert(*sym, t.clone());
                    // **VD-258**: `Symbols` cũng phải mang annot của `let` (trước đây chỉ `var`
                    // và tham số có) — interp/codegen dựa vào `sym.ty` để biết kiểu field/biến
                    // khi nâng `Option` (`xs.push(1)` với `let xs: list[int?]`).
                    if let Some(s) = self.symbols.syms.get_mut(*sym as usize) {
                        s.ty = Some(t.clone());
                    }
                }
            }
        } else if let HPat::Bind { sym, .. } = &pat {
            // **VD-265**: `let f = fn(b: Box[int?])` / `let f = nhan` — kiểu **giá trị hàm** là
            // kiểu tĩnh của biến (dùng cho kiểu mong đợi của đối số khi gọi `f(...)`).
            if let Some(t) = self.fn_value_ty(&init) {
                self.type_env.insert(*sym, t);
            }
        }
        HStmt::Let {
            pat,
            ty,
            init,
            else_,
            span: node.span,
        }
    }

    /// `else [IDENT]: suite` — tên lỗi (nếu có) là khai báo **trong** khối `else`.
    fn lower_let_else(&mut self, node: &Node) -> Option<HElse> {
        let suite = node.child(NodeKind::Suite)?;
        let mut bind: Option<(String, Span)> = None;
        let mut seen_else = false;
        for e in &node.elems {
            match e {
                Elem::Token(i) => {
                    let Some(t) = self.tok(*i) else { continue };
                    if t.kind == Kind::Kw && t.text == "else" {
                        seen_else = true;
                    } else if seen_else && t.kind == Kind::Ident {
                        bind = Some((t.text.clone(), t.span));
                    } else if seen_else && t.is_punct(":") {
                        break;
                    }
                }
                Elem::Node(n) if n.kind == NodeKind::Suite => break,
                Elem::Node(_) => {}
            }
        }
        self.push_frame(FrameKind::Block, suite.span);
        let bind_sym = bind
            .as_ref()
            .map(|(n, sp)| self.declare(n, SymKind::ElseBind, *sp, None));
        let body = self.lower_suite(suite);
        self.pop_frame();
        Some(HElse {
            bind: bind.map(|(n, _)| n),
            bind_sym,
            body,
            span: suite.span,
        })
    }

    fn lower_var(&mut self, node: &Node) -> HStmt {
        let is_self = self.has_token(node, "self");
        let (name, span) = match self.first_ident(node) {
            Some((n, sp)) => (n, sp),
            None if is_self => ("self".to_string(), node.span),
            None => (String::new(), node.span),
        };
        let ty = node.child(NodeKind::Type).map(|t| self.resolve_type(t));
        let init = node
            .children()
            .filter(|c| c.kind != NodeKind::Type)
            .last()
            // **VD-263**: annot `var` là kiểu mong đợi của initializer.
            .map(|c| self.lower_expr_as(c, ty.clone()))
            .unwrap_or(HExpr::Error { span: node.span });
        let sym = if name.is_empty() {
            0
        } else {
            self.declare(&name, SymKind::Var, span, ty.clone())
        };
        HStmt::Var {
            name,
            span: node.span,
            sym,
            ty,
            init,
            is_self,
        }
    }

    fn lower_assign(&mut self, node: &Node) -> HStmt {
        // Dạng 1: lvalue là **node** (`a.b = 1`, `xs[0] = 1`).
        // Dạng 2: gán ghép `x += 1` — token `Ident` + cặp dấu `+` `=` (VD-37 mục 4).
        let mut target: Option<HExpr> = None;
        let mut value: Option<&Node> = None;
        let mut op_text = String::new();
        // Đích gán: **hoãn** `VS0301` của `lower_var_use` (Strict) — dưới đây báo **đúng một**
        // lần ở gốc lvalue, tránh 2 chẩn đoán cho cùng một `x = 1`.
        let saved = self.suppress_name_diag;
        self.suppress_name_diag = true;
        for e in &node.elems {
            match e {
                Elem::Node(n) => {
                    if target.is_none() {
                        target = Some(self.lower_expr(n));
                    } else {
                        value = Some(n);
                    }
                }
                Elem::Token(i) => {
                    let Some(t) = self.tok(*i) else { continue };
                    if target.is_none() && t.kind == Kind::Ident {
                        let span = t.span;
                        let name = t.text.clone();
                        target = Some(self.lower_var_use(&name, span, None));
                    } else if t.kind == Kind::Punct && t.text != "=" {
                        op_text.push_str(&t.text);
                    }
                }
            }
        }
        self.suppress_name_diag = saved;
        let op = match op_text.as_str() {
            "+" => AssignOp::Add,
            "-" => AssignOp::Sub,
            "*" => AssignOp::Mul,
            "/" => AssignOp::Div,
            // **R7 (VD-178)**: `//=` — chia lấy phần nguyên.
            "//" => AssignOp::FloorDiv,
            "%" => AssignOp::Rem,
            _ => AssignOp::Set,
        };
        // Gán cho tên **chưa khai** là lỗi chắc chắn (VD-44 #2/VD-45) — báo ở **mọi** chính sách
        // **đúng một lần**, kể cả đích phức hợp `a.b = 1` / `xs[0] = 1` (báo ở **gốc** lvalue).
        if let Some(target) = target.as_ref() {
            if let Some((name, span)) = lvalue_root(target) {
                self.diag_mau(
                    &NAME_CODES[0],
                    "t0057",
                    span,
                    std::slice::from_ref(&(name).to_string()),
                );
            }
        }
        // **VD-263**: gán lại biến có annot generic ⇒ initializer mang instantiation như `let`.
        // **VD-265**: đích `Field`/`Index` ⇒ kiểu **trường/phần tử** là kiểu mong đợi (constructor
        // generic lồng trong RHS nhận đúng instantiation).
        let want = match target.as_ref() {
            Some(HExpr::Var { sym: Some(id), .. }) => {
                self.symbols.get(*id).and_then(|s| s.ty.clone())
            }
            Some(t) => self.static_ty(t),
            None => None,
        };
        let value = value
            .map(|v| self.lower_expr_as(v, want))
            .unwrap_or(HExpr::Error { span: node.span });
        HStmt::Assign {
            target: target.unwrap_or(HExpr::Error { span: node.span }),
            op,
            value,
            span: node.span,
        }
    }

    fn lower_if(&mut self, node: &Node, ret: Option<Type>) -> HStmt {
        let cond_node = node.children().find(|n| {
            !matches!(
                n.kind,
                NodeKind::ElifArm | NodeKind::ElseArm | NodeKind::Suite
            )
        });
        let (cond, then) = match cond_node {
            Some(c) => {
                let is_let = self.is_let_cond(c);
                if is_let {
                    self.push_frame(FrameKind::Block, c.span);
                }
                let cond = self.lower_cond(c);
                let then = node
                    .child(NodeKind::Suite)
                    .map(|s| self.lower_suite_ret(s, ret.clone()))
                    .unwrap_or_default();
                if is_let {
                    self.pop_frame();
                }
                (cond, then)
            }
            None => (
                HCond::Expr(HExpr::Error { span: node.span }),
                node.child(NodeKind::Suite)
                    .map(|s| self.lower_suite_ret(s, ret.clone()))
                    .unwrap_or_default(),
            ),
        };
        let mut elifs = Vec::new();
        for arm in node.children().filter(|n| n.kind == NodeKind::ElifArm) {
            let cnode = arm.children().find(|n| n.kind != NodeKind::Suite);
            let (c, body) = match cnode {
                Some(c) => {
                    let is_let = self.is_let_cond(c);
                    if is_let {
                        self.push_frame(FrameKind::Block, c.span);
                    }
                    let c = self.lower_cond(c);
                    let body = arm
                        .child(NodeKind::Suite)
                        .map(|s| self.lower_suite_ret(s, ret.clone()))
                        .unwrap_or_default();
                    if is_let {
                        self.pop_frame();
                    }
                    (c, body)
                }
                None => (HCond::Expr(HExpr::Error { span: arm.span }), Vec::new()),
            };
            elifs.push((c, body));
        }
        let else_ = node
            .children()
            .find(|n| n.kind == NodeKind::ElseArm)
            .and_then(|a| a.child(NodeKind::Suite))
            .map(|s| self.lower_suite_ret(s, ret));
        HStmt::If {
            cond,
            then,
            elifs,
            else_,
            span: node.span,
        }
    }

    /// **VD-265** — `match` **dạng câu lệnh**; nhánh cuối nhận kiểu mong đợi khi ở đuôi thân.
    fn lower_match(&mut self, node: &Node, ret: Option<Type>) -> HStmt {
        let subject = node
            .children()
            .find(|c| c.kind != NodeKind::Suite)
            .map(|c| self.lower_expr(c))
            .unwrap_or(HExpr::Error { span: node.span });
        let subj_ty = self.static_ty(&subject);
        let arms = node
            .child(NodeKind::Suite)
            .map(|s| self.lower_arms_ret(s, ret, subj_ty))
            .unwrap_or_default();
        HStmt::Match {
            subject,
            arms,
            span: node.span,
        }
    }

    /// **VD-265** — khối lồng ở **đuôi** thân: câu cuối của khối nhận kiểu mong đợi.
    /// `lower_suite_ret` tự mở **một** khung khối (như `lower_suite`), nên không mở thêm.
    fn lower_block_ret(&mut self, node: &Node, ret: Option<Type>) -> HStmt {
        let body = self.lower_suite_ret(node, ret);
        HStmt::Block {
            body,
            span: node.span,
        }
    }

    pub(super) fn is_let_cond(&self, node: &Node) -> bool {
        node.kind == NodeKind::Pattern
            && node
                .tokens(&self.cst.tokens)
                .next()
                .map(|t| t.kind == Kind::Kw && t.text == "let")
                .unwrap_or(false)
    }

    /// `if_cond := 'let' pattern '=' expr | expr` (§A.2).
    pub(super) fn lower_cond(&mut self, node: &Node) -> HCond {
        if self.is_let_cond(node) {
            let value = node
                .children()
                .filter(|n| n.kind != NodeKind::Pattern)
                .last()
                .map(|n| self.lower_expr(n))
                .unwrap_or(HExpr::Error { span: node.span });
            let subj_ty = self.static_ty(&value);
            let pat = node
                .child(NodeKind::Pattern)
                .map(|p| self.lower_pat(p))
                .unwrap_or(HPat::Wild { span: node.span });
            if let Some(t) = &subj_ty {
                self.gan_kieu_pat_ha(&pat, t);
            }
            return HCond::Let {
                pat,
                value,
                span: node.span,
            };
        }
        HCond::Expr(self.lower_expr(node))
    }

    /// **VD-265** — như `lower_arms` cũ nhưng biểu thức cuối mỗi nhánh mang kiểu mong đợi
    /// (nhánh `match` ở vị trí giá trị của hàm/`let` generic).
    pub(super) fn lower_arms_ret(
        &mut self,
        suite: &Node,
        ret: Option<Type>,
        subj_ty: Option<Type>,
    ) -> Vec<HArm> {
        let mut out = Vec::new();
        for arm in suite.children().filter(|n| n.kind == NodeKind::MatchArm) {
            self.push_frame(FrameKind::Block, arm.span);
            let pat = arm
                .child(NodeKind::Pattern)
                .map(|p| self.lower_pat(p))
                .unwrap_or(HPat::Wild { span: arm.span });
            if let Some(t) = &subj_ty {
                self.gan_kieu_pat_ha(&pat, t);
            }
            let guard = arm
                .children()
                .filter(|n| n.kind != NodeKind::Pattern && n.kind != NodeKind::Suite)
                .last()
                .map(|n| self.lower_expr(n));
            let body = arm
                .child(NodeKind::Suite)
                .map(|s| self.lower_suite_ret(s, ret.clone()))
                .unwrap_or_default();
            self.pop_frame();
            out.push(HArm {
                pat,
                guard,
                body,
                span: arm.span,
            });
        }
        out
    }
}

/// Gốc của một **lvalue**: đi xuống `field`/`index`; trả tên nếu gốc là tên **chưa phân giải**.
fn lvalue_root(e: &HExpr) -> Option<(&str, Span)> {
    match e {
        HExpr::Var {
            name,
            sym: None,
            span,
        } => Some((name.as_str(), *span)),
        HExpr::Field { base, .. } | HExpr::Index { base, .. } => lvalue_root(base),
        _ => None,
    }
}
