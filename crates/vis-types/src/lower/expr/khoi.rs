// SPDX-License-Identifier: MIT OR Apache-2.0
//! Phần phụ hạ biểu thức của [`super::Lowerer`] — tách từ `lower/expr.rs` (`ST-804`, dự phòng R1-mềm):
//! nhận diện callee/tiền tố, biểu thức `if`/`elif`/`else`, và `lambda`.
//! Thuần di chuyển cơ học, 0 đổi hành vi/chẩn đoán.

use vis_syntax::{Node, NodeKind};

use super::bo_opt;
use crate::lower::{FrameKind, Lowerer, SymKind};
use vis_hir::hir::{HBody, HCond, HExpr, HParam};
use vis_hir::ty::Type;

impl<'a> Lowerer<'a> {
    /// **VD-258** — hạ **callee** của lời gọi: tên biến thể enum dựng sẵn (`Arr(…)`, `Integer(…)`)
    /// không có ký hiệu giá trị, nên đừng báo `VS0301` trước `maybe_enum_lit`. Chỉ áp cho tên
    /// **chưa phân giải** và **có** trong `variant_index` của lượt hạ.
    ///
    /// **ST-409e (`ADR-014` #143)** — mở rộng cho `newtype` (`Email("a@b")`), tên kiểu dựng sẵn
    /// (`Error(…)`, `RowSet(…)`) và nhóm **builtin chỉ gọi được ở vị trí callee** (`assert`, họ
    /// `select_*`, `ls`, `open`, `render`, `get`, `select`, `sort_by`, `where`, `each`, `first`,
    /// `count`, `collect`, `pass`) ⇒ dưới `NamePolicy::Strict` **không** còn `VS0301` oan. Miễn
    /// **chỉ ở vị trí callee**, nên `fn first` người dùng tự khai vẫn được ưu tiên (`resolve` khác
    /// `None` thì không vào nhánh này) và `let f = first` trần vẫn bị bắt tĩnh.
    pub(super) fn lower_callee(&mut self, node: &Node) -> HExpr {
        if node.kind == NodeKind::Ident {
            let ten = self.text_of(node.span).to_string();
            if self.resolve(&ten).is_none() && self.la_ten_goi_duoc(&ten) {
                let cu = self.suppress_name_diag;
                self.suppress_name_diag = true;
                let e = self.lower_expr(node);
                self.suppress_name_diag = cu;
                return e;
            }
        }
        self.lower_expr(node)
    }

    /// **ST-409e (`ADR-014` #143)** — tên **chưa phân giải** được phép làm **tiền tố** trong
    /// `Field`/`OptField` mà không phát `VS0301`: kiểu dựng sẵn, `Option`/`Result`/`exec`/`std`
    /// (module/prelude viết hoa) và tên **record/enum người dùng** đã khai trong đơn vị
    /// (`User.from_json(j)`, `Color.Red`) ⇒ `maybe_enum_lit`/gọi tĩnh phân giải tiếp.
    pub(super) fn ten_duoc_lam_tien_to(&self, ten: &str) -> bool {
        self.la_ten_kieu_dung_san(ten)
            || matches!(ten, "Option" | "Result" | "exec" | "std")
            || self.rec_names.iter().any(|(n, _)| n == ten)
            || self.enum_names.iter().any(|(n, _)| n == ten)
    }

    /// **ST-409e (`ADR-014` #143)** — tên **chưa phân giải** được phép xuất hiện ở vị trí **callee**
    /// mà không phát `VS0301`: biến thể enum, `newtype`, kiểu dựng sẵn, và builtin chỉ gọi được.
    fn la_ten_goi_duoc(&self, ten: &str) -> bool {
        /// Builtin **chỉ** hợp lệ ở vị trí gọi (không phải giá trị hạng nhất) — danh sách khoá theo
        /// `ADR-014` #143; thêm/bớt phải qua Agent 0.
        const BUILTIN_GOI_DUOC: [&str; 25] = [
            "assert",
            "weak",
            "assert_eq",
            "assert_ne",
            "assert_err",
            "select_recv",
            "select_recv_timeout",
            "select_send",
            "select_send_timeout",
            "task_cancel",
            "task_await_timeout",
            "task_all",
            "task_race",
            "ls",
            "open",
            "render",
            "get",
            "select",
            "sort_by",
            "where",
            "each",
            "first",
            "count",
            "collect",
            "pass",
        ];
        self.variant_index.iter().any(|(n, _, _)| n == ten)
            || self.newtypes.iter().any(|(n, _)| n == ten)
            || self.la_ten_kieu_dung_san(ten)
            || BUILTIN_GOI_DUOC.contains(&ten)
    }

    pub(super) fn lower_if_expr(&mut self, node: &Node, expect: Option<Type>) -> HExpr {
        let span = node.span;
        // **VD-265**: nhánh ở **vị trí giá trị** — biểu thức cuối mang kiểu mong đợi (như
        // [`Lowerer::lower_suite_ret`]) để constructor generic lồng trong `if` giữ instantiation.
        let then_ret = expect.clone();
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
                    .map(|s| self.lower_suite_ret(s, then_ret))
                    .unwrap_or_default();
                if is_let {
                    self.pop_frame();
                }
                (cond, then)
            }
            None => (
                HCond::Expr(HExpr::Error { span }),
                node.child(NodeKind::Suite)
                    .map(|s| self.lower_suite_ret(s, expect.clone()))
                    .unwrap_or_default(),
            ),
        };
        let mut elifs = Vec::new();
        for arm in node.children().filter(|n| n.kind == NodeKind::ElifArm) {
            let body = arm
                .child(NodeKind::Suite)
                .map(|s| self.lower_suite_ret(s, expect.clone()))
                .unwrap_or_default();
            let c = arm
                .children()
                .find(|n| n.kind != NodeKind::Suite)
                .map(|n| self.lower_cond(n))
                .unwrap_or(HCond::Expr(HExpr::Error { span: arm.span }));
            elifs.push((c, body));
        }
        let else_ = node
            .children()
            .find(|n| n.kind == NodeKind::ElseArm)
            .and_then(|a| a.child(NodeKind::Suite))
            .map(|s| self.lower_suite_ret(s, expect))
            .unwrap_or_default();
        HExpr::If {
            cond: Box::new(cond),
            then,
            elifs,
            else_,
            ty: Type::Unknown,
            span,
        }
    }

    pub(super) fn lower_lambda(&mut self, node: &Node, parent_expect: Option<Type>) -> HExpr {
        let span = node.span;
        self.push_frame(FrameKind::Fn, span);
        // **ST-514 lambda-expect**: Fn-expect của cha (đã bóc Opt) nuôi param/ret
        // chưa chú thích — chỉ khi qua cổng kiểu cụ thể (không `{error}`, không
        // tham số generic chưa giải, không TypeRef chưa biết) để generic `ap[T]`
        // không bị điền `T` rồi đỏ `VS0303`.
        let fn_expect: Option<(Vec<Type>, Type)> = match parent_expect.as_ref().map(bo_opt) {
            Some(Type::Fn(ps, r)) => Some((ps.to_vec(), (**r).clone())),
            _ => None,
        };
        let mut params: Vec<HParam> = Vec::new();
        if let Some(lp) = node.child(NodeKind::LambdaParams) {
            for (idx, p) in lp
                .children()
                .filter(|n| n.kind == NodeKind::Param)
                .enumerate()
            {
                let Some((name, psp)) = self.first_ident(p) else {
                    continue;
                };
                let ty = match p.child(NodeKind::Type) {
                    Some(t) => self.resolve_type(t),
                    None => match &fn_expect {
                        Some((ps, _)) => match ps.get(idx) {
                            Some(t) if self.duoc_dien_tu_expect(t) => t.clone(),
                            _ => Type::Unknown,
                        },
                        None => Type::Unknown,
                    },
                };
                let sym = self.declare(&name, SymKind::Param, psp, Some(ty.clone()));
                params.push(HParam {
                    name,
                    span: psp,
                    sym,
                    ty,
                    named: false,
                    is_self: false,
                    is_var_self: false,
                    default: None,
                    variadic: false,
                });
            }
        }
        let khai_ret = node.child(NodeKind::Type).map(|t| self.resolve_type(t));
        let ret = match &khai_ret {
            Some(t) => t.clone(),
            None => match &fn_expect {
                Some((_, r)) if self.duoc_dien_tu_expect(r) => r.clone(),
                _ => Type::Unknown,
            },
        };
        // Lambda không khai kiểu trả về mà nằm dưới expect dạng hàm: thân dùng
        // kiểu trả về của expect làm mong đợi (ret HIR giữ nguyên như khai báo).
        let body_expect = match &khai_ret {
            Some(t) => t.clone(),
            None => match parent_expect.as_ref().map(bo_opt) {
                Some(Type::Fn(_, r)) => (**r).clone(),
                _ => Type::Unknown,
            },
        };
        // **VD-263**: `return`/biểu thức cuối của **lambda** dùng kiểu trả về của chính nó.
        let luu_ret = self.cur_ret.replace(body_expect.clone());
        let body = match node.child(NodeKind::Suite) {
            Some(s) => HBody::Stmts(self.lower_suite_ret(s, Some(body_expect.clone()))),
            None => {
                let e = node
                    .children()
                    .filter(|n| n.kind != NodeKind::LambdaParams && n.kind != NodeKind::Type)
                    .last()
                    .map(|c| self.lower_expr_as(c, Some(body_expect.clone())))
                    .unwrap_or(HExpr::Error { span });
                HBody::Expr(Box::new(e))
            }
        };
        self.cur_ret = luu_ret;
        self.pop_frame();
        HExpr::Lambda {
            params,
            ret,
            body,
            span,
        }
    }
}
