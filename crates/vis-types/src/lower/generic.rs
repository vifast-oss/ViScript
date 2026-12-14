// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Instantiation thật** cho `type T[..]` / `enum E[..]` (ST-35) — tách khỏi `lower.rs` cho luật R1.
//!
//! Ý tưởng: mỗi **tổ hợp** đối số kiểu (`Hop[int]`, `Hop[str]`) là **một** `RecId`/`EnumId` riêng, sao
//! từ **template** (trường còn ký hiệu `T`) với `T` đã thay ⇒ mọi so sánh/kiểm trường có sẵn **tự** cho
//! `Hop[int] ≠ Hop[str]`. Payload lúc chạy **không** đổi (xoá kiểu) ⇒ `codegen`/`VBC1` không đụng.

use vis_syntax::{Node, NodeKind};

use super::Lowerer;
use vis_hir::ty::{EnumId, RecId, Type};

/// Thay `TypeRef{T}` bằng kiểu cụ thể (bản sao cục bộ của `tyck::thay_gen`, không phụ thuộc tyck).
pub(crate) fn thay(ty: &Type, bang: &[(String, Type)]) -> Type {
    match ty {
        Type::TypeRef { name, args } if args.is_empty() => bang
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
            .unwrap_or(Type::Error),
        Type::TypeRef { name, args } => Type::TypeRef {
            name: name.clone(),
            args: args.iter().map(|a| thay(a, bang)).collect(),
        },
        Type::List(t) => Type::List(Box::new(thay(t, bang))),
        Type::Set(t) => Type::Set(Box::new(thay(t, bang))),
        Type::Stream(t) => Type::Stream(Box::new(thay(t, bang))),
        Type::DynTrait(n) => Type::DynTrait(n.clone()),
        Type::Map(k, v) => Type::Map(Box::new(thay(k, bang)), Box::new(thay(v, bang))),
        Type::Opt(t) => Type::Opt(Box::new(thay(t, bang))),
        Type::Result(a, b) => Type::Result(Box::new(thay(a, bang)), Box::new(thay(b, bang))),
        Type::Fn(ps, r) => Type::Fn(
            ps.iter().map(|p| thay(p, bang)).collect::<Vec<_>>().into(),
            Box::new(thay(r, bang)),
        ),
        other => other.clone(),
    }
}

impl<'a> Lowerer<'a> {
    /// Dựng **template** trường của `type T[..]` (kiểu còn `TypeRef{"T"}`).
    pub(crate) fn dung_template_rec(&mut self, node: &Node, name: &str) {
        let luu = self.sym_generic;
        self.sym_generic = true;
        let tys: Vec<Type> = node
            .children()
            .filter(|n| n.kind == NodeKind::TypeField)
            .filter_map(|f| f.child(NodeKind::Type))
            .map(|t| self.resolve_type(t))
            .collect();
        self.sym_generic = luu;
        let params = self.generic_scope.clone();
        self.dung_template_rec_tu(name, params, tys);
    }

    /// **VD-265** — ghi template record đã **giải sẵn** (pre-pass và [`Self::dung_template_rec`]
    /// dùng chung). Bỏ qua nếu template cùng tên đã có (pre-pass chạy trước lượt hạ item).
    pub(crate) fn dung_template_rec_tu(&mut self, name: &str, params: Vec<String>, tys: Vec<Type>) {
        if tys.is_empty() || self.rec_tmpl.iter().any(|(n, _, _)| n == name) {
            return;
        }
        // Vị trí tham số kiểu của từng trường (ST-35) — tyck dùng để hợp nhất `Hop[T]` khi
        // chưa có bản instantiation nào được dựng.
        let pos: Vec<Option<usize>> = tys
            .iter()
            .map(|t| match t {
                Type::TypeRef { name: n, args: a } if a.is_empty() => {
                    params.iter().position(|p| p == n)
                }
                _ => None,
            })
            .collect();
        if let Some((_, id)) = self.rec_names.iter().find(|(n, _)| n == name) {
            self.tbl.set_rec_pos(*id, pos);
        }
        // **VD-270**: giữ template trong bảng chung để module khác (`main.vis`) instantiation
        // `Hop[int]` được — nếu chỉ giữ cục bộ, `Hop[int]` ở tệp khác rơi về `Record` gốc và
        // `T` không buộc được (chỉ dispatch chạy, kiểu tĩnh mất).
        if !self.symbols.rec_tmpl.iter().any(|(n, _, _)| n == name) {
            self.symbols
                .rec_tmpl
                .push((name.to_string(), params.clone(), tys.clone()));
        }
        self.rec_tmpl.push((name.to_string(), params, tys));
    }

    /// Dựng **template** biến thể của `enum E[..]`.
    pub(crate) fn dung_template_enum(&mut self, node: &Node, name: &str) {
        let luu = self.sym_generic;
        self.sym_generic = true;
        let mut vs: Vec<(String, Vec<Type>)> = Vec::new();
        for v in node.children().filter(|n| n.kind == NodeKind::Variant) {
            let Some(vn) = self.decl_name(v) else {
                continue;
            };
            let tys: Vec<Type> = v
                .children()
                .filter(|n| n.kind == NodeKind::VariantField)
                .filter_map(|f| f.child(NodeKind::Type))
                .map(|t| self.resolve_type(t))
                .collect();
            vs.push((vn, tys));
        }
        self.sym_generic = luu;
        let params = self.generic_scope.clone();
        self.dung_template_enum_tu(name, params, vs);
    }

    /// **VD-265** — ghi template enum đã **giải sẵn** (pre-pass và [`Self::dung_template_enum`]
    /// dùng chung). Bỏ qua nếu template cùng tên đã có.
    pub(crate) fn dung_template_enum_tu(
        &mut self,
        name: &str,
        params: Vec<String>,
        vs: Vec<(String, Vec<Type>)>,
    ) {
        if vs.is_empty() || self.enum_tmpl.iter().any(|(n, _, _)| n == name) {
            return;
        }
        let pos: Vec<Vec<Option<usize>>> = vs
            .iter()
            .map(|(_, tys)| {
                tys.iter()
                    .map(|t| match t {
                        Type::TypeRef { name: n, args: a } if a.is_empty() => {
                            params.iter().position(|p| p == n)
                        }
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        if let Some((_, id)) = self.enum_names.iter().find(|(n, _)| n == name) {
            self.tbl.set_enum_pos(*id, pos);
        }
        // **VD-270**: template enum dùng chung như template record (xem `dung_template_rec_tu`).
        if !self.symbols.enum_tmpl.iter().any(|(n, _, _)| n == name) {
            self.symbols
                .enum_tmpl
                .push((name.to_string(), params.clone(), vs.clone()));
        }
        self.enum_tmpl.push((name.to_string(), params, vs));
    }

    /// `Hop[int]` ⇒ `RecId` **riêng** (intern theo tổ hợp); `None` nếu chưa có template.
    pub(crate) fn inst_rec(&mut self, name: &str, base: RecId, args: Vec<Type>) -> Option<RecId> {
        if let Some(((_, _), id)) = self
            .inst_cache
            .iter()
            .find(|((n, a), _)| n == name && *a == args)
        {
            return Some(RecId(*id));
        }
        let (params, tmpl) = self
            .rec_tmpl
            .iter()
            .find(|(n, _, _)| n == name)
            .cloned()
            .or_else(|| {
                self.symbols
                    .rec_tmpl
                    .iter()
                    .find(|(n, _, _)| n == name)
                    .cloned()
            })
            .map(|(_, p, v)| (p, v))?;
        // **VD-270**: tái dùng instantiation đã dựng ở module khác (id ổn định toàn chương trình).
        // **ST-868**: khoá theo cả `base` id để hai kiểu cùng tên ở hai module không dùng chung.
        if let Some(id) = self.tbl.find_rec_inst_of(base, name, &args) {
            self.inst_cache.push(((name.to_string(), args), id.0));
            return Some(id);
        }
        let bang: Vec<(String, Type)> = params.into_iter().zip(args.clone()).collect();
        let base_def = self.tbl.rec(base)?.clone();
        if base_def.fields.len() != tmpl.len() {
            return None;
        }
        let mut def = base_def;
        for (f, t) in def.fields.iter_mut().zip(tmpl.iter()) {
            f.ty = thay(t, &bang);
        }
        def.name = Some(name.to_string());
        def.anonymous = false;
        let id = self
            .tbl
            .push_rec_inst(base, name.to_string(), args.clone(), def);
        self.inst_cache
            .push(((name.to_string(), args.clone()), id.0));
        // **ST-871**: chuẩn hoá trường sau khi thay tham số — `Node[T]?` thành
        // `Node[int]?` phải quy về đúng instantiation `Type::Record(id)` (có placeholder
        // trong `tbl`/`inst_cache` nên tự tham chiếu không đệ quy vô hạn).
        let norm: Vec<Type> = self
            .tbl
            .rec(id)
            .map(|r| r.fields.iter().map(|f| f.ty.clone()).collect::<Vec<Type>>())
            .unwrap_or_default()
            .iter()
            .map(|t| self.chuan_hoa_inst_ty(t))
            .collect();
        if let Some(r) = self.tbl.rec_mut(id) {
            for (f, t) in r.fields.iter_mut().zip(norm) {
                f.ty = t;
            }
        }
        self.sinh_derive_inst(true, id.0);
        Some(id)
    }

    /// **ST-871** — biến `TypeRef{"Node", [int]}` (sau `thay`) thành `Type::Record/Enum`
    /// instantiation thật; đệ quy qua container/hàm. Giữ `TypeRef` nếu còn ký hiệu hoặc
    /// chưa có template.
    fn chuan_hoa_inst_ty(&mut self, ty: &Type) -> Type {
        match ty {
            Type::TypeRef { name, args } if !args.is_empty() => {
                let args: Vec<Type> = args.iter().map(|a| self.chuan_hoa_inst_ty(a)).collect();
                let co_ky_hieu = args.iter().any(|a| {
                    matches!(a, Type::TypeRef { args, .. } if args.is_empty())
                        || a.is_error_or_unknown()
                });
                if !co_ky_hieu {
                    if let Some((_, base)) = self.rec_names.iter().find(|(n, _)| n == name).cloned()
                    {
                        if let Some(id) = self.inst_rec(name, base, args.clone()) {
                            return Type::Record(id);
                        }
                    } else if let Some((_, base)) =
                        self.enum_names.iter().find(|(n, _)| n == name).cloned()
                    {
                        if let Some(id) = self.inst_enum(name, base, args.clone()) {
                            return Type::Enum(id);
                        }
                    }
                }
                Type::TypeRef {
                    name: name.clone(),
                    args,
                }
            }
            Type::List(t) => Type::List(Box::new(self.chuan_hoa_inst_ty(t))),
            Type::Set(t) => Type::Set(Box::new(self.chuan_hoa_inst_ty(t))),
            Type::Stream(t) => Type::Stream(Box::new(self.chuan_hoa_inst_ty(t))),
            Type::Opt(t) => Type::Opt(Box::new(self.chuan_hoa_inst_ty(t))),
            Type::Map(a, b) => Type::Map(
                Box::new(self.chuan_hoa_inst_ty(a)),
                Box::new(self.chuan_hoa_inst_ty(b)),
            ),
            Type::Result(a, b) => Type::Result(
                Box::new(self.chuan_hoa_inst_ty(a)),
                Box::new(self.chuan_hoa_inst_ty(b)),
            ),
            Type::Fn(ps, r) => Type::Fn(
                ps.iter()
                    .map(|p| self.chuan_hoa_inst_ty(p))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                Box::new(self.chuan_hoa_inst_ty(r)),
            ),
            other => other.clone(),
        }
    }

    /// `Or[int, str]` ⇒ `EnumId` **riêng** (intern theo tổ hợp).
    pub(crate) fn inst_enum(
        &mut self,
        name: &str,
        base: EnumId,
        args: Vec<Type>,
    ) -> Option<EnumId> {
        if let Some(((_, _), id)) = self
            .inst_cache
            .iter()
            .find(|((n, a), _)| n == name && *a == args)
        {
            return Some(EnumId(*id));
        }
        let (params, vs) = self
            .enum_tmpl
            .iter()
            .find(|(n, _, _)| n == name)
            .cloned()
            .or_else(|| {
                self.symbols
                    .enum_tmpl
                    .iter()
                    .find(|(n, _, _)| n == name)
                    .cloned()
            })
            .map(|(_, p, v)| (p, v))?;
        // **VD-270**: tái dùng instantiation đã dựng ở module khác (id ổn định toàn chương trình).
        // **ST-868**: khoá theo cả `base` id để hai kiểu cùng tên ở hai module không dùng chung.
        if let Some(id) = self.tbl.find_enum_inst_of(base, name, &args) {
            self.inst_cache.push(((name.to_string(), args), id.0));
            return Some(id);
        }
        let bang: Vec<(String, Type)> = params.into_iter().zip(args.clone()).collect();
        let mut base_def = self.tbl.enum_def(base)?.clone();
        for (v, tys) in vs.iter() {
            if let Some(dv) = base_def.variants.iter_mut().find(|d| &d.name == v) {
                for (f, t) in dv.fields.iter_mut().zip(tys.iter()) {
                    f.ty = thay(t, &bang);
                }
            }
        }
        let id = self
            .tbl
            .push_enum_inst(base, name.to_string(), args.clone(), base_def);
        self.inst_cache
            .push(((name.to_string(), args.clone()), id.0));
        // **ST-871**: chuẩn hoá biến thể sau khi thay tham số (cùng lý do như `inst_rec`).
        let norm: Vec<Vec<Type>> = self
            .tbl
            .enum_def(id)
            .map(|e| {
                e.variants
                    .iter()
                    .map(|v| v.fields.iter().map(|f| f.ty.clone()).collect())
                    .collect()
            })
            .unwrap_or_default();
        let norm: Vec<Vec<Type>> = norm
            .iter()
            .map(|fs| fs.iter().map(|t| self.chuan_hoa_inst_ty(t)).collect())
            .collect();
        if let Some(e) = self.tbl.enum_mut(id) {
            for (v, fs) in e.variants.iter_mut().zip(norm) {
                for (f, t) in v.fields.iter_mut().zip(fs) {
                    f.ty = t;
                }
            }
        }
        self.sinh_derive_inst(false, id.0);
        Some(id)
    }
}
