// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1441 (0.15-2A/VD-1037)** — kiểm kiểu cho hai builtin nội bộ mà cú pháp `select:`
//! hạ xuống: `$select_wait(...)` (trả chỉ số nhánh thắng `int`) và `$select_take(kênh)`
//! (trả `T?` — giá trị đã chọn hoặc `None` nếu kênh đóng). Người dùng không viết được tên
//! `$...` nên đây là chi tiết hạ, không thêm API-STD.

use vis_hir::hir::{HExpr, LitKind};
use vis_hir::ty::Type;
use vis_syntax::Span;

use super::super::{Checker, MISMATCH};

impl<'a> Checker<'a> {
    fn lit_int(e: &HExpr) -> Option<i64> {
        match e {
            HExpr::Lit { lit, .. } if lit.kind == LitKind::Int => lit.text.parse().ok(),
            _ => None,
        }
    }

    fn chan_elem_select(&mut self, e: &HExpr, span: Span) -> Type {
        let t = self.kiem_expr(e);
        match t {
            Type::Error => Type::Error,
            Type::TypeRef { name, args } if name == "Chan" && args.len() == 1 => args[0].clone(),
            other => {
                let shown_that = self.show(&other);
                self.diag_mau(MISMATCH, "t0187", span, &["select".to_string(), shown_that]);
                Type::Error
            }
        }
    }

    pub(super) fn kiem_select_wait(&mut self, args: &[HExpr], span: Span) -> Type {
        if args.is_empty() || !(args.len() - 1).is_multiple_of(4) {
            // Mã sinh luôn đúng dạng; phòng thủ nếu HIR bị sửa tay.
            self.diag_mau(MISMATCH, "t0187", span, &["select".to_string(), "?".into()]);
            return Type::Error;
        }
        let n = (args.len() - 1) / 4;
        if Self::lit_int(&args[0]) != Some(n as i64) {
            self.diag_mau(MISMATCH, "t0187", span, &["select".to_string(), "?".into()]);
            return Type::Error;
        }
        for i in 0..n {
            let base = 1 + i * 4;
            let loai = Self::lit_int(&args[base]).unwrap_or(-1);
            let e1 = &args[base + 1];
            let e2 = &args[base + 2];
            let guard = &args[base + 3];
            let gsp = guard.span();
            let gt = self.kiem_expr(guard);
            self.hop_nhat(&Type::Bool, &gt, &[], &mut Vec::new(), "select guard", gsp);
            match loai {
                0 => {
                    // recv
                    let _ = self.chan_elem_select(e1, e1.span());
                }
                1 => {
                    // send
                    let elem = self.chan_elem_select(e1, e1.span());
                    let vt = self.kiem_expr(e2);
                    if !elem.is_error() {
                        self.hop_nhat(&elem, &vt, &[], &mut Vec::new(), "select send", e2.span());
                    }
                }
                2 => {
                    // timeout
                    let mt = self.kiem_expr(e1);
                    self.hop_nhat(
                        &Type::Int,
                        &mt,
                        &[],
                        &mut Vec::new(),
                        "select timeout",
                        e1.span(),
                    );
                }
                3 => {
                    // else
                }
                4 => {
                    // await <Task[T]>
                    let t = self.kiem_expr(e1);
                    match t {
                        Type::Error => {}
                        Type::TypeRef { name, args }
                            if (name == "Task" || name == "task") && args.len() == 1 => {}
                        other => {
                            let shown = self.show(&other);
                            self.diag_mau(MISMATCH, "t0211", e1.span(), &[shown]);
                        }
                    }
                }
                _ => {
                    self.diag_mau(
                        MISMATCH,
                        "t0187",
                        args[base].span(),
                        &["select".to_string(), "?".into()],
                    );
                }
            }
        }
        Type::Int
    }

    pub(super) fn kiem_select_take(&mut self, args: &[HExpr], span: Span) -> Type {
        if args.len() != 1 {
            self.diag_mau(MISMATCH, "t0187", span, &["select".to_string(), "?".into()]);
            return Type::Error;
        }
        match self.chan_elem_select(&args[0], span) {
            Type::Error => Type::Error,
            t => Type::Opt(Box::new(t)),
        }
    }
}
