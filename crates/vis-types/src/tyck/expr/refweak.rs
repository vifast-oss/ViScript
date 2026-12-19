// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1369 (ADR-035 hướng A)** — kiểu phương thức lõi `ref[T]`/`weak[T]`.
//!
//! Tách khỏi `tyck/expr/goi.rs` (R1-mềm, khuôn `kenh.rs`). Một nguồn kiểu cho:
//! `ref.get/set/replace/weak/is_alive`, `weak.upgrade/is_alive`.

use vis_hir::hir::HExpr;
use vis_hir::ty::Type;
use vis_syntax::Span;

use super::super::{Checker, MISMATCH, NO_FIELD};

impl<'a> Checker<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn kiem_ref_method(
        &mut self,
        la_yeu: bool,
        inner: Type,
        name: &str,
        arg_tys: &[Type],
        args: &[HExpr],
        span: Span,
    ) -> Option<Type> {
        let (so_args, ret) = match (la_yeu, name) {
            (false, "get") => (0, inner.clone()),
            (false, "set") => (1, Type::Unit),
            (false, "replace") => (1, inner.clone()),
            (false, "weak") => (
                0,
                Type::TypeRef {
                    name: "weak".into(),
                    args: vec![inner.clone()],
                },
            ),
            (false, "is_alive") => (0, Type::Bool),
            (true, "upgrade") => (
                0,
                Type::Opt(Box::new(Type::TypeRef {
                    name: "ref".into(),
                    args: vec![inner.clone()],
                })),
            ),
            (true, "is_alive") => (0, Type::Bool),
            _ => {
                let recv = if la_yeu { "weak" } else { "ref" };
                let shown = self.show(&Type::TypeRef {
                    name: recv.into(),
                    args: vec![inner],
                });
                self.diag_msg(
                    NO_FIELD,
                    format!("`{shown}` không có phương thức `{name}`"),
                    span,
                    vis_diag::MsgId::NoMethod,
                    vec![shown, name.to_string()],
                );
                return Some(Type::Error);
            }
        };
        self.arity(args, so_args, name, span);
        if so_args == 1 {
            self.arg_ty(arg_tys, 0, &inner, name, args, span);
        }
        // Đề phòng `inner` lỗi lan truyền: giữ `Error` thay vì bọc `ref[{error}]` vô ích.
        if matches!(inner, Type::Error) && !matches!(ret, Type::Unit | Type::Bool) {
            return Some(Type::Error);
        }
        Some(ret)
    }

    /// Kiểm `weak(x)` toàn cục: `x` phải `ref[T]`, kết quả `weak[T]`.
    pub(super) fn kiem_weak_builtin(&mut self, args: &[HExpr], tys: &[Type], span: Span) -> Type {
        if args.len() != 1 {
            self.diag_mau(
                super::super::ARG_COUNT,
                "t0199",
                span,
                &["weak".to_string(), "1".to_string(), args.len().to_string()],
            );
            return Type::Error;
        }
        match tys.first() {
            Some(Type::TypeRef { name, args: a })
                if (name == "ref" || name == "Ref") && a.len() == 1 =>
            {
                Type::TypeRef {
                    name: "weak".into(),
                    args: vec![a[0].clone()],
                }
            }
            Some(Type::Error) | None => Type::Error,
            Some(other) => {
                let got = self.show(other);
                self.diag_msg(
                    MISMATCH,
                    format!("`weak` cần `ref[T]`, được `{got}`"),
                    span,
                    vis_diag::MsgId::TypeMismatch,
                    vec![String::new(), "ref[T]".into(), got],
                );
                Type::Error
            }
        }
    }
}
