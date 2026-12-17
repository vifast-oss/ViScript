// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — các nhánh phương thức Str/Map/Option tách cơ cấu từ `tyck/expr/goi.rs`.
use super::*;

impl<'a> Checker<'a> {
    pub(super) fn kiem_arm_str(
        &mut self,
        arg_tys: &[Type],
        name: &str,
        args: &[HExpr],
        span: vis_syntax::Span,
    ) -> Option<Type> {
        Some({
            let row = vis_hir::builtin_method::tra_id(RecvKind::Str, name)?;
            // **ST-669 (VD-723)**: method chuỗi Python có tham số phụ.
            let want = row.arity as usize;
            if args.len() == want + 1 {
                let goi_y = match name {
                    "replace" if want == 2 => " — gợi ý: dùng `str.replace_n(s, cũ, mới, n)`",
                    "split" if want == 1 => " — gợi ý: dùng `str.splitn(s, sep, n)`",
                    "find" if want == 1 => " — gợi ý: cắt trước bằng `str.slice` rồi `find`",
                    _ => "",
                };
                if !goi_y.is_empty() {
                    self.diag_mau(
                        ARG_COUNT,
                        "t0197",
                        span,
                        &[
                            (name).to_string(),
                            (want).to_string(),
                            (args.len()).to_string(),
                            (goi_y).to_string(),
                        ],
                    );
                    for (i, prm) in row.params.iter().enumerate() {
                        let w = super::super::super::thay_gen(&prm.sang_type(), &[]);
                        self.arg_ty(arg_tys, i, &w, name, args, span);
                    }
                    return Some(super::super::super::thay_gen(&row.ret.sang_type(), &[]));
                }
            }
            self.arity(args, row.arity as usize, name, span);
            match row.dac_thu {
                DacThu::Thuong => {
                    let bang: Vec<(String, Type)> = vec![];
                    for (i, prm) in row.params.iter().enumerate() {
                        let want = super::super::super::thay_gen(&prm.sang_type(), &bang);
                        self.arg_ty(arg_tys, i, &want, name, args, span);
                    }
                    super::super::super::thay_gen(&row.ret.sang_type(), &bang)
                }
                _ => Type::Error,
            }
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn kiem_arm_map(
        &mut self,
        kk: Type,
        vv: Type,
        arg_tys: &[Type],
        name: &str,
        args: &[HExpr],
        span: vis_syntax::Span,
        ten_span: vis_syntax::Span,
    ) -> Option<Type> {
        Some({
            let row = vis_hir::builtin_method::tra_id(RecvKind::Map, name)?;
            // **ST-666 (VD-721)**: `.get(k, mặc_định)` kiểu Python.
            if name == "get" && args.len() == 2 && row.arity == 1 {
                self.diag_goi_y_mau(
                    ARG_COUNT,
                    "t0285",
                    span,
                    Some(Box::new(vis_syntax::Suggestion {
                        title: "Thay `get` bằng `get_or`".to_string(),
                        span: ten_span,
                        replacement: "get_or".to_string(),
                    })),
                    &[],
                );
                let bang: Vec<(String, Type)> =
                    vec![("K".to_string(), kk.clone()), ("V".to_string(), vv.clone())];
                let want = super::super::super::thay_gen(&row.params[0].sang_type(), &bang);
                self.arg_ty(arg_tys, 0, &want, name, args, span);
                return Some(super::super::super::thay_gen(&row.ret.sang_type(), &bang));
            }
            self.arity(args, row.arity as usize, name, span);
            match row.dac_thu {
                DacThu::Thuong => {
                    let bang: Vec<(String, Type)> =
                        vec![("K".to_string(), kk), ("V".to_string(), vv)];
                    for (i, prm) in row.params.iter().enumerate() {
                        let want = super::super::super::thay_gen(&prm.sang_type(), &bang);
                        self.arg_ty(arg_tys, i, &want, name, args, span);
                    }
                    super::super::super::thay_gen(&row.ret.sang_type(), &bang)
                }
                _ => Type::Error,
            }
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn kiem_arm_opt(
        &mut self,
        t: Type,
        arg_tys: &[Type],
        name: &str,
        args: &[HExpr],
        span: vis_syntax::Span,
    ) -> Option<Type> {
        Some({
            let row = vis_hir::builtin_method::tra_id(RecvKind::Option, name)?;
            self.arity(args, row.arity as usize, name, span);
            let bang: Vec<(String, Type)> = vec![("T".to_string(), t.clone())];
            match row.id {
                BuiltinMethodId::OptionMap => match arg_tys.first() {
                    Some(Type::Fn(params, ret)) => {
                        if params.len() != 1 {
                            self.diag_mau(MISMATCH, "t0152", span, &[]);
                        }
                        Type::Opt(ret.clone())
                    }
                    Some(Type::Error) | None => Type::Opt(Box::new(Type::Error)),
                    Some(other) => {
                        let o = other.clone();
                        self.diag_mau(
                            MISMATCH,
                            "t0175",
                            span,
                            std::slice::from_ref(&(self.show(&o)).to_string()),
                        );
                        Type::Opt(Box::new(Type::Error))
                    }
                },
                BuiltinMethodId::OptionAndThen => match arg_tys.first().cloned() {
                    Some(Type::Fn(params, ret)) => {
                        if params.len() != 1 {
                            self.diag_mau(MISMATCH, "t0178", span, &[]);
                        }
                        match *ret {
                            Type::Opt(_) | Type::Error => *ret,
                            other => {
                                self.diag_mau(
                                    MISMATCH,
                                    "t0286",
                                    span,
                                    std::slice::from_ref(&(self.show(&other)).to_string()),
                                );
                                Type::Opt(Box::new(Type::Error))
                            }
                        }
                    }
                    Some(Type::Error) | None => Type::Opt(Box::new(Type::Error)),
                    Some(other) => {
                        self.diag_mau(
                            MISMATCH,
                            "t0181",
                            span,
                            std::slice::from_ref(&(self.show(&other)).to_string()),
                        );
                        Type::Opt(Box::new(Type::Error))
                    }
                },
                BuiltinMethodId::OptionFilter => {
                    match arg_tys.first() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag_mau(MISMATCH, "t0160", span, &[]);
                            }
                            if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                self.diag_mau(MISMATCH, "t0161", span, &[]);
                            }
                        }
                        Some(Type::Error) | None => {}
                        Some(other) => {
                            let o = other.clone();
                            self.diag_mau(
                                MISMATCH,
                                "t0162",
                                span,
                                std::slice::from_ref(&(self.show(&o)).to_string()),
                            );
                        }
                    }
                    Type::Opt(Box::new(t.clone()))
                }
                BuiltinMethodId::OptionUnwrapOrElse => match arg_tys.first().cloned() {
                    Some(Type::Fn(params, ret)) => {
                        if !params.is_empty() {
                            self.diag_mau(MISMATCH, "t0182", span, &[]);
                        }
                        // **ST-815**: closure phải trả **cùng `T`** với Option (nếu `None`
                        // trả kiểu khác thì kiểu kết quả không tĩnh được).
                        if self.ret_khop(&ret, &t) {
                            *ret
                        } else {
                            let (want, got) = (self.show(&t), self.show(&ret));
                            self.diag_msg(
                                MISMATCH,
                                format!("`unwrap_or_else` cần hàm trả `{want}`, được `{got}`"),
                                span,
                                vis_diag::MsgId::TypeMismatch,
                                vec![String::new(), want, got],
                            );
                            t.clone()
                        }
                    }
                    Some(Type::Error) | None => t.clone(),
                    Some(other) => {
                        self.diag_mau(
                            MISMATCH,
                            "t0183",
                            span,
                            std::slice::from_ref(&(self.show(&other)).to_string()),
                        );
                        t.clone()
                    }
                },
                BuiltinMethodId::OptionOkOr => {
                    let e = arg_tys.first().cloned().unwrap_or(Type::Error);
                    Type::Result(Box::new(t.clone()), Box::new(e))
                }
                // `is_some/is_none/unwrap_or/expect` — arity + `params` + `ret` đủ.
                _ => {
                    for (i, prm) in row.params.iter().enumerate() {
                        let want = super::super::super::thay_gen(&prm.sang_type(), &bang);
                        self.arg_ty(arg_tys, i, &want, name, args, span);
                    }
                    super::super::super::thay_gen(&row.ret.sang_type(), &bang)
                }
            }
        })
    }
}
