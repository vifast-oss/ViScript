// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1441 (0.15-2A/VD-1037)** — hạ `select:` thành HIR dùng lại đường `let`/`if`/`call`
//! sẵn có (0 thêm variant HIR/VBC1). Mọi biểu thức người dùng trong nhánh (kênh, giá trị
//! gửi, `ms`, guard) được đánh giá **một lần** vào biến tạm trước khi gọi builtin nội bộ
//! `$select_wait`; vì khi frame bị treo rồi resume, instruction `CallBuiltin` chạy lại và
//! không được đánh giá lại biểu thức người dùng (tác dụng phụ/giá trị có thể đổi).
//!
//! Mã sinh:
//! - `let t_ch_i = <kênh>; let t_val_i = <giá trị>; let t_g_i = <guard>;` (theo thứ tự nguồn)
//! - `let __sel = $select_wait(n, 0/1 ...)`
//! - `if __sel == 0: … elif __sel == 1: … else: …` (nhánh cuối là else để không so thừa)
//! - nhánh `recv ... as <pat>`: `let <pat> = $select_take(t_ch_i)` (kiểu `T?`); nhánh recv
//!   không có `as` gọi `$select_take(t_ch_i)` dạng câu lệnh để xả giá trị đã chọn;
//! - nhánh `await <task> as <pat>`: `let <pat> = await t_task` (kiểu `T`), không có `as` chỉ
//!   `await` để lan lỗi/nuốt giá trị; runtime chọn nhánh task đã xong (hoặc sắp xong).

use vis_hir::hir::{BinOp, HCond, HExpr, HPat, HStmt, Lit, LitKind};
use vis_hir::ty::Type;
use vis_syntax::{Elem, Kind, Node, NodeKind, Span};

use super::{FrameKind, Lowerer, SymKind};

struct ArmCst<'n> {
    loai: i64,
    e1: Option<&'n Node>,
    e2: Option<&'n Node>,
    pat: Option<&'n Node>,
    guard: Option<&'n Node>,
    than: &'n Node,
    span: Span,
}

struct ArmHa<'n> {
    loai: i64,
    arg1: Option<HExpr>,
    arg2: Option<HExpr>,
    guard: HExpr,
    pat: Option<&'n Node>,
    than: &'n Node,
    span: Span,
}

impl<'a> Lowerer<'a> {
    fn lit_sel(kind: LitKind, text: &str, ty: Type, span: Span) -> HExpr {
        HExpr::Lit {
            lit: Lit {
                kind,
                text: text.to_string(),
            },
            ty,
            span,
        }
    }

    fn bien_tam(&mut self, init: HExpr, span: Span) -> (HStmt, HExpr) {
        self.tam_n += 1;
        let name = format!("$sel_t{}", self.tam_n);
        let sym = self.declare(&name, SymKind::PatBind, span, None);
        let pat = HPat::Bind {
            name: name.clone(),
            span,
            sym,
        };
        let stmt = HStmt::Let {
            pat,
            ty: None,
            init,
            else_: None,
            span,
        };
        let var = HExpr::Var {
            name,
            sym: Some(sym),
            span,
        };
        (stmt, var)
    }

    fn goi_noi_bo(name: &str, args: Vec<HExpr>, span: Span) -> HExpr {
        HExpr::Call {
            callee: Box::new(HExpr::Var {
                name: name.to_string(),
                sym: None,
                span,
            }),
            args,
            named: Vec::new(),
            span,
        }
    }

    pub(super) fn lower_select<'n>(&mut self, node: &'n Node) -> HStmt {
        let span = node.span;
        let mut arms_cst: Vec<ArmCst<'n>> = Vec::new();
        if let Some(body) = node.child(NodeKind::Suite) {
            for arm in body.children().filter(|n| n.kind == NodeKind::SelectArm) {
                let mut loai = 0i64;
                let mut expr1: Option<&Node> = None;
                let mut expr2: Option<&Node> = None;
                let mut pat: Option<&Node> = None;
                let mut guard: Option<&Node> = None;
                let mut than: Option<&Node> = None;
                let mut gap_pat = false;
                let mut gap_guard = false;
                let mut gap_dau = true;
                for e in &arm.elems {
                    match e {
                        Elem::Token(i) => {
                            let Some(t) = self.tok(*i) else { continue };
                            if gap_dau && t.kind != Kind::Punct {
                                gap_dau = false;
                                match t.text.as_str() {
                                    "recv" => loai = 0,
                                    "send" => loai = 1,
                                    "timeout" => loai = 2,
                                    "else" => loai = 3,
                                    "await" => loai = 4,
                                    _ => {}
                                }
                            } else if t.kind == Kind::Ident && t.text == "as" {
                                gap_pat = true;
                            } else if t.kind == Kind::Kw && t.text == "if" {
                                gap_guard = true;
                            }
                        }
                        Elem::Node(n) => match n.kind {
                            NodeKind::Suite => than = Some(n),
                            NodeKind::Pattern => pat = Some(n),
                            _ => {
                                if gap_guard {
                                    guard = Some(n);
                                    gap_guard = false;
                                } else if gap_pat {
                                    pat = Some(n);
                                    gap_pat = false;
                                } else if expr1.is_none() {
                                    expr1 = Some(n);
                                } else if expr2.is_none() {
                                    expr2 = Some(n);
                                }
                            }
                        },
                    }
                }
                if let Some(than) = than {
                    arms_cst.push(ArmCst {
                        loai,
                        e1: expr1,
                        e2: expr2,
                        pat,
                        guard,
                        than,
                        span: arm.span,
                    });
                }
            }
        }
        if arms_cst.is_empty() {
            return HStmt::Block {
                body: Vec::new(),
                span,
            };
        }

        // 1) Hạ + đánh giá một lần các toán hạng người dùng, theo thứ tự nhánh nguồn.
        let mut stmts: Vec<HStmt> = Vec::new();
        let mut arms_ha: Vec<ArmHa<'n>> = Vec::new();
        for arm in arms_cst {
            let mut arg1 = None;
            let mut arg2 = None;
            if matches!(arm.loai, 0..=2 | 4) {
                if let Some(n) = arm.e1 {
                    let e = self.lower_expr(n);
                    let (s, v) = self.bien_tam(e, n.span);
                    stmts.push(s);
                    arg1 = Some(v);
                }
            }
            if arm.loai == 1 {
                if let Some(n) = arm.e2 {
                    let e = self.lower_expr(n);
                    let (s, v) = self.bien_tam(e, n.span);
                    stmts.push(s);
                    arg2 = Some(v);
                }
            }
            let guard = if let Some(n) = arm.guard {
                let e = self.lower_expr(n);
                let (s, v) = self.bien_tam(e, n.span);
                stmts.push(s);
                v
            } else {
                Self::lit_sel(LitKind::Bool, "true", Type::Bool, arm.span)
            };
            arms_ha.push(ArmHa {
                loai: arm.loai,
                arg1,
                arg2,
                guard,
                pat: arm.pat,
                than: arm.than,
                span: arm.span,
            });
        }

        // 2) Gọi builtin nội bộ một lần; trả chỉ số nhánh thắng.
        let dummy = Self::lit_sel(LitKind::Int, "0", Type::Int, span);
        let mut args = vec![Self::lit_sel(
            LitKind::Int,
            &arms_ha.len().to_string(),
            Type::Int,
            span,
        )];
        for arm in &arms_ha {
            args.push(Self::lit_sel(
                LitKind::Int,
                &arm.loai.to_string(),
                Type::Int,
                arm.span,
            ));
            args.push(arm.arg1.clone().unwrap_or_else(|| dummy.clone()));
            args.push(arm.arg2.clone().unwrap_or_else(|| dummy.clone()));
            args.push(arm.guard.clone());
        }
        let call = Self::goi_noi_bo("$select_wait", args, span);
        let (s_sel, tiep) = self.bien_tam(call, span);
        stmts.push(s_sel);

        // 3) Hạ từng nhánh trong frame riêng; nhánh recv lấy giá trị đã chọn qua `$select_take`.
        let mut arm_blocks: Vec<HStmt> = Vec::new();
        for arm in &arms_ha {
            self.push_frame(FrameKind::Block, arm.span);
            let mut body_stmts: Vec<HStmt> = Vec::new();
            if arm.loai == 0 {
                let Some(ch) = arm.arg1.clone() else {
                    self.pop_frame();
                    continue;
                };
                let take = Self::goi_noi_bo("$select_take", vec![ch], arm.span);
                if let Some(pnode) = arm.pat {
                    let pat = self.lower_pat(pnode);
                    body_stmts.push(HStmt::Let {
                        pat,
                        ty: None,
                        init: take,
                        else_: None,
                        span: arm.span,
                    });
                } else {
                    body_stmts.push(HStmt::Expr(take));
                }
            } else if arm.loai == 4 {
                let Some(task) = arm.arg1.clone() else {
                    self.pop_frame();
                    continue;
                };
                let await_task = HExpr::Await {
                    expr: Box::new(task),
                    span: arm.span,
                };
                if let Some(pnode) = arm.pat {
                    let pat = self.lower_pat(pnode);
                    body_stmts.push(HStmt::Let {
                        pat,
                        ty: None,
                        init: await_task,
                        else_: None,
                        span: arm.span,
                    });
                } else {
                    body_stmts.push(HStmt::Expr(await_task));
                }
            }
            let mut than_body = self.lower_suite(arm.than);
            body_stmts.append(&mut than_body);
            self.pop_frame();
            arm_blocks.push(HStmt::Block {
                body: body_stmts,
                span: arm.span,
            });
        }
        if arm_blocks.is_empty() {
            return HStmt::Block { body: stmts, span };
        }
        if arm_blocks.len() == 1 {
            stmts.push(arm_blocks.remove(0));
            return HStmt::Block { body: stmts, span };
        }

        // 4) Chuỗi if/elif/else theo chỉ số nhánh.
        let sel_var = |i: usize| HExpr::Bin {
            op: BinOp::Eq,
            lhs: Box::new(tiep.clone()),
            rhs: Box::new(Self::lit_sel(
                LitKind::Int,
                &i.to_string(),
                Type::Int,
                arms_ha[i].span,
            )),
            span: arms_ha[i].span,
        };
        let n = arm_blocks.len();
        let last = arm_blocks.pop().expect("n ≥ 2");
        let first = arm_blocks.remove(0);
        let mut elifs = Vec::new();
        for (i, blk) in arm_blocks.into_iter().enumerate() {
            let idx = i + 1;
            elifs.push((HCond::Expr(sel_var(idx)), vec![blk]));
        }
        stmts.push(HStmt::If {
            cond: HCond::Expr(sel_var(0)),
            then: vec![first],
            elifs,
            else_: Some(vec![last]),
            span,
        });
        let _ = n;
        HStmt::Block { body: stmts, span }
    }
}
