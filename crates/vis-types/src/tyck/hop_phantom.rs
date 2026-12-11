// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-514m (#223)** — thay-phantom theo cấu trúc cho cổng kiểu-cuối: tách khỏi
//! `hop.rs` cho luật R1 (≤1.500 dòng/tệp). Gồm đệ quy phantom theo đích
//! (constructor/container/record/đuôi if-match), loại suy chỉ-đọc `kieu_nut`
//! và hoà hợp theo đích cho lá `Var`.

use super::*;

/// **ST-514m #223**: tên constructor builtin của một callee `Var` (`Some`/`Ok`/`Err`/`None`).
fn ten_ctor_call(callee: &HExpr) -> Option<&str> {
    match callee {
        HExpr::Var { name, .. } => match name.as_str() {
            "Some" | "Ok" | "Err" | "None" => Some(name.as_str()),
            _ => None,
        },
        _ => None,
    }
}

/// **ST-514m #223**: `(tên, đối số đầu)` khi biểu thức là `Ok(arg)`/`Err(arg)` (Call hoặc EnumLit).
fn ctor_result_arg(e: &HExpr) -> Option<(&str, &HExpr)> {
    match e {
        HExpr::Call { callee, args, .. } => match ten_ctor_call(callee) {
            Some(n @ ("Ok" | "Err")) => args.first().map(|a| (n, a)),
            _ => None,
        },
        HExpr::EnumLit { variant, args, .. } if variant == "Ok" || variant == "Err" => {
            args.first().map(|a| (variant.as_str(), a))
        }
        _ => None,
    }
}

impl<'a> Checker<'a> {
    /// Gom kiểu-hiệu-dụng của các phần tử một container: còn `{error}` lồng ở BẤT KỲ
    /// phần tử nào (sau thay-phantom) thì giữ chính phần tử hỏng đó — không lấy phần
    /// tử sạch đầu tiên che đi (lỗ C2 `[Ok(1), h("s")]`).
    fn gom_hieu(&self, effs: Vec<Type>, fa: &Type) -> Type {
        if let Some(d) = effs.iter().find(|t| self.chua_error_bat_ky(t)) {
            return d.clone();
        }
        effs.into_iter().next().unwrap_or_else(|| fa.clone())
    }

    /// Gom các nhánh if/match: mọi nhánh sạch (sau thay-phantom) mới được coi là
    /// đã xác định bởi đích; một nhánh hỏng giữ `{error}` của nhánh đó.
    fn gom_nhanh(&self, effs: Vec<Type>, from: &Type, to: &Type) -> Type {
        if !effs.is_empty() && effs.iter().all(|t| !self.chua_error_long(t)) {
            return to.clone();
        }
        effs.into_iter()
            .find(|t| self.chua_error_long(t))
            .unwrap_or_else(|| from.clone())
    }

    /// Hoà hợp theo đích (ST-514m): thay mọi lá `{error}` trong `from` bằng cây
    /// đích tương ứng — dùng cho lá `Var` mà kiểu môi trường mang dư lượng ảo
    /// của suy-diễn constructor builtin tại điểm khai báo (vd `let r = Err("e")`).
    fn hop_theo_dich(&self, from: &Type, to: &Type) -> Type {
        match (from, to) {
            (Type::Error, _) => to.clone(),
            (Type::List(a), Type::List(b)) => Type::List(Box::new(self.hop_theo_dich(a, b))),
            (Type::Set(a), Type::Set(b)) => Type::Set(Box::new(self.hop_theo_dich(a, b))),
            (Type::Stream(a), Type::Stream(b)) => Type::Stream(Box::new(self.hop_theo_dich(a, b))),
            (Type::Opt(a), Type::Opt(b)) => Type::Opt(Box::new(self.hop_theo_dich(a, b))),
            (Type::Map(a1, a2), Type::Map(b1, b2)) => Type::Map(
                Box::new(self.hop_theo_dich(a1, b1)),
                Box::new(self.hop_theo_dich(a2, b2)),
            ),
            (Type::Result(a1, a2), Type::Result(b1, b2)) => Type::Result(
                Box::new(self.hop_theo_dich(a1, b1)),
                Box::new(self.hop_theo_dich(a2, b2)),
            ),
            (Type::Fn(p1, r1), Type::Fn(p2, r2)) if p1.len() == p2.len() => Type::Fn(
                p1.iter()
                    .zip(p2.iter())
                    .map(|(a, b)| self.hop_theo_dich(a, b))
                    .collect(),
                Box::new(self.hop_theo_dich(r1, r2)),
            ),
            (Type::TypeRef { name: n1, args: a1 }, Type::TypeRef { name: n2, args: a2 })
                if n1 == n2 && a1.len() == a2.len() =>
            {
                Type::TypeRef {
                    name: n1.clone(),
                    args: a1
                        .iter()
                        .zip(a2.iter())
                        .map(|(a, b)| self.hop_theo_dich(a, b))
                        .collect(),
                }
            }
            _ => from.clone(),
        }
    }

    /// Bản ghi có trường nào còn `{error}` lồng sau thay-phantom không (đệ quy từng
    /// trường theo cặp kiểu trường nguồn/đích).
    fn record_co_error_long(
        &self,
        fields: &[(String, HExpr)],
        fid: vis_hir::ty::RecId,
        tid: vis_hir::ty::RecId,
    ) -> bool {
        fields.iter().any(|(name, fe)| {
            match (
                self.types.field(fid, name).map(|f| f.ty.clone()),
                self.types.field(tid, name).map(|f| f.ty.clone()),
            ) {
                (Some(f), Some(t)) => {
                    // Kiểu trường của bản ghi ẩn danh do tầng hạ chốt có thể là
                    // `{error}` trần dù biểu thức trường tự nó sạch (vd
                    // `Some([1.0])`) — khi đó kiểu nút cứu như các lá khác.
                    let nut_sach = self
                        .kieu_nut(fe)
                        .is_some_and(|nt| !self.chua_error_long(&nt));
                    !nut_sach && self.chua_error_bat_ky(&self.bo_phantom_kieu(fe, &f, &t))
                }
                (Some(f), None) => self.chua_error_bat_ky(&f),
                _ => false,
            }
        })
    }

    /// **ST-514m**: phantom trên ĐUÔI thân dạng câu lệnh (wrapper D + nhánh if/match):
    /// đệ quy từng nhánh theo cùng cặp (from, to) thay vì vị từ toàn-thân.
    pub(crate) fn bo_phantom_than(
        &self,
        body: &[vis_hir::hir::HStmt],
        from: &Type,
        to: &Type,
    ) -> Type {
        match body.last() {
            Some(vis_hir::hir::HStmt::Expr(e)) => self.bo_phantom_kieu(e, from, to),
            Some(vis_hir::hir::HStmt::If {
                then, elifs, else_, ..
            }) => {
                let mut effs = vec![self.bo_phantom_than(then, from, to)];
                for (_, ss) in elifs {
                    effs.push(self.bo_phantom_than(ss, from, to));
                }
                if let Some(es) = else_ {
                    effs.push(self.bo_phantom_than(es, from, to));
                }
                self.gom_nhanh(effs, from, to)
            }
            Some(vis_hir::hir::HStmt::Match { arms, .. }) => {
                let effs: Vec<Type> = arms
                    .iter()
                    .map(|a| self.bo_phantom_than(&a.body, from, to))
                    .collect();
                self.gom_nhanh(effs, from, to)
            }
            Some(vis_hir::hir::HStmt::Scope { body, .. })
            | Some(vis_hir::hir::HStmt::Block { body, .. }) => self.bo_phantom_than(body, from, to),
            _ => from.clone(),
        }
    }

    /// Loại suy CHỈ ĐỌC của một nút cho phantom (ST-514m): `Var` qua env, `Call` qua
    /// chữ ký `Fn` của callee là `Var`/`Lambda`, `Field`/`Index`/`Bin` qua nút con đã
    /// có kiểu lưu. `None` = không biết (giữ nguyên kiểu nguồn, không đoán).
    pub(crate) fn kieu_nut(&self, e: &HExpr) -> Option<Type> {
        use vis_hir::hir::{BinOp, UnOp};
        match e {
            HExpr::Lit { ty, .. } => Some(ty.clone()),
            HExpr::Var { sym, .. } => sym.map(|s| self.ty_of(s)),
            HExpr::List { elem, .. } => Some(Type::List(Box::new(elem.clone()))),
            HExpr::Set { elem, .. } => Some(Type::Set(Box::new(elem.clone()))),
            HExpr::Map { key, value, .. } => {
                Some(Type::Map(Box::new(key.clone()), Box::new(value.clone())))
            }
            HExpr::Record { ty, .. }
            | HExpr::EnumLit { ty, .. }
            | HExpr::Opt { ty, .. }
            | HExpr::Tuple { ty, .. }
            | HExpr::If { ty, .. }
            | HExpr::Match { ty, .. } => Some(ty.clone()),
            HExpr::Lambda { params, ret, .. } => Some(Type::Fn(
                params.iter().map(|pm| pm.ty.clone()).collect(),
                Box::new(ret.clone()),
            )),
            HExpr::Call { callee, args, .. } => match ten_ctor_call(callee) {
                Some("Ok") => args
                    .first()
                    .and_then(|a| self.kieu_nut(a))
                    .map(|t| Type::Result(Box::new(t), Box::new(Type::Error))),
                Some("Err") => args
                    .first()
                    .and_then(|a| self.kieu_nut(a))
                    .map(|t| Type::Result(Box::new(Type::Error), Box::new(t))),
                Some("Some") => args
                    .first()
                    .and_then(|a| self.kieu_nut(a))
                    .map(|t| Type::Opt(Box::new(t))),
                Some("None") => Some(Type::Opt(Box::new(Type::Error))),
                _ => {
                    let ft = match callee.as_ref() {
                        HExpr::Var { sym: Some(sy), .. } => Some(self.ty_of(*sy)),
                        HExpr::Lambda { .. } => self.kieu_nut(callee),
                        _ => None,
                    };
                    match ft {
                        Some(Type::Fn(_, ret)) => Some((*ret).clone()),
                        _ => None,
                    }
                }
            },
            HExpr::Field { base, name, .. } => {
                let bt = self.kieu_nut(base)?;
                let bt2 = match bt {
                    Type::Opt(inner) => (*inner).clone(),
                    other => other,
                };
                match &bt2 {
                    Type::Record(id) => self.types.field(*id, name).map(|f| f.ty.clone()),
                    Type::TypeRef { name: tn, args } if tn == "tuple" => name
                        .parse::<usize>()
                        .ok()
                        .and_then(|ix| args.get(ix).cloned()),
                    Type::Enum(_) => Some(bt2.clone()),
                    _ => None,
                }
            }
            HExpr::Index { base, .. } => match self.kieu_nut(base)? {
                Type::List(a) | Type::Set(a) | Type::Stream(a) => Some((*a).clone()),
                Type::Map(_, v) => Some((*v).clone()),
                _ => None,
            },
            HExpr::Bin { op, lhs, rhs, .. } => match *op {
                BinOp::Eq
                | BinOp::Ne
                | BinOp::Lt
                | BinOp::Le
                | BinOp::Gt
                | BinOp::Ge
                | BinOp::And
                | BinOp::Or => Some(Type::Bool),
                BinOp::Coalesce => match self.kieu_nut(lhs)? {
                    Type::Opt(a) => Some((*a).clone()),
                    t => Some(t),
                },
                _ => self.kieu_nut(lhs).or_else(|| self.kieu_nut(rhs)),
            },
            HExpr::Un { op, expr, .. } => match *op {
                UnOp::Not => Some(Type::Bool),
                _ => self.kieu_nut(expr),
            },
            HExpr::Try { expr, .. } => match self.kieu_nut(expr)? {
                Type::Opt(a) => Some((*a).clone()),
                Type::Result(a, _) => Some((*a).clone()),
                t => Some(t),
            },
            HExpr::Await { expr, .. } => match self.kieu_nut(expr)? {
                Type::TypeRef { name, args } if name == "Task" && args.len() == 1 => {
                    Some(args[0].clone())
                }
                _ => None,
            },
            HExpr::Spawn { callee, .. } => match self.kieu_nut(callee)? {
                Type::Fn(_, ret) => Some(Type::TypeRef {
                    name: "Task".into(),
                    args: vec![(*ret).clone()],
                }),
                _ => None,
            },
            HExpr::ChanNew { elem, .. } => Some(Type::TypeRef {
                name: "Chan".into(),
                args: vec![elem.clone()],
            }),
            HExpr::With { base, .. } => self.kieu_nut(base),
            HExpr::Interp { .. } => Some(Type::Str),
            _ => None,
        }
    }

    /// **ST-514 #223 phantom Ok/Err**: `Err(e)` để tham số `Ok` là `{error}` ảo và
    /// ngược lại — thay phía ảo bằng phía đích trước khi cổng xét `{error}` lồng,
    /// tránh bắn oan idiom `return Err("...")` / tham số `Ok(v)`.
    /// **ST-514m**: đệ quy cấu trúc song song (biểu thức, nguồn, đích) thay cho phép
    /// miễn toàn-biểu-thức: constructor chỉ thay ô ảo, ruột tự kiểm; container/record/
    /// đuôi if-match đệ quy từng phần tử/nhánh/trường; một phần tử hỏng làm hỏng cả
    /// container (vá F1 sót + lỗ C2/C3/C6 của rà soát tiền-hợp-nhất).
    pub(crate) fn bo_phantom_kieu(&self, e: &HExpr, from: &Type, to: &Type) -> Type {
        // Constructor Result: ô còn lại là ảo (thay bằng đích), ruột phải tự sạch.
        if let Some((ten, arg)) = ctor_result_arg(e) {
            return match (from, to) {
                (Type::Result(fa, fb), Type::Result(ta, tb)) => {
                    if ten == "Ok" {
                        Type::Result(
                            Box::new(self.bo_phantom_kieu(arg, fa, ta)),
                            Box::new(if matches!(fb.as_ref(), Type::Error) {
                                (**tb).clone()
                            } else {
                                (**fb).clone()
                            }),
                        )
                    } else {
                        Type::Result(
                            Box::new(if matches!(fa.as_ref(), Type::Error) {
                                (**ta).clone()
                            } else {
                                (**fa).clone()
                            }),
                            Box::new(self.bo_phantom_kieu(arg, fb, tb)),
                        )
                    }
                }
                _ => match self.kieu_nut(arg) {
                    // Nguồn chưa ở dạng Result (vd trường bản ghi ẩn danh chốt
                    // `{error}` trần): ruột sạch thì ô ảo đã xác định bởi đích.
                    Some(at) if !self.chua_error_long(&at) => to.clone(),
                    _ => from.clone(),
                },
            };
        }
        match e {
            HExpr::Var { name, .. } if name == "None" => to.clone(),
            HExpr::Opt { value: None, .. } => to.clone(),
            HExpr::Call { callee, .. } if ten_ctor_call(callee) == Some("None") => to.clone(),
            HExpr::Call { callee, args, .. } if ten_ctor_call(callee) == Some("Some") => {
                match (from, to, args.first()) {
                    (Type::Opt(fa), Type::Opt(ta), Some(a)) => {
                        Type::Opt(Box::new(self.bo_phantom_kieu(a, fa, ta)))
                    }
                    _ => from.clone(),
                }
            }
            HExpr::Opt { value: Some(v), .. } => match (from, to) {
                (Type::Opt(fa), Type::Opt(ta)) => {
                    Type::Opt(Box::new(self.bo_phantom_kieu(v, fa, ta)))
                }
                _ => from.clone(),
            },
            HExpr::List { items, .. } => match (from, to) {
                (Type::List(fa), Type::List(ta)) => {
                    let effs: Vec<Type> = items
                        .iter()
                        .map(|it| self.bo_phantom_kieu(it, fa, ta))
                        .collect();
                    Type::List(Box::new(self.gom_hieu(effs, fa)))
                }
                _ => from.clone(),
            },
            HExpr::Set { items, .. } => match (from, to) {
                (Type::Set(fa), Type::Set(ta)) => {
                    let effs: Vec<Type> = items
                        .iter()
                        .map(|it| self.bo_phantom_kieu(it, fa, ta))
                        .collect();
                    Type::Set(Box::new(self.gom_hieu(effs, fa)))
                }
                _ => from.clone(),
            },
            HExpr::Map { entries, .. } => match (from, to) {
                (Type::Map(fk, fv), Type::Map(tk, tv)) => {
                    let ks: Vec<Type> = entries
                        .iter()
                        .map(|(k, _)| self.bo_phantom_kieu(k, fk, tk))
                        .collect();
                    let vs: Vec<Type> = entries
                        .iter()
                        .map(|(_, v)| self.bo_phantom_kieu(v, fv, tv))
                        .collect();
                    Type::Map(
                        Box::new(self.gom_hieu(ks, fk)),
                        Box::new(self.gom_hieu(vs, fv)),
                    )
                }
                _ => from.clone(),
            },
            HExpr::Tuple { items, .. } => match (from, to) {
                (
                    Type::TypeRef {
                        name: fn_name,
                        args: fargs,
                    },
                    Type::TypeRef {
                        name: tn_name,
                        args: targs,
                    },
                ) if fn_name == tn_name && fn_name == "tuple" && fargs.len() == targs.len() => {
                    Type::TypeRef {
                        name: fn_name.clone(),
                        args: items
                            .iter()
                            .enumerate()
                            .map(|(idx, it)| self.bo_phantom_kieu(it, &fargs[idx], &targs[idx]))
                            .collect(),
                    }
                }
                _ => from.clone(),
            },
            HExpr::Record { fields, .. } => match (from, to) {
                (Type::Record(fid), Type::Record(tid)) => {
                    if self.record_co_error_long(fields, *fid, *tid) {
                        from.clone()
                    } else {
                        to.clone()
                    }
                }
                _ => from.clone(),
            },
            HExpr::With { base, fields, .. } => {
                let eff_base = self.bo_phantom_kieu(base, from, to);
                let dirty = self.chua_error_long(&eff_base)
                    || matches!((from, to), (Type::Record(fid), Type::Record(tid))
                        if self.record_co_error_long(fields, *fid, *tid));
                if dirty {
                    from.clone()
                } else {
                    to.clone()
                }
            }
            HExpr::If {
                then, elifs, else_, ..
            } => {
                let mut effs = vec![self.bo_phantom_than(then, from, to)];
                for (_, ss) in elifs {
                    effs.push(self.bo_phantom_than(ss, from, to));
                }
                effs.push(self.bo_phantom_than(else_, from, to));
                self.gom_nhanh(effs, from, to)
            }
            HExpr::Match { arms, .. } => {
                let effs: Vec<Type> = arms
                    .iter()
                    .map(|a| self.bo_phantom_than(&a.body, from, to))
                    .collect();
                self.gom_nhanh(effs, from, to)
            }
            // Lá không-cấu-trúc: Var hoà hợp theo đích (dư lượng ảo của điểm khai
            // báo constructor); còn lại suy được kiểu cụ thể sạch thì dùng nó
            // (Call cụ thể trong nhánh trộn), không thì giữ kiểu nguồn.
            _ => match e {
                HExpr::Var { sym: Some(sy), .. } => {
                    let eff = self.hop_theo_dich(&self.ty_of(*sy), to);
                    if !self.chua_error_long(&eff) {
                        eff
                    } else {
                        from.clone()
                    }
                }
                _ => match self.kieu_nut(e) {
                    Some(t) if !self.chua_error_long(&t) => t,
                    _ => from.clone(),
                },
            },
        }
    }
}
