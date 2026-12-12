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

    /// **ST-514n (#223)**: mọi lá `{error}` trong `t` đều là ô ảo của constructor
    /// builtin (phía còn lại của `Ok`/`Err`/`None`) mà đích có thể lấp —
    /// cấm `Result[{error},{error}]` (cả hai ô chưa suy, vd `h("s")` qua biến).
    fn ao_ctor(&self, t: &Type) -> bool {
        self.ao_rec(t, &mut Vec::new())
    }

    fn ao_rec(&self, t: &Type, seen: &mut Vec<(u8, u32)>) -> bool {
        if !self.chua_error_bat_ky(t) {
            return true;
        }
        match t {
            // `{error}` trần một mình là chưa-suy (vd kiểu trả của lambda identity),
            // không phải ô ảo; chỉ ô của Result/Opt có anh em đã biết mới là ảo.
            Type::Error | Type::Unknown => false,
            Type::Result(a, b) => {
                !(matches!(a.as_ref(), Type::Error | Type::Unknown)
                    && matches!(b.as_ref(), Type::Error | Type::Unknown))
                    && (matches!(a.as_ref(), Type::Error | Type::Unknown) || self.ao_rec(a, seen))
                    && (matches!(b.as_ref(), Type::Error | Type::Unknown) || self.ao_rec(b, seen))
            }
            Type::List(a) | Type::Set(a) | Type::Stream(a) => {
                matches!(a.as_ref(), Type::Error | Type::Unknown) || self.ao_rec(a, seen)
            }
            Type::Opt(a) => {
                matches!(a.as_ref(), Type::Error | Type::Unknown) || self.ao_rec(a, seen)
            }
            Type::Map(k, v) => {
                (matches!(k.as_ref(), Type::Error | Type::Unknown) || self.ao_rec(k, seen))
                    && (matches!(v.as_ref(), Type::Error | Type::Unknown) || self.ao_rec(v, seen))
            }
            Type::Fn(ps, r) => ps.iter().all(|a| self.ao_rec(a, seen)) && self.ao_rec(r, seen),
            Type::TypeRef { args, .. } => args.iter().all(|a| self.ao_rec(a, seen)),
            Type::Record(id) => {
                if seen.contains(&(0, id.0)) {
                    return true;
                }
                seen.push((0, id.0));
                let o_truong = self
                    .types
                    .rec(*id)
                    .is_none_or(|d| d.fields.iter().all(|f| self.ao_rec(&f.ty, seen)));
                let o_inst = self
                    .types
                    .rec_inst_of(*id)
                    .is_none_or(|(_, args)| args.iter().all(|a| self.ao_rec(a, seen)));
                o_truong && o_inst
            }
            Type::Enum(id) => {
                if seen.contains(&(1, id.0)) {
                    return true;
                }
                seen.push((1, id.0));
                self.types.enum_def(*id).is_none_or(|d| {
                    d.variants
                        .iter()
                        .all(|v| v.fields.iter().all(|f| self.ao_rec(&f.ty, seen)))
                })
            }
            _ => true,
        }
    }

    /// **ST-517 #248 lát B**: `Unknown` (chưa suy) ở BẤT KỲ độ sâu nào;
    /// khác `chua_error_bat_ky` ở chỗ KHÔNG đếm `{error}` (đường phục hồi lỗi thật).
    pub(crate) fn chua_unknown_bat_ky(&self, t: &Type) -> bool {
        self.chua_unknown_rec(t, &mut Vec::new())
    }

    fn chua_unknown_rec(&self, t: &Type, seen: &mut Vec<(u8, u32)>) -> bool {
        match t {
            Type::Unknown => true,
            Type::Error => false,
            Type::List(a) | Type::Set(a) | Type::Stream(a) | Type::Opt(a) => {
                self.chua_unknown_rec(a, seen)
            }
            Type::Map(k, v) | Type::Result(k, v) => {
                self.chua_unknown_rec(k, seen) || self.chua_unknown_rec(v, seen)
            }
            Type::Fn(ps, r) => {
                ps.iter().any(|a| self.chua_unknown_rec(a, seen)) || self.chua_unknown_rec(r, seen)
            }
            Type::TypeRef { args, .. } => args.iter().any(|a| self.chua_unknown_rec(a, seen)),
            Type::Record(id) => {
                if seen.contains(&(0, id.0)) {
                    return false;
                }
                seen.push((0, id.0));
                let o_truong = self
                    .types
                    .rec(*id)
                    .is_some_and(|d| d.fields.iter().any(|f| self.chua_unknown_rec(&f.ty, seen)));
                let o_inst = self
                    .types
                    .rec_inst_of(*id)
                    .is_some_and(|(_, args)| args.iter().any(|a| self.chua_unknown_rec(a, seen)));
                o_truong || o_inst
            }
            Type::Enum(id) => {
                if seen.contains(&(1, id.0)) {
                    return false;
                }
                seen.push((1, id.0));
                self.types.enum_def(*id).is_some_and(|d| {
                    d.variants
                        .iter()
                        .any(|v| v.fields.iter().any(|f| self.chua_unknown_rec(&f.ty, seen)))
                })
            }
            _ => false,
        }
    }

    /// `Unknown` LỒNG (độ sâu ≥ 1); trần `Unknown` do `matches!` ở cổng lo.
    pub(crate) fn chua_unknown_long(&self, t: &Type) -> bool {
        !matches!(t, Type::Unknown) && self.chua_unknown_bat_ky(t)
    }

    /// Hoà hợp theo đích (ST-514m): thay mọi lá `{error}` trong `from` bằng cây
    /// đích tương ứng — dùng cho lá `Var` mà kiểu môi trường mang dư lượng ảo
    /// của suy-diễn constructor builtin tại điểm khai báo (vd `let r = Err("e")`).
    fn hop_theo_dich(&self, from: &Type, to: &Type) -> Type {
        match (from, to) {
            (Type::Error, _) | (Type::Unknown, _) => to.clone(),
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

    /// Kiểu sentinel mang cờ bẩn cho cổng kiểu-cuối (ST-514n): khi trường bản ghi
    /// bẩn nhưng kiểu khai báo sạch (vd `with` trên bản ghi có tên), trả `from`
    /// sạch sẽ làm mất dấu bẩn — dùng `Ten[{error}]` để cổng nhận thấy được.
    fn kieu_ban_ghi_ban(&self, tid: vis_hir::ty::RecId, from: &Type) -> Type {
        if self.chua_error_long(from) {
            return from.clone();
        }
        let ten = self
            .types
            .rec(tid)
            .and_then(|d| d.name.clone())
            .unwrap_or_else(|| "ban_ghi".into());
        Type::TypeRef {
            name: ten,
            args: vec![Type::Error],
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
                (Some(f), Some(t))
                    if matches!(fe, HExpr::Record { .. } | HExpr::With { .. })
                        || matches!(fe, HExpr::List { items, .. } if !items.is_empty())
                        || matches!(fe, HExpr::Set { items, .. } if !items.is_empty())
                        || matches!(fe, HExpr::Map { entries, .. } if !entries.is_empty())
                        || matches!(fe, HExpr::Tuple { .. }) =>
                {
                    // Literal cấu trúc lồng (record/`with`/container): đệ quy phantom
                    // vào trong (ST-514n + ST-515 #243 — container rỗng rơi nhánh
                    // chung để giữ cứu hộ container rỗng cạnh anh-em sạch):
                    // kiểu nút của cả literal bị lower chốt {error} ở trường trong
                    // (await) hoặc sạch theo base (`with`) đều che trường con.
                    self.chua_error_bat_ky(&self.bo_phantom_kieu(fe, &f, &t))
                }
                (Some(f), Some(t)) => {
                    // Kiểu THẬT của biểu thức trường quyết định (ST-514n): trường
                    // `With` dùng cặp (f,t) khai báo sẽ che lá bẩn — `h("s")` có
                    // kiểu thật `Result[{error},{error}]` (không phải ô ảo) ⇒ bẩn.
                    // Không suy được kiểu nút thì quay về phantom theo (f,t); kiểu
                    // trường ẩn danh chốt `{error}` trần được cứu bởi kiểu nút sạch
                    // (vd `Some([1.0])`).
                    match self.kieu_nut(fe) {
                        Some(Type::Error) | Some(Type::Unknown) => {
                            // Kiểu nút trần `{error}` (vd biến cục bộ env chưa kịp đặt):
                            // rơi về phantom theo (f,t) nhất quán với lá thông thường.
                            self.chua_error_bat_ky(&self.bo_phantom_kieu(fe, &f, &t))
                        }
                        Some(at) => {
                            self.chua_error_bat_ky(&at)
                                && !(self.ao_ctor(&at)
                                    && !self.chua_error_long(&self.hop_theo_dich(&at, &t)))
                        }
                        None => self.chua_error_bat_ky(&self.bo_phantom_kieu(fe, &f, &t)),
                    }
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
            HExpr::Var { name, sym, .. } if name == "None" => {
                Some(Type::Opt(Box::new(Type::Unknown)))
            }
            HExpr::Var { sym, .. } => sym.map(|s| self.ty_of(s)),
            HExpr::List { elem, .. } => Some(Type::List(Box::new(elem.clone()))),
            HExpr::Set { elem, .. } => Some(Type::Set(Box::new(elem.clone()))),
            HExpr::Map { key, value, .. } => {
                Some(Type::Map(Box::new(key.clone()), Box::new(value.clone())))
            }
            HExpr::Opt { value: None, .. } => Some(Type::Opt(Box::new(Type::Unknown))),
            HExpr::Opt {
                value: Some(v), ty, ..
            } => match self.kieu_nut(v) {
                Some(at) => Some(Type::Opt(Box::new(at))),
                None => Some(ty.clone()),
            },
            HExpr::Record { ty, .. }
            | HExpr::EnumLit { ty, .. }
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
                    .map(|t| Type::Result(Box::new(t), Box::new(Type::Unknown))),
                Some("Err") => args
                    .first()
                    .and_then(|a| self.kieu_nut(a))
                    .map(|t| Type::Result(Box::new(Type::Unknown), Box::new(t))),
                Some("Some") => args
                    .first()
                    .and_then(|a| self.kieu_nut(a))
                    .map(|t| Type::Opt(Box::new(t))),
                Some("None") => Some(Type::Opt(Box::new(Type::Unknown))),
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
            HExpr::Bin { op, lhs, rhs, .. } => {
                // **ST-530b (#251)**: chỉ trả kiểu khi **cả hai vế** suy được và
                // không chứa `Unknown`; ngược lại `None` để cổng dùng kiểu nút thật
                // (`Unknown`) thay vì cứu vế còn lại thành kiểu sạch.
                let l = self.kieu_nut(lhs);
                let r = self.kieu_nut(rhs);
                let sach = |t: &Option<Type>| {
                    t.as_ref()
                        .is_some_and(|t| !matches!(t, Type::Unknown) && !self.chua_unknown_long(t))
                };
                match *op {
                    BinOp::Eq
                    | BinOp::Ne
                    | BinOp::Lt
                    | BinOp::Le
                    | BinOp::Gt
                    | BinOp::Ge
                    | BinOp::And
                    | BinOp::Or => {
                        if sach(&l) && sach(&r) {
                            Some(Type::Bool)
                        } else {
                            None
                        }
                    }
                    BinOp::Coalesce => match self.kieu_nut(lhs)? {
                        Type::Opt(a) => Some((*a).clone()),
                        t => Some(t),
                    },
                    _ => match (l, r) {
                        (Some(a), Some(b)) if sach(&Some(a.clone())) && sach(&Some(b.clone())) => {
                            Some(a)
                        }
                        _ => None,
                    },
                }
            }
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
                Type::TypeRef { name, args }
                    if (name == "Task" || name == "task") && args.len() == 1 =>
                {
                    Some(args[0].clone())
                }
                t => Some(t), // lời gọi async fn: env mang thẳng kiểu trả, không bọc Task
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
                            Box::new(if matches!(fb.as_ref(), Type::Error | Type::Unknown) {
                                (**tb).clone()
                            } else {
                                (**fb).clone()
                            }),
                        )
                    } else {
                        Type::Result(
                            Box::new(if matches!(fa.as_ref(), Type::Error | Type::Unknown) {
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
                        self.kieu_ban_ghi_ban(*tid, from)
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
                    match to {
                        Type::Record(tid) => self.kieu_ban_ghi_ban(*tid, from),
                        _ => from.clone(),
                    }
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
            // Lá không-cấu-trúc: kiểu nút thật (Var qua env, Call qua chữ ký...)
            // chỉ được hoà-hợp theo đích khi mọi `{error}` là ô ảo constructor
            // (`ao_ctor`, ST-514n) — `h("s")` qua biến vẫn bị chối như gọi trực tiếp.
            // Kiểu nút trần/không suy được (vd env đã khôi phục snapshot sau
            // `than_value`) thì xét chính ô nguồn `from`.
            _ => {
                let cand = match self.kieu_nut(e) {
                    Some(Type::Error) | Some(Type::Unknown) | None => from.clone(),
                    Some(at) => at,
                };
                // **ST-517 #248 lát B**: `Call` không-phải-ctor mà `cand` còn `Unknown`
                // thì KHÔNG hoà theo đích (giữ dấu bẩn cho cổng); lá `Var` giữ cứu hộ
                // phantom-ctor (`Err("e")` qua biến).
                if matches!(e, HExpr::Call { .. }) && self.chua_unknown_bat_ky(&cand) {
                    return from.clone();
                }
                if self.ao_ctor(&cand) {
                    let eff = self.hop_theo_dich(&cand, to);
                    if !self.chua_error_long(&eff) {
                        eff
                    } else {
                        from.clone()
                    }
                } else {
                    from.clone()
                }
            }
        }
    }
}
