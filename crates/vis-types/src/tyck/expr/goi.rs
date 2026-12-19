// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-285 (VD-272)** — nhánh **gọi** của `tyck/expr.rs`: `kiem_call`, `kiem_args`,
//! `kiem_method` — tách nguyên văn (R0 refactor, 0 đổi hành vi).
//!
//! Mô-đun con của `tyck::expr` nên dùng chung `diag`/`coerce`/`kiem_expr`/`phu` của cha.
//! `kiem_args`/`kiem_method` giữ `pub(crate)` vì `tyck/tuy_chon.rs` gọi trực tiếp.

use vis_hir::hir::HExpr;
use vis_hir::ty::Type;

use super::super::{Checker, ARG_COUNT, MISMATCH, NO_TYPE};
use vis_hir::builtin_method::{BuiltinMethodId, DacThu, RecvKind};

mod than;

impl<'a> Checker<'a> {
    /// Phương thức lõi trên `list`/`str`/`map` (ST-13): trả `None` nếu `recv` không phải kiểu có
    /// phương thức (để nhánh bản ghi/enum xử lý). Phương thức lạ ⇒ `VS0403` (tyck chặn trước khi chạy).
    pub(crate) fn kiem_method(
        &mut self,
        recv: &Type,
        name: &str,
        args: &[HExpr],
        span: vis_syntax::Span,
        ten_span: vis_syntax::Span,
    ) -> Option<Type> {
        // **ST-844 (ADR-022/VD-875)** — phương thức trên `Task[T]`: `cancel()`, `await_timeout(ms)`.
        if let Type::TypeRef {
            name: tn,
            args: tas,
        } = recv
        {
            if (tn == "Task" || tn == "task") && tas.len() == 1 {
                match name {
                    "cancel" => {
                        self.arity(args, 0, name, span);
                        return Some(Type::Bool);
                    }
                    "await_timeout" => {
                        self.arity(args, 1, name, span);
                        let t = self.kiem_expr(&args[0]);
                        if !matches!(t, Type::Int | Type::Error) {
                            self.diag_mau(MISMATCH, "t0148", span, &[]);
                        }
                        return Some(Type::Opt(Box::new(tas[0].clone())));
                    }
                    _ => {}
                }
            }
        }
        // **ST-530a (#251)**: đẩy kiểu phần tử kỳ vọng trước khi kiểm đối số để
        // lambda chưa chú thích nhận `elem` thật; truncate sau để cân bằng kể cả
        // khi đối số không phải lambda.
        // **ST-822**: `m[a..b]` hạ thành `.slice(a, b)` nhưng map không cắt lát — giữ chẩn
        // đoán khoá map (`VS0412`) thay vì "không có trường slice" (kể cả map suy luận, khi
        // Lowerer không biết kiểu tĩnh của base).
        if let Type::Map(k, _) = recv {
            if name == "slice" || name == "$slice_incl" {
                self.diag_mau(
                    MISMATCH,
                    "t0149",
                    span,
                    std::slice::from_ref(&(self.show(k)).to_string()),
                );
                return Some(Type::Error);
            }
        }
        let ky_vong = self.hof_elem_ky_vong(recv, name);
        let saved_muc_tieu = self.muc_tieu_lambda.len();
        let mut arg_tys: Vec<Type> = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            if i == 0 {
                if let Some(t) = &ky_vong {
                    self.muc_tieu_lambda.push(t.clone());
                }
            }
            arg_tys.push(self.kiem_expr(a));
            if i == 0 {
                self.muc_tieu_lambda.truncate(saved_muc_tieu);
            }
        }
        // **ST-815b**: kiểm **tham số** của closure/hàm HOF với phần tử — contextual
        // typing chỉ điền khi tham số chưa chú thích; chú thích sai trước đây lọt.
        if let Some(kv) = &ky_vong {
            self.kiem_hof_param(kv, name, args, &arg_tys, span);
        }
        let elem = |t: &Type| match t {
            Type::List(e) => (**e).clone(),
            _ => Type::Error,
        };
        let out = match recv {
            // **ST-61 (VD-96)**: kênh — phần phương thức ở `kenh.rs` (`send`/`recv`/`close`), tách
            // tệp để giữ R1.
            Type::TypeRef {
                name: k,
                args: c_args,
            } if k == "Chan" && c_args.len() == 1 => {
                return self.kiem_chan_method(c_args, name, &arg_tys, args, span);
            }
            // **ST-1369 (ADR-035 hướng A)**: phương thức lõi `ref[T]`/`weak[T]` ở `refweak.rs`.
            Type::TypeRef {
                name: k,
                args: c_args,
            } if (k == "ref" || k == "Ref") && c_args.len() == 1 => {
                return self.kiem_ref_method(false, c_args[0].clone(), name, &arg_tys, args, span);
            }
            Type::TypeRef {
                name: k,
                args: c_args,
            } if (k == "weak" || k == "Weak") && c_args.len() == 1 => {
                return self.kiem_ref_method(true, c_args[0].clone(), name, &arg_tys, args, span);
            }
            // **ST-410b (ADR-014 Pha 2A)**: phương thức bản ghi dựng sẵn.
            Type::Record(rec_id) => {
                let rec_name = self
                    .types
                    .rec(*rec_id)
                    .and_then(|r| r.name.clone())
                    .unwrap_or_default();
                // **ST-516 (S1)**: cặp cứng trước đây nay tra bảng dùng chung
                // `vis_hir::builtin_method` (hai hàng `Span.to_str`/`Error.show`
                // đều không tham số, trả `str`).
                if vis_hir::builtin_method::tra(rec_name.as_str(), name).is_some() {
                    self.arity(args, 0, name, span);
                    Type::Str
                } else {
                    return None;
                }
            }
            Type::Set(inner) => {
                let e = (**inner).clone();
                // **ST-516 S2-3b**: tra bảng dùng chung (arity hoist một lần).
                let row = vis_hir::builtin_method::tra_id(RecvKind::Set, name)?;
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> = vec![("T".to_string(), e)];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                    _ => Type::Error,
                }
            }
            Type::List(_) => {
                let e = elem(recv);
                // **ST-516 S2-3b**: tra bảng dùng chung; nhánh đặc thù giữ
                // nguyên văn thân cũ (chỉ bỏ dòng arity đã hoist ở đầu arm).
                let row = vis_hir::builtin_method::tra_id(RecvKind::List, name)?;
                // **ST-666 (VD-721)**: `.get(i, mặc_định)` kiểu Python.
                if name == "get" && args.len() == 2 && row.arity == 1 {
                    self.diag_mau(ARG_COUNT, "t0150", span, &[]);
                    let bang: Vec<(String, Type)> = vec![("T".to_string(), e.clone())];
                    let want = super::super::thay_gen(&row.params[0].sang_type(), &bang);
                    self.arg_ty(&arg_tys, 0, &want, name, args, span);
                    return Some(super::super::thay_gen(&row.ret.sang_type(), &bang));
                }
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> = vec![("T".to_string(), e.clone())];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        let ret = super::super::thay_gen(&row.ret.sang_type(), &bang);
                        // **ST-523a (VD-616)**: `list.to_set()` phải áp **cùng luật khoá hợp lệ**
                        // như literal `set{…}` — chặn `fn`/`chan`/`task`/`cap`/`dyn`/`stream`
                        // lọt qua suy luận `set[T]` (literal đã chặn, còn đường method thì chưa).
                        if row.id == BuiltinMethodId::ListToSet
                            && !e.is_error()
                            && !super::super::hop::la_kieu_khoa_hop_le(&e, self.types)
                        {
                            self.diag_mau(
                                MISMATCH,
                                "t0151",
                                span,
                                std::slice::from_ref(&(self.show(&e)).to_string()),
                            );
                            return Some(Type::Set(Box::new(Type::Error)));
                        }
                        ret
                    }
                    _ => match row.id {
                        BuiltinMethodId::ListMap => {
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            // **ST-690 (VD-742)**: `map` cần hàm **1 tham số** — trước đây
                            // hàm 2 tham số qua `check` rồi trap ở `collect()`.
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag_mau(MISMATCH, "t0152", span, &[]);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => Type::List(ret),
                                Type::Error => Type::List(Box::new(Type::Error)),
                                other => {
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0153",
                                        span,
                                        std::slice::from_ref(&(self.show(&other)).to_string()),
                                    );
                                    Type::List(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::ListFlatMap => {
                            // **ST-697 (VD-749)**: `flat_map` cần hàm **1 tham số** trả `list`;
                            // kết quả là `list[U]` (không lồng), khác `map` + `flatten`.
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag_mau(MISMATCH, "t0154", span, &[]);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => match *ret {
                                    Type::List(inner) => Type::List(inner),
                                    Type::Error => Type::List(Box::new(Type::Error)),
                                    other => {
                                        self.diag_mau(
                                            MISMATCH,
                                            "t0155",
                                            span,
                                            std::slice::from_ref(&(self.show(&other)).to_string()),
                                        );
                                        Type::List(Box::new(Type::Error))
                                    }
                                },
                                Type::Error => Type::List(Box::new(Type::Error)),
                                other => {
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0156",
                                        span,
                                        std::slice::from_ref(&(self.show(&other)).to_string()),
                                    );
                                    Type::List(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::ListFilterMap => {
                            // **ST-700 (VD-752)**: `filter_map` cần hàm **1 tham số** trả
                            // `Option[U]`; bỏ `None`, giữ payload `Some` ⇒ `list[U]`.
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag_mau(MISMATCH, "t0157", span, &[]);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => match *ret {
                                    Type::Opt(inner) => Type::List(inner),
                                    Type::Error => Type::List(Box::new(Type::Error)),
                                    other => {
                                        self.diag_mau(
                                            MISMATCH,
                                            "t0158",
                                            span,
                                            std::slice::from_ref(&(self.show(&other)).to_string()),
                                        );
                                        Type::List(Box::new(Type::Error))
                                    }
                                },
                                Type::Error => Type::List(Box::new(Type::Error)),
                                other => {
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0159",
                                        span,
                                        std::slice::from_ref(&(self.show(&other)).to_string()),
                                    );
                                    Type::List(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::ListFilter => {
                            // ST-13b (mục 6): `filter` phải nhận **hàm 1 tham số** trả `bool`.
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
                            Type::List(Box::new(e))
                        }
                        BuiltinMethodId::ListAny | BuiltinMethodId::ListAll => {
                            match arg_tys.first() {
                                Some(Type::Fn(params, ret)) => {
                                    if params.len() != 1 {
                                        self.diag_mau(
                                            MISMATCH,
                                            "t0163",
                                            span,
                                            std::slice::from_ref(&(name).to_string()),
                                        );
                                    }
                                    if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                        self.diag_mau(
                                            MISMATCH,
                                            "t0164",
                                            span,
                                            std::slice::from_ref(&(name).to_string()),
                                        );
                                    }
                                }
                                Some(Type::Error) | None => {}
                                Some(other) => {
                                    let o = other.clone();
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0165",
                                        span,
                                        &[(name).to_string(), (self.show(&o)).to_string()],
                                    );
                                }
                            }
                            Type::Bool
                        }
                        BuiltinMethodId::ListFind => {
                            match arg_tys.first() {
                                Some(Type::Fn(params, ret)) => {
                                    if params.len() != 1 {
                                        self.diag_mau(MISMATCH, "t0166", span, &[]);
                                    }
                                    if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                        self.diag_mau(MISMATCH, "t0167", span, &[]);
                                    }
                                }
                                Some(Type::Error) | None => {}
                                Some(other) => {
                                    let o = other.clone();
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0168",
                                        span,
                                        std::slice::from_ref(&(self.show(&o)).to_string()),
                                    );
                                }
                            }
                            Type::Opt(Box::new(e))
                        }
                        BuiltinMethodId::ListEach => {
                            // ST-13b (mục 6): `each` phải nhận **hàm 1 tham số**.
                            match arg_tys.first() {
                                Some(Type::Fn(params, _)) => {
                                    if params.len() != 1 {
                                        let n = params.len();
                                        self.diag_mau(
                                            MISMATCH,
                                            "t0169",
                                            span,
                                            std::slice::from_ref(&(n).to_string()),
                                        );
                                    }
                                }
                                Some(Type::Error) | None => {}
                                Some(other) => {
                                    let o = other.clone();
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0170",
                                        span,
                                        std::slice::from_ref(&(self.show(&o)).to_string()),
                                    );
                                }
                            }
                            Type::Unit
                        }
                        BuiltinMethodId::ListSum => {
                            // ST-13b (mục 6): `sum` chỉ trên list **số**.
                            if !matches!(e, Type::Int | Type::Float | Type::Error) {
                                let t = e.clone();
                                self.diag_mau(
                                    MISMATCH,
                                    "t0171",
                                    span,
                                    std::slice::from_ref(&(self.show(&t)).to_string()),
                                );
                                return Some(Type::Error);
                            }
                            e
                        }
                        _ => Type::Error,
                    },
                }
            }
            Type::Stream(inner) => {
                let e = (**inner).clone();
                let row = vis_hir::builtin_method::tra_id(RecvKind::Stream, name)?;
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> = vec![("T".to_string(), e.clone())];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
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
                        _ => Type::Error,
                    },
                }
            }
            Type::DynTrait(trait_name) => {
                // ST-412c (ADR-014 Pha 3B): gọi method qua TraitSig.
                if trait_name == "Show" && name == "show" {
                    self.arity(args, 0, name, span);
                    return Some(Type::Str);
                }
                // ST-514 lát 1 (VD-597 Q1): clone chữ ký trước vòng lặp (tránh
                // giữ borrow qua `&mut self`), kiểm arity cứng rồi `coerce_e`
                // từng đối số — int-literal→float vẫn được nhận như gọi tĩnh.
                if let Some(sig) = self
                    .types
                    .trait_methods
                    .iter()
                    .find(|(t, m, _)| t == trait_name && m == name)
                    .map(|(_, _, s)| s.clone())
                {
                    self.arity(args, sig.params.len(), name, span);
                    let ret = if sig.is_async {
                        Type::TypeRef {
                            name: "Task".into(),
                            args: vec![sig.ret.clone()],
                        }
                    } else {
                        sig.ret.clone()
                    };
                    for (i, a) in args.iter().enumerate() {
                        if let (Some(want), Some(t)) = (sig.params.get(i), arg_tys.get(i)) {
                            let want = want.clone();
                            self.coerce_cuoi(a, t, &want, "đối số");
                        }
                    }
                    return Some(ret);
                }
                if trait_name == "Show" {
                    self.diag_mau(
                        MISMATCH,
                        "t0172",
                        span,
                        std::slice::from_ref(&(name).to_string()),
                    );
                } else if !self
                    .types
                    .trait_methods
                    .iter()
                    .any(|(t, _, _)| t == trait_name)
                {
                    self.diag_mau(
                        NO_TYPE,
                        "t0173",
                        span,
                        std::slice::from_ref(&(trait_name).to_string()),
                    );
                } else {
                    self.diag_mau(
                        MISMATCH,
                        "t0174",
                        span,
                        &[(trait_name).to_string(), (name).to_string()],
                    );
                }
                return Some(Type::Error);
            }
            Type::Str => {
                return self.kiem_arm_str(&arg_tys, name, args, span);
            }
            Type::Map(k, v) => {
                return self.kiem_arm_map(
                    (**k).clone(),
                    (**v).clone(),
                    &arg_tys,
                    name,
                    args,
                    span,
                    ten_span,
                );
            }
            // **ST-814**: phương thức lõi `Option[T]` — receiver là `Type::Opt`.
            Type::Opt(inner) => {
                return self.kiem_arm_opt((**inner).clone(), &arg_tys, name, args, span);
            }
            // **ST-815**: phương thức lõi `Result[T, E]`.
            Type::Result(tt, te) => {
                let t = (**tt).clone();
                let e = (**te).clone();
                let row = vis_hir::builtin_method::tra_id(RecvKind::Result, name)?;
                self.arity(args, row.arity as usize, name, span);
                let bang: Vec<(String, Type)> =
                    vec![("T".to_string(), t.clone()), ("K".to_string(), e.clone())];
                match row.id {
                    BuiltinMethodId::ResultMap => match arg_tys.first() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag_mau(MISMATCH, "t0152", span, &[]);
                            }
                            Type::Result(ret.clone(), Box::new(e.clone()))
                        }
                        Some(Type::Error) | None => {
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                        Some(other) => {
                            let o = other.clone();
                            self.diag_mau(
                                MISMATCH,
                                "t0175",
                                span,
                                std::slice::from_ref(&(self.show(&o)).to_string()),
                            );
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::ResultMapErr => match arg_tys.first() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag_mau(MISMATCH, "t0176", span, &[]);
                            }
                            Type::Result(Box::new(t.clone()), ret.clone())
                        }
                        Some(Type::Error) | None => {
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                        Some(other) => {
                            let o = other.clone();
                            self.diag_mau(
                                MISMATCH,
                                "t0177",
                                span,
                                std::slice::from_ref(&(self.show(&o)).to_string()),
                            );
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::ResultAndThen => match arg_tys.first().cloned() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag_mau(MISMATCH, "t0178", span, &[]);
                            }
                            match *ret {
                                Type::Result(u, e2) => {
                                    if !self.same(&e2, &e) && !e2.is_error_or_unknown() {
                                        let x = (*e2).clone();
                                        self.diag_mau(
                                            MISMATCH,
                                            "t0179",
                                            span,
                                            &[
                                                (self.show(&e)).to_string(),
                                                (self.show(&x)).to_string(),
                                            ],
                                        );
                                    }
                                    Type::Result(u, Box::new(e.clone()))
                                }
                                Type::Error => {
                                    Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                                }
                                other => {
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0180",
                                        span,
                                        std::slice::from_ref(&(self.show(&other)).to_string()),
                                    );
                                    Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                                }
                            }
                        }
                        Some(Type::Error) | None => {
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                        Some(other) => {
                            self.diag_mau(
                                MISMATCH,
                                "t0181",
                                span,
                                std::slice::from_ref(&(self.show(&other)).to_string()),
                            );
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::ResultUnwrapOrElse => match arg_tys.first().cloned() {
                        Some(Type::Fn(params, ret)) => {
                            if !params.is_empty() {
                                self.diag_mau(MISMATCH, "t0182", span, &[]);
                            }
                            // **ST-815**: closure phải trả **cùng `T`** (nhánh `Ok`).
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
                    // `context` đổi `E → Error` (anyhow-style, ADR-019 tinh thần).
                    BuiltinMethodId::ResultContext => {
                        if let Some(t0) = arg_tys.first() {
                            self.arg_ty(&arg_tys, 0, &Type::Str, name, args, span);
                            let _ = t0;
                        }
                        Type::Result(
                            Box::new(t.clone()),
                            Box::new(Type::Record(vis_hir::ty::RecId(0))),
                        )
                    }
                    // `is_ok/is_err/ok/err/unwrap_or/expect` — bảng đủ.
                    _ => {
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                }
            }
            // **ST-808 (đóng #249)**: gọi phương thức trên tham số kiểu `T` có ràng buộc trait
            // (`fn f[T: Greet](x: T)` hoặc `impl Box[T]` với `type Box[T: Greet]`). `T` không có
            // ràng buộc trả `None` để giữ nguyên hành vi cũ cho generic không ràng buộc.
            Type::TypeRef {
                name: gname,
                args: gargs,
            } if gargs.is_empty() && self.la_than(recv) => {
                let bounds = self.bounds_cua(gname);
                if bounds.is_empty() {
                    return None;
                }
                if name == "show" && bounds.iter().any(|b| self.trait_ke_thua(b, "Show")) {
                    self.arity(args, 0, name, span);
                    return Some(Type::Str);
                }
                if name == "eq" && bounds.iter().any(|b| self.trait_ke_thua(b, "Eq")) {
                    self.arity(args, 1, name, span);
                    if let (Some(a0), Some(t0)) = (args.first(), arg_tys.first()) {
                        self.coerce_cuoi(a0, t0, recv, "đối số");
                    }
                    return Some(Type::Bool);
                }
                if name == "to_json" && bounds.iter().any(|b| self.trait_ke_thua(b, "Json")) {
                    self.arity(args, 0, name, span);
                    return Some(Type::Enum(vis_hir::ty::EnumId(0)));
                }
                let mut khop: Option<vis_hir::TraitMethodSig> = None;
                let mut mo_ho = false;
                for (t, m, sig) in &self.types.trait_methods {
                    if m == name && bounds.iter().any(|b| self.trait_ke_thua(b, t)) {
                        match &khop {
                            Some(truoc) if truoc.origin != sig.origin => {
                                mo_ho = true;
                                break;
                            }
                            None => khop = Some(sig.clone()),
                            _ => {}
                        }
                    }
                }
                if mo_ho {
                    self.diag_mau(
                        super::super::NO_FIELD,
                        "t0184",
                        span,
                        &[
                            (name).to_string(),
                            (gname).to_string(),
                            (bounds.join(" + ")).to_string(),
                        ],
                    );
                    return Some(Type::Error);
                }
                if let Some(sig) = khop {
                    self.arity(args, sig.params.len(), name, span);
                    let ret = if sig.is_async {
                        Type::TypeRef {
                            name: "Task".into(),
                            args: vec![sig.ret.clone()],
                        }
                    } else {
                        sig.ret.clone()
                    };
                    for (i, a) in args.iter().enumerate() {
                        if let (Some(want), Some(t)) = (sig.params.get(i), arg_tys.get(i)) {
                            let want = want.clone();
                            self.coerce_cuoi(a, t, &want, "đối số");
                        }
                    }
                    return Some(ret);
                }
                if bounds.iter().all(|b| self.trait_ton_tai(b)) {
                    self.diag_msg(
                        super::super::NO_FIELD,
                        format!(
                            "tham số kiểu `{gname}` (ràng buộc `{}`) không có phương thức `{name}`",
                            bounds.join(" + ")
                        ),
                        span,
                        vis_diag::MsgId::NoMethod,
                        vec![gname.clone(), name.to_string()],
                    );
                }
                return Some(Type::Error);
            }
            _ => return None,
        };
        Some(out)
    }
}
