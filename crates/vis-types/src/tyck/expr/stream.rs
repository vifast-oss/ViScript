// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1386 (0.13-3b/ADR-036)** — tyck phương thức `stream[T]`, tách khỏi `goi.rs` (R1-mềm).
//!
//! Bảng hàng nằm ở `vis_hir::builtin_method`; ở đây kiểm arity/kiểu đối số và rẽ theo
//! `BuiltinMethodId` cho adapter lười/tiêu thụ mới (`flat_map`, `take_while`, `drop_while`,
//! `enumerate`, `chain`, `zip`, `fold`, `any`, `all`, `find`, `last`, `nth`), giữ đúng
//! quy ước chẩn đoán `VS0412` (callback/kiểu) và `VS0401` (số đối số).

use super::*;
use vis_hir::builtin_method::{BuiltinMethodId, DacThu, RecvKind};
use vis_hir::hir::HExpr;

impl<'a> Checker<'a> {
    pub(crate) fn kiem_stream_method(
        &mut self,
        e: Type,
        name: &str,
        arg_tys: &[Type],
        args: &[HExpr],
        span: vis_syntax::Span,
    ) -> Option<Type> {
        let row = vis_hir::builtin_method::tra_id(RecvKind::Stream, name)?;
        self.arity(args, row.arity as usize, name, span);
        Some(match row.dac_thu {
            DacThu::Thuong => {
                let bang: Vec<(String, Type)> = vec![("T".to_string(), e.clone())];
                for (i, prm) in row.params.iter().enumerate() {
                    let want = super::super::thay_gen(&prm.sang_type(), &bang);
                    self.arg_ty(arg_tys, i, &want, name, args, span);
                }
                super::super::thay_gen(&row.ret.sang_type(), &bang)
            }
            _ => match row.id {
                BuiltinMethodId::StreamMap => {
                    let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                    if let Type::Fn(params, _) = &f {
                        if params.len() != 1 {
                            self.diag_mau(MISMATCH, "t0152", span, &[]);
                        }
                    }
                    match f {
                        Type::Fn(_, ret) => Type::Stream(ret),
                        Type::Error => Type::Stream(Box::new(Type::Error)),
                        other => {
                            self.diag_mau(
                                MISMATCH,
                                "t0153",
                                span,
                                std::slice::from_ref(&(self.show(&other)).to_string()),
                            );
                            Type::Stream(Box::new(Type::Error))
                        }
                    }
                }
                BuiltinMethodId::StreamFilterMap => {
                    // **ST-701 (VD-753)**: lười như `map`, nhưng hàm trả `Option`;
                    // bỏ `None`, giữ payload `Some` ⇒ `stream[U]`.
                    let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                    if let Type::Fn(params, _) = &f {
                        if params.len() != 1 {
                            self.diag_mau(MISMATCH, "t0157", span, &[]);
                        }
                    }
                    match f {
                        Type::Fn(_, ret) => match *ret {
                            Type::Opt(inner) => Type::Stream(inner),
                            Type::Error => Type::Stream(Box::new(Type::Error)),
                            other => {
                                self.diag_mau(
                                    MISMATCH,
                                    "t0158",
                                    span,
                                    std::slice::from_ref(&(self.show(&other)).to_string()),
                                );
                                Type::Stream(Box::new(Type::Error))
                            }
                        },
                        Type::Error => Type::Stream(Box::new(Type::Error)),
                        other => {
                            self.diag_mau(
                                MISMATCH,
                                "t0159",
                                span,
                                std::slice::from_ref(&(self.show(&other)).to_string()),
                            );
                            Type::Stream(Box::new(Type::Error))
                        }
                    }
                }
                BuiltinMethodId::StreamFilter => {
                    // ST-412e: `filter` phải nhận hàm 1 tham số trả `bool` (giống list.filter).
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
                    Type::Stream(Box::new(e))
                }
                BuiltinMethodId::StreamFlatMap => {
                    // **ST-1386**: giống `list.flat_map` nhưng lười; hàm 1 tham số trả
                    // `list[U]` ⇒ `stream[U]`. **ST-1423 (VD-1020)**: nhận cả callback trả
                    // `stream[U]` (bung lười) ⇒ `stream[U]`.
                    let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                    if let Type::Fn(params, _) = &f {
                        if params.len() != 1 {
                            self.diag_mau(MISMATCH, "t0154", span, &[]);
                        }
                    }
                    match f {
                        Type::Fn(_, ret) => match *ret {
                            Type::List(inner) => Type::Stream(inner),
                            Type::Stream(inner) => Type::Stream(inner),
                            Type::Error => Type::Stream(Box::new(Type::Error)),
                            other => {
                                self.diag_mau(
                                    MISMATCH,
                                    "t0155",
                                    span,
                                    std::slice::from_ref(&(self.show(&other)).to_string()),
                                );
                                Type::Stream(Box::new(Type::Error))
                            }
                        },
                        Type::Error => Type::Stream(Box::new(Type::Error)),
                        other => {
                            self.diag_mau(
                                MISMATCH,
                                "t0156",
                                span,
                                std::slice::from_ref(&(self.show(&other)).to_string()),
                            );
                            Type::Stream(Box::new(Type::Error))
                        }
                    }
                }
                BuiltinMethodId::StreamTakeWhile
                | BuiltinMethodId::StreamDropWhile
                | BuiltinMethodId::StreamAny
                | BuiltinMethodId::StreamAll
                | BuiltinMethodId::StreamFind => {
                    // **ST-1386**: predicate 1 tham số trả `bool` (cùng quy ước `list`).
                    let la_find = row.id == BuiltinMethodId::StreamFind;
                    match arg_tys.first() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                if la_find {
                                    self.diag_mau(MISMATCH, "t0166", span, &[]);
                                } else {
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0163",
                                        span,
                                        std::slice::from_ref(&(name).to_string()),
                                    );
                                }
                            }
                            if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                if la_find {
                                    self.diag_mau(MISMATCH, "t0167", span, &[]);
                                } else {
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0164",
                                        span,
                                        std::slice::from_ref(&(name).to_string()),
                                    );
                                }
                            }
                        }
                        Some(Type::Error) | None => {}
                        Some(other) => {
                            let o = other.clone();
                            let shown = self.show(&o);
                            if la_find {
                                self.diag_mau(
                                    MISMATCH,
                                    "t0168",
                                    span,
                                    std::slice::from_ref(&shown),
                                );
                            } else {
                                self.diag_mau(MISMATCH, "t0165", span, &[name.to_string(), shown]);
                            }
                        }
                    }
                    match row.id {
                        BuiltinMethodId::StreamAny | BuiltinMethodId::StreamAll => Type::Bool,
                        BuiltinMethodId::StreamFind => Type::Opt(Box::new(e)),
                        _ => Type::Stream(Box::new(e)),
                    }
                }
                BuiltinMethodId::StreamChain | BuiltinMethodId::StreamZip => {
                    // **ST-1386**: nhận cả `stream[T]` lẫn `list[T]` (cùng kiểu phần tử T).
                    match arg_tys.first() {
                        Some(Type::Stream(_)) => {
                            self.arg_ty(
                                arg_tys,
                                0,
                                &Type::Stream(Box::new(e.clone())),
                                name,
                                args,
                                span,
                            );
                        }
                        Some(Type::List(_)) => {
                            self.arg_ty(
                                arg_tys,
                                0,
                                &Type::List(Box::new(e.clone())),
                                name,
                                args,
                                span,
                            );
                        }
                        Some(Type::Error) | None => {}
                        Some(other) => {
                            let shown = self.show(other);
                            self.diag_msg(
                                MISMATCH,
                                format!("`{name}` cần `stream[T]` hoặc `list[T]`, được `{shown}`"),
                                span,
                                vis_diag::MsgId::TypeMismatch,
                                vec![String::new(), "stream[T] | list[T]".to_string(), shown],
                            );
                        }
                    }
                    if row.id == BuiltinMethodId::StreamZip {
                        Type::Stream(Box::new(Type::TypeRef {
                            name: "tuple".into(),
                            args: vec![e.clone(), e],
                        }))
                    } else {
                        Type::Stream(Box::new(e))
                    }
                }
                BuiltinMethodId::StreamTryCollect | BuiltinMethodId::StreamTryForEach => {
                    // **ST-1415 (0.15-1B)**: nhận `stream[Result[T, E]]`; `try_collect` gom `Ok`
                    // thành `Ok(list[T])`, `try_for_each` gọi callback trên `T`; gặp `Err` dừng
                    // sớm và trả `Err(E)`.
                    let la_collect = row.id == BuiltinMethodId::StreamTryCollect;
                    let (t, err) = match &e {
                        Type::Result(t, err) => ((**t).clone(), (**err).clone()),
                        Type::Error | Type::Unknown => {
                            return Some(if la_collect {
                                Type::Result(
                                    Box::new(Type::List(Box::new(Type::Error))),
                                    Box::new(Type::Error),
                                )
                            } else {
                                Type::Result(Box::new(Type::Unit), Box::new(Type::Error))
                            });
                        }
                        other => {
                            let shown = self.show(other);
                            self.diag_msg(
                                MISMATCH,
                                format!(
                                    "`{name}` cần `stream[Result[T, E]]`, được `stream[{shown}]`"
                                ),
                                span,
                                vis_diag::MsgId::TypeMismatch,
                                vec![
                                    String::new(),
                                    "stream[Result[T, E]]".to_string(),
                                    format!("stream[{shown}]"),
                                ],
                            );
                            return Some(Type::Error);
                        }
                    };
                    if la_collect {
                        Type::Result(Box::new(Type::List(Box::new(t))), Box::new(err))
                    } else {
                        match arg_tys.first() {
                            Some(Type::Fn(params, ret)) => {
                                if params.len() != 1 {
                                    self.diag_msg(
                                        MISMATCH,
                                        format!(
                                            "`try_for_each` cần hàm **1 tham số**, được {}",
                                            params.len()
                                        ),
                                        span,
                                        vis_diag::MsgId::TypeMismatch,
                                        vec![
                                            String::new(),
                                            "fn(T) -> ()".to_string(),
                                            params.len().to_string(),
                                        ],
                                    );
                                }
                                if !matches!(**ret, Type::Unit | Type::Error | Type::Unknown) {
                                    let shown = self.show(ret);
                                    self.diag_msg(
                                        MISMATCH,
                                        format!("`try_for_each` cần hàm trả `()`, được `{shown}`"),
                                        span,
                                        vis_diag::MsgId::TypeMismatch,
                                        vec![String::new(), "fn(T) -> ()".to_string(), shown],
                                    );
                                }
                            }
                            Some(Type::Error) | Some(Type::Unknown) | None => {}
                            Some(other) => {
                                let shown = self.show(other);
                                self.diag_msg(
                                    MISMATCH,
                                    format!("`try_for_each` cần hàm, được `{shown}`"),
                                    span,
                                    vis_diag::MsgId::TypeMismatch,
                                    vec![String::new(), "fn(T) -> ()".to_string(), shown],
                                );
                            }
                        }
                        Type::Result(Box::new(Type::Unit), Box::new(err))
                    }
                }
                BuiltinMethodId::StreamFold => {
                    // **ST-1386**: `fold(init: U, f: fn(U, T) -> U) -> U`; `init` quyết định
                    // kiểu kết quả, callback chưa chú thích đã nhận ngữ cảnh `(U, T)` ở trên.
                    let u = arg_tys.first().cloned().unwrap_or(Type::Error);
                    let f = arg_tys.get(1).cloned().unwrap_or(Type::Error);
                    let u_chua = u.is_error_or_unknown()
                        || self.la_than(&u)
                        || super::super::ty_chua_gen(&u, &self.generic_scope);
                    let e_chua = e.is_error_or_unknown()
                        || self.la_than(&e)
                        || super::super::ty_chua_gen(&e, &self.generic_scope);
                    match &f {
                        Type::Fn(params, ret) => {
                            if params.len() != 2 {
                                self.diag_msg(
                                    MISMATCH,
                                    format!("`fold` cần hàm **2 tham số**, được {}", params.len()),
                                    span,
                                    vis_diag::MsgId::TypeMismatch,
                                    vec![
                                        String::new(),
                                        "fn(U, T) -> U".to_string(),
                                        params.len().to_string(),
                                    ],
                                );
                            } else if !u_chua {
                                let p0 = params[0].clone();
                                let p1 = params[1].clone();
                                let p0_chua = p0.is_error_or_unknown()
                                    || self.la_than(&p0)
                                    || super::super::ty_chua_gen(&p0, &self.generic_scope);
                                let p1_chua = p1.is_error_or_unknown()
                                    || self.la_than(&p1)
                                    || super::super::ty_chua_gen(&p1, &self.generic_scope);
                                if !p0_chua && !self.same(&p0, &u) {
                                    self.coerce(&p0, &u, span, "tham số accumulator của `fold`");
                                }
                                if !p1_chua && !e_chua && !self.same(&p1, &e) {
                                    self.coerce(&p1, &e, span, "tham số phần tử của `fold`");
                                }
                            }
                            let r = (**ret).clone();
                            let r_chua = r.is_error_or_unknown()
                                || self.la_than(&r)
                                || super::super::ty_chua_gen(&r, &self.generic_scope);
                            if !r_chua && !u_chua && !self.same(&r, &u) {
                                self.coerce(&r, &u, span, "giá trị trả của `fold`");
                            }
                        }
                        Type::Error | Type::Unknown => {}
                        other => {
                            let shown = self.show(other);
                            self.diag_msg(
                                MISMATCH,
                                format!("`fold` cần hàm, được `{shown}`"),
                                span,
                                vis_diag::MsgId::TypeMismatch,
                                vec![String::new(), "fn(U, T) -> U".to_string(), shown],
                            );
                        }
                    }
                    u
                }
                _ => Type::Error,
            },
        })
    }
}
