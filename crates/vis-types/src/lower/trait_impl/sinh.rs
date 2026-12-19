// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318c** — sinh HIR cho `derives Eq/Show` (nguyên văn từ `lower/trait_impl.rs`; 0 đổi
//! hành vi). `derives Json` nằm ở `json.rs`.

use super::super::{BanDoKieu, DeriveGen, FnKind, FrameKind, SymKind};
use super::*;
use vis_diag::NAME_CODES;
use vis_hir::hir::{BinOp, HFn, HImpl, HItem, HParam, HStmt, InterpPart};
use vis_hir::ty::{EnumId, RecId};
use vis_syntax::NodeKind;

// ---------------------------------------------------------------------------
// ST-57 (VD-93/VD-98 (3)) — `derives` **sinh HIR** ở lượt 1c
// ---------------------------------------------------------------------------

impl<'a> Lowerer<'a> {
    /// Lượt **1c** — sinh `impl` **thật** cho `derives Show`/`Eq` của mọi `type`/`enum` trong tệp.
    ///
    /// Chạy **sau** 1b và **trước** mọi lượt hạ thân ⇒ `p.show()` ở câu **trước** khai báo vẫn phân
    /// giải được (chỉ số sym + bảng `impls` đã có). Item sinh ra **nối cuối** `items` (interp/VM
    /// đăng ký hàm `impl` theo `sym` — không phân biệt sinh hay viết tay).
    pub(crate) fn sinh_derives(&mut self) {
        let bd = self.dung_ban_do_kieu();
        self.ban_do_derive = Some(bd.clone());
        let mut ra: Vec<HItem> = Vec::new();
        let nodes: Vec<Node> = self.cst.root.children().cloned().collect();
        for child in &nodes {
            match child.kind {
                NodeKind::TypeDecl => self.sinh_derive_rec(child, &mut ra, &bd),
                NodeKind::EnumDecl => self.sinh_derive_enum(child, &mut ra, &bd),
                _ => {}
            }
        }
        self.derived.extend(ra);
        self.sinh_derives_json();
    }

    /// Lắp wrapper cho phương thức mặc định mà `impl` chưa ghi đè: bản sao thân
    /// mặc định (đã hạ với `self: dyn Trait`) thành phương thức `impl` tổng hợp
    /// cho từng kiểu, đăng ký sym từ lượt 1d. Gọi ở cuối lượt hạ, trước khi nối
    /// `derived` vào `items` — mọi đường dispatch (tĩnh/interp/VM) thấy nó như
    /// một phương thức impl bình thường.
    pub(crate) fn sinh_wrapper_mac_dinh(&mut self) {
        let pending = std::mem::take(&mut self.cho_wrapper);
        let mut nhom: Vec<((Type, String, vis_syntax::Span), Vec<HFn>)> = Vec::new();
        for (ty, tn, mn, sym, span) in pending {
            let Some(mut f) = self
                .trait_defaults
                .get(&(tn.clone(), mn.clone()))
                .cloned()
                .or_else(|| {
                    self.traits_ngoai
                        .iter()
                        .find(|t| t.name == tn)
                        .and_then(|t| t.bodies.iter().find(|b| b.name == mn).cloned())
                })
            else {
                continue;
            };
            f.sym = sym;
            self.fn_params.insert(
                sym,
                f.params
                    .iter()
                    .map(|p| (p.name.clone(), p.ty.clone()))
                    .collect(),
            );
            self.fn_ret.insert(sym, f.ret.clone());
            match nhom
                .iter_mut()
                .find(|((ty2, tn2, _), _)| ty2 == &ty && tn2 == &tn)
            {
                Some((_, ms)) => ms.push(f),
                None => nhom.push(((ty, tn, span), vec![f])),
            }
        }
        for ((ty, _, span), methods) in nhom {
            self.derived.push(HItem::Impl(HImpl {
                trait_name: None,
                ty,
                span,
                methods,
            }));
        }
    }

    fn sinh_derive_rec(&mut self, node: &Node, ra: &mut Vec<HItem>, bd: &BanDoKieu) {
        let Some(name) = self.decl_name(node) else {
            return;
        };
        let derives = self.derives_of(node);
        if derives.is_empty() {
            return;
        }
        let Some((_, id)) = self.rec_names.iter().find(|(n, _)| *n == name).cloned() else {
            return;
        };
        let generics = self.generics_of(node);
        if !generics.is_empty() {
            let luu_gen = std::mem::replace(&mut self.generic_scope, generics.clone());
            let luu_sym = std::mem::replace(&mut self.sym_generic, true);
            let truong: Vec<(String, Type)> = node
                .children()
                .filter(|n| n.kind == NodeKind::TypeField)
                .filter_map(|f| {
                    Some((
                        self.decl_name(f)?,
                        f.child(NodeKind::Type)
                            .map(|t| self.resolve_type(t))
                            .unwrap_or(Type::Error),
                    ))
                })
                .collect();
            self.sym_generic = luu_sym;
            self.generic_scope = luu_gen;
            self.derive_gen.push(DeriveGen {
                name: name.clone(),
                derives: derives.clone(),
                rec_base: Some(id),
                enum_base: None,
                span: node.span,
            });
            let ty = kieu_generic_tmpl(&name, &generics);
            let mut methods: Vec<HFn> = Vec::new();
            let mut sinh_show = false;
            let mut sinh_eq = false;
            let mut sinh_ord = false;
            let mut sinh_hash = false;
            let mut sinh_default = false;
            if derives.iter().any(|d| d == "Show") {
                if let Some(mut f) = self.sinh_show(ty.clone(), &name, &truong, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_show = true;
                }
            }
            if derives.iter().any(|d| d == "Eq") && !co_truong_khong_eq(&truong, self.tbl) {
                if let Some(mut f) = self.sinh_eq(ty.clone(), &name, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_eq = true;
                }
            }
            let so_ok = truong.iter().all(|(_, t)| self.so_duoc_type_cst(t, bd));
            if so_ok && derives.iter().any(|d| d == "Ord") {
                let seeds: Vec<Type> = truong.iter().map(|(_, t)| t.clone()).collect();
                let desc = self.desc_enum_cst(&seeds, bd);
                if let Some(mut f) = self.sinh_cmp(ty.clone(), &name, &desc, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_ord = true;
                }
            }
            if so_ok && derives.iter().any(|d| d == "Hash") {
                if let Some(mut f) = self.sinh_hash(ty.clone(), &name, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_hash = true;
                }
            }
            // Generic `Default` chỉ sinh theo từng instantiation concrete (`sinh_derive_inst`)
            // vì giá trị mặc định của `T` chưa biết ở template.
            if derives.iter().any(|d| d == "Default") {
                sinh_default = true;
            }
            if sinh_show {
                self.impl_pairs
                    .push((ty.clone(), "Show".to_string(), node.span));
            }
            if sinh_eq {
                self.impl_pairs
                    .push((ty.clone(), "Eq".to_string(), node.span));
            }
            if sinh_ord {
                self.impl_pairs
                    .push((ty.clone(), "Ord".to_string(), node.span));
            }
            if sinh_hash {
                self.impl_pairs
                    .push((ty.clone(), "Hash".to_string(), node.span));
            }
            if sinh_default {
                self.impl_pairs
                    .push((ty.clone(), "Default".to_string(), node.span));
            }
            if !methods.is_empty() {
                ra.push(HItem::Impl(HImpl {
                    trait_name: None,
                    ty,
                    span: node.span,
                    methods,
                }));
            }
            return;
        }
        let truong: Vec<(String, Type)> = node
            .children()
            .filter(|n| n.kind == NodeKind::TypeField)
            .filter_map(|f| {
                Some((
                    self.decl_name(f)?,
                    f.child(NodeKind::Type)
                        .map(|t| self.resolve_type(t))
                        .unwrap_or(Type::Error),
                ))
            })
            .collect();
        self.sinh_derive(
            DeriveNguon {
                node,
                ty: Type::Record(id),
                ten: name,
                derives,
                truong,
                la_enum: false,
            },
            ra,
            bd,
        );
    }

    fn sinh_derive_enum(&mut self, node: &Node, ra: &mut Vec<HItem>, bd: &BanDoKieu) {
        let Some(name) = self.decl_name(node) else {
            return;
        };
        let derives = self.derives_of(node);
        if derives.is_empty() {
            return;
        }
        let Some((_, id)) = self.enum_names.iter().find(|(n, _)| *n == name).cloned() else {
            return;
        };
        let generics = self.generics_of(node);
        if !generics.is_empty() {
            let luu_gen = std::mem::replace(&mut self.generic_scope, generics.clone());
            let luu_sym = std::mem::replace(&mut self.sym_generic, true);
            let mut vtys: Vec<Type> = Vec::new();
            for v in node.children().filter(|n| n.kind == NodeKind::Variant) {
                for f in v.children().filter(|n| n.kind == NodeKind::VariantField) {
                    if let Some(t) = f.child(NodeKind::Type) {
                        vtys.push(self.resolve_type(t));
                    }
                }
            }
            self.sym_generic = luu_sym;
            self.generic_scope = luu_gen;
            self.derive_gen.push(DeriveGen {
                name: name.clone(),
                derives: derives.clone(),
                rec_base: None,
                enum_base: Some(id),
                span: node.span,
            });
            let ty = kieu_generic_tmpl(&name, &generics);
            let mut methods: Vec<HFn> = Vec::new();
            let mut sinh_show = false;
            let mut sinh_eq = false;
            let mut sinh_ord = false;
            let mut sinh_hash = false;
            let mut sinh_default = false;
            if derives.iter().any(|d| d == "Show") {
                if let Some(mut f) = self.sinh_show_enum(ty.clone(), &name, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_show = true;
                }
            }
            if derives.iter().any(|d| d == "Eq")
                && !vtys
                    .iter()
                    .any(|t| co_float_sau(t, self.tbl, &mut Vec::new()))
            {
                if let Some(mut f) = self.sinh_eq(ty.clone(), &name, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_eq = true;
                }
            }
            let so_ok = vtys.iter().all(|t| self.so_duoc_type_cst(t, bd))
                && self
                    .enum_info_bd(EnumId(id.0), bd)
                    .map(|(_, vs)| {
                        vs.iter()
                            .all(|(_, fs)| fs.iter().all(|(_, ft)| self.so_duoc_type_cst(ft, bd)))
                    })
                    .unwrap_or(true);
            if so_ok && derives.iter().any(|d| d == "Ord") {
                let mut seeds: Vec<Type> = vec![Type::Enum(id)];
                seeds.extend(vtys.iter().cloned());
                let desc = self.desc_enum_cst(&seeds, bd);
                if let Some(mut f) = self.sinh_cmp(ty.clone(), &name, &desc, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_ord = true;
                }
            }
            if so_ok && derives.iter().any(|d| d == "Hash") {
                if let Some(mut f) = self.sinh_hash(ty.clone(), &name, node.span) {
                    f.generics = generics.clone();
                    methods.push(f);
                    sinh_hash = true;
                }
            }
            if derives.iter().any(|d| d == "Default") {
                sinh_default = true;
            }
            if sinh_show {
                self.impl_pairs
                    .push((ty.clone(), "Show".to_string(), node.span));
            }
            if sinh_eq {
                self.impl_pairs
                    .push((ty.clone(), "Eq".to_string(), node.span));
            }
            if sinh_ord {
                self.impl_pairs
                    .push((ty.clone(), "Ord".to_string(), node.span));
            }
            if sinh_hash {
                self.impl_pairs
                    .push((ty.clone(), "Hash".to_string(), node.span));
            }
            if sinh_default {
                self.impl_pairs
                    .push((ty.clone(), "Default".to_string(), node.span));
            }
            if !methods.is_empty() {
                ra.push(HItem::Impl(HImpl {
                    trait_name: None,
                    ty,
                    span: node.span,
                    methods,
                }));
            }
            return;
        }
        // `enum show` **cắt** (nợ, VD-98 (3)); `enum eq` dùng `==` sẵn có.
        // Lượt 1c chạy **trước** `lower_enum` ⇒ `TypeTable` chưa có biến thể; đọc CST.
        self.sinh_derive(
            DeriveNguon {
                node,
                ty: Type::Enum(id),
                ten: name,
                derives,
                truong: Vec::new(),
                la_enum: true,
            },
            ra,
            bd,
        );
    }

    /// **ST-871** — sinh `Json` concrete cho một instantiation generic (gọi từ `inst_rec`/`inst_enum`).
    pub(crate) fn sinh_derive_inst(&mut self, la_rec: bool, id: u32) {
        let key = (u8::from(!la_rec), id);
        if self.derive_inst_done.contains(&key) {
            return;
        }
        let meta = if la_rec {
            let base = self.tbl.rec_base_id(RecId(id));
            self.derive_gen
                .iter()
                .find(|g| g.rec_base == Some(base))
                .cloned()
        } else {
            let base = self.tbl.enum_base_id(EnumId(id));
            self.derive_gen
                .iter()
                .find(|g| g.enum_base == Some(base))
                .cloned()
        };
        let Some(meta) = meta else {
            return;
        };
        self.derive_inst_done.push(key);
        let ty = if la_rec {
            Type::Record(RecId(id))
        } else {
            Type::Enum(EnumId(id))
        };
        let bd = self.ban_do_hien_tai();
        let mut co_eq_loi = false;
        if meta.derives.iter().any(|d| d == "Eq") {
            let mut da_tham = Vec::new();
            if co_float_sau(&ty, self.tbl, &mut da_tham) {
                co_eq_loi = true;
                let shown = self.tbl.show(&ty);
                self.diag_mau(&vis_diag::TYPE_CODES[2], "t0302", meta.span, &[shown]);
            }
        }
        let mut co_ord_loi = false;
        if meta.derives.iter().any(|d| d == "Ord") && !self.so_duoc_type_tbl(&ty, &bd) {
            co_ord_loi = true;
            let shown = self.tbl.show(&ty);
            self.diag_mau(&vis_diag::TYPE_CODES[2], "t0628", meta.span, &[shown]);
        }
        let mut co_hash_loi = false;
        if meta.derives.iter().any(|d| d == "Hash") && !self.so_duoc_type_tbl(&ty, &bd) {
            co_hash_loi = true;
            let shown = self.tbl.show(&ty);
            self.diag_mau(&vis_diag::TYPE_CODES[2], "t0629", meta.span, &[shown]);
        }
        let default_expr = if meta.derives.iter().any(|d| d == "Default") {
            let e = self.default_expr_type_tbl(&ty, &bd, &mut Vec::new(), meta.span);
            if e.is_none() {
                let key = if la_rec { "t0630" } else { "t0631" };
                self.diag_mau(
                    &vis_diag::TYPE_CODES[2],
                    key,
                    meta.span,
                    std::slice::from_ref(&(meta.name).to_string()),
                );
            }
            e
        } else {
            None
        };
        let file_frame = self.ensure_mod_frame();
        let luu_scope = std::mem::replace(&mut self.scope, vec![file_frame]);
        let mut methods: Vec<HFn> = Vec::new();
        if meta.derives.iter().any(|d| d == "Show") {
            let f = if la_rec {
                let truong: Vec<(String, Type)> = self
                    .tbl
                    .rec(RecId(id))
                    .map(|r| {
                        r.fields
                            .iter()
                            .map(|f| (f.name.clone(), f.ty.clone()))
                            .collect()
                    })
                    .unwrap_or_default();
                self.sinh_show(ty.clone(), &meta.name, &truong, meta.span)
            } else {
                self.sinh_show_enum(ty.clone(), &meta.name, meta.span)
            };
            if let Some(f) = f {
                methods.push(f);
            }
        }
        if meta.derives.iter().any(|d| d == "Eq") && !co_eq_loi {
            if let Some(f) = self.sinh_eq(ty.clone(), &meta.name, meta.span) {
                methods.push(f);
            }
        }
        if meta.derives.iter().any(|d| d == "Default") {
            if let Some(expr) = default_expr {
                if let Some(f) = self.sinh_default(ty.clone(), &meta.name, expr, meta.span) {
                    methods.push(f);
                }
            }
        }
        if meta.derives.iter().any(|d| d == "Ord") && !co_ord_loi {
            let desc = self.desc_enum_tbl(std::slice::from_ref(&ty), &bd);
            if let Some(f) = self.sinh_cmp(ty.clone(), &meta.name, &desc, meta.span) {
                methods.push(f);
            }
        }
        if meta.derives.iter().any(|d| d == "Hash") && !co_hash_loi {
            if let Some(f) = self.sinh_hash(ty.clone(), &meta.name, meta.span) {
                methods.push(f);
            }
        }
        if !methods.is_empty() {
            self.derived.push(HItem::Impl(HImpl {
                trait_name: None,
                ty: ty.clone(),
                span: meta.span,
                methods,
            }));
        }
        if meta.derives.iter().any(|d| d == "Json") {
            self.sinh_json_inst(&ty, &meta.name, meta.span);
        }
        self.scope = luu_scope;
    }

    fn sinh_derive(&mut self, src: DeriveNguon, ra: &mut Vec<HItem>, bd: &BanDoKieu) {
        let mut methods: Vec<HFn> = Vec::new();
        let span = src.node.span;
        // **ST-60c (B3)**: `impl` **sinh từ `derives`** phải vào `impl_pairs` như impl viết tay —
        // nếu không `impl TraitCon for T` (với `trait TraitCon: Show`) bị `VS0403` **oan**. Chỉ ghi
        // cặp khi **thật sự** sinh được (Eq bị bỏ vì `float`/hàm ⇒ **không** ghi ⇒ thiếu thật vẫn đỏ).
        let mut sinh_show = false;
        let mut sinh_eq = false;
        let mut sinh_default = false;
        let mut sinh_ord = false;
        let mut sinh_hash = false;
        if src.derives.iter().any(|d| d == "Show") {
            // **ST-60c (B4)**: `enum … derives Show` nay **sinh mã thật** (trước: im lặng ⇒
            // `e.show()` ra `VS0403` khó hiểu). Thân: **một** phần nội suy ⇒ `show` của **giá trị**
            // (`Value::Enum` in `BiénThể` hoặc `BiénThể(args…)`), không đệ quy vào phương thức.
            let f = if src.la_enum {
                self.sinh_show_enum(src.ty.clone(), &src.ten, span)
            } else {
                self.sinh_show(src.ty.clone(), &src.ten, &src.truong, span)
            };
            if let Some(f) = f {
                methods.push(f);
                sinh_show = true;
            }
        }
        if src.derives.iter().any(|d| d == "Eq") && !co_truong_khong_eq(&src.truong, self.tbl) {
            if let Some(f) = self.sinh_eq(src.ty.clone(), &src.ten, span) {
                methods.push(f);
                sinh_eq = true;
            }
        }
        if src.derives.iter().any(|d| d == "Default") {
            let expr = match &src.ty {
                Type::Record(id) => {
                    self.default_expr_record_cst(id.0, &src.truong, bd, &mut Vec::new(), span)
                }
                Type::Enum(id) => self.default_expr_enum_cst(id.0, bd, &mut Vec::new(), span),
                _ => None,
            };
            if let Some(expr) = expr {
                if let Some(f) = self.sinh_default(src.ty.clone(), &src.ten, expr, span) {
                    methods.push(f);
                    sinh_default = true;
                }
            }
        }
        let so_ok = self.so_duoc_type_cst(&src.ty, bd);
        if src.derives.iter().any(|d| d == "Ord") && so_ok {
            let seeds = vec![src.ty.clone()];
            let desc = self.desc_enum_cst(&seeds, bd);
            if let Some(f) = self.sinh_cmp(src.ty.clone(), &src.ten, &desc, span) {
                methods.push(f);
                sinh_ord = true;
            }
        }
        if src.derives.iter().any(|d| d == "Hash") && so_ok {
            if let Some(f) = self.sinh_hash(src.ty.clone(), &src.ten, span) {
                methods.push(f);
                sinh_hash = true;
            }
        }
        if sinh_show {
            self.impl_pairs
                .push((src.ty.clone(), "Show".to_string(), span));
        }
        if sinh_eq {
            self.impl_pairs
                .push((src.ty.clone(), "Eq".to_string(), span));
        }
        if sinh_default {
            self.impl_pairs
                .push((src.ty.clone(), "Default".to_string(), span));
        }
        if sinh_ord {
            self.impl_pairs
                .push((src.ty.clone(), "Ord".to_string(), span));
        }
        if sinh_hash {
            self.impl_pairs
                .push((src.ty.clone(), "Hash".to_string(), span));
        }
        if !methods.is_empty() {
            ra.push(HItem::Impl(HImpl {
                trait_name: None,
                ty: src.ty,
                span,
                methods,
            }));
        }
    }

    /// Khai một phương thức sinh: sym + **khung riêng** + tham số; `dung(ids)` dựng **thân** từ chỉ
    /// số sym của tham số (đúng thứ tự `tham`). `None` nếu **người dùng đã viết tay** cùng tên
    /// (VD-93 (4): người dùng **thắng**, không sinh bản trùng).
    pub(super) fn sinh_pt(
        &mut self,
        ty: &Type,
        m: PtSinh,
        dung: impl FnOnce(&[u32]) -> Vec<HStmt>,
    ) -> Option<HFn> {
        let (ten, ten_pt, span) = (m.ten, m.ten_pt, m.span);
        let trait_sinh = m.trait_;
        // **Lát 3 (VD-597 Q3), điểm C**: phía mới từ derives có tên trait (`Some(td)`)
        // chạm prior `Some(tp)≠td` trong sổ toàn cục ⇒ VS0302 + không sinh bản trùng.
        // Json (`None`) rơi thẳng xuống dedup VD-93 — guard `Some(..)` là chốt.
        if let Some(td) = trait_sinh {
            if let Some((Some(tp), _mac, _der, sym_cu, mod_cu)) = self.tim_cung_cap_ty(ty, ten_pt) {
                if tp.as_str() != td {
                    let vt = self.vi_tri_khai(sym_cu, mod_cu);
                    self.diag_mau(
                        &NAME_CODES[1],
                        "t0077",
                        span,
                        &[
                            (ten_pt).to_string(),
                            (ten).to_string(),
                            (tp).to_string(),
                            (vt).to_string(),
                            (td).to_string(),
                        ],
                    );
                    return None;
                }
            }
        }
        // **ST-871**: generated concrete method cho instantiation được phép bỏ qua bản template
        // `derives` sinh ra trước đó (nhưng vẫn nhường user impl tay).
        let la_inst = matches!(ty, Type::Record(id) if self.tbl.rec_inst_of(*id).is_some())
            || matches!(ty, Type::Enum(id) if self.tbl.enum_inst_of(*id).is_some());
        if self.impls.iter().any(|(t, n, sym)| {
            n == ten_pt
                && self.cung_kieu_impl(t, ty)
                && !(la_inst
                    && self
                        .symbols
                        .impls
                        .iter()
                        .any(|r| r.sym == *sym && r.la_derives && r.mod_id == self.opts.mod_id))
        }) {
            return None;
        }
        // **ST-871**: instantiation concrete cùng tên gốc (`Hop[int]`/`Hop[str]`) cần tên
        // ký hiệu nội bộ duy nhất để không va `VS0302` trong khung tệp.
        let ten_sym = match ty {
            Type::Record(id) if self.tbl.rec_inst_of(*id).is_some() => {
                format!("{ten}#{}", id.0)
            }
            Type::Enum(id) if self.tbl.enum_inst_of(*id).is_some() => {
                format!("{ten}#{}", id.0)
            }
            _ => ten.to_string(),
        };
        let sym = self.declare(&format!("{ten_sym}.{ten_pt}"), SymKind::Item, span, None);
        // Mọi lần gọi `sinh_pt` đều là derives ⇒ `la_derives` luôn true ở điểm dựng này.
        self.dang_ky_impl(
            ty,
            ten_pt,
            sym,
            trait_sinh.map(ToString::to_string),
            false,
            true,
        );
        self.push_frame(FrameKind::Fn, span);
        let mut ids: Vec<u32> = Vec::with_capacity(m.tham.len());
        let mut params: Vec<HParam> = Vec::with_capacity(m.tham.len());
        for (n, t) in &m.tham {
            let s = self.declare(n, SymKind::Param, span, Some(t.clone()));
            ids.push(s);
            params.push(HParam {
                name: (*n).to_string(),
                span,
                sym: s,
                ty: t.clone(),
                named: false,
                is_self: n == &"self",
                is_var_self: false,
                default: None,
                variadic: false,
            });
        }
        let body = dung(&ids);
        self.pop_frame();
        self.fn_params.insert(
            sym,
            params
                .iter()
                .map(|p| (p.name.clone(), p.ty.clone()))
                .collect(),
        );
        self.fn_ret.insert(sym, m.ret.clone());
        Some(HFn {
            name: format!("{ten_sym}.{ten_pt}"),
            span,
            sym,
            kind: FnKind::ImplMethod,
            is_pub: false,
            is_async: false,
            generics: Vec::new(),
            generic_bounds: Vec::new(),
            params,
            ret: m.ret,
            body,
        })
    }

    /// `fn show(self) -> str` — cùng dạng với `Value::show` của bản ghi có tên:
    /// `Ten(x: 1, ten: a)`. Dựng bằng `Interp` (không `+` nối chuỗi — tyck không có `(Add, Str, Str)`).
    /// **ST-60c (B4)**: `show` cho **enum** = **một** phần nội suy của `self` ⇒ in đúng dạng giá trị
    /// (`A`, `B(1, 2)`) như `Value::show` lúc chạy; không gọi lại phương thức (không đệ quy).
    fn sinh_show_enum(&mut self, ty: Type, ten: &str, span: vis_syntax::Span) -> Option<HFn> {
        let ty2 = ty.clone();
        self.sinh_pt(
            &ty,
            PtSinh {
                ten,
                ten_pt: "show",
                trait_: Some("Show"),
                ret: Type::Str,
                tham: vec![("self", ty2)],
                span,
            },
            move |ids| {
                let me = ids[0];
                let parts: Vec<InterpPart> = vec![InterpPart::Expr(Box::new(HExpr::Var {
                    name: "self".into(),
                    sym: Some(me),
                    span,
                }))];
                vec![HStmt::Return {
                    value: Some(HExpr::Interp { parts, span }),
                    span,
                }]
            },
        )
    }

    fn sinh_show(
        &mut self,
        ty: Type,
        ten: &str,
        truong: &[(String, Type)],
        span: vis_syntax::Span,
    ) -> Option<HFn> {
        let truong = truong.to_vec();
        let ten_own = ten.to_string();
        self.sinh_pt(
            &ty,
            PtSinh {
                ten,
                ten_pt: "show",
                trait_: Some("Show"),
                ret: Type::Str,
                tham: vec![("self", ty.clone())],
                span,
            },
            move |ids| {
                let me = ids[0];
                let mut parts: Vec<InterpPart> = Vec::new();
                if truong.is_empty() {
                    parts.push(InterpPart::Str(format!("{ten_own}()")));
                } else {
                    for (i, (fn_, _)) in truong.iter().enumerate() {
                        if i > 0 {
                            parts.push(InterpPart::Str(", ".into()));
                        }
                        parts.push(InterpPart::Str(format!("{fn_}: ")));
                        parts.push(InterpPart::Expr(Box::new(HExpr::Field {
                            base: Box::new(HExpr::Var {
                                name: "self".into(),
                                sym: Some(me),
                                span,
                            }),
                            name: fn_.clone(),
                            optional: false,
                            span,
                            name_span: span,
                        })));
                    }
                    parts.insert(0, InterpPart::Str(format!("{ten_own}(")));
                    parts.push(InterpPart::Str(")".into()));
                }
                vec![HStmt::Return {
                    value: Some(HExpr::Interp { parts, span }),
                    span,
                }]
            },
        )
    }

    /// `fn eq(self, other) -> bool` — `self == other` (hai đường gọi cùng `eq_value`).
    fn sinh_eq(&mut self, ty: Type, ten: &str, span: vis_syntax::Span) -> Option<HFn> {
        self.sinh_pt(
            &ty,
            PtSinh {
                ten,
                ten_pt: "eq",
                trait_: Some("Eq"),
                ret: Type::Bool,
                tham: vec![("self", ty.clone()), ("other", ty.clone())],
                span,
            },
            |ids| {
                vec![HStmt::Return {
                    value: Some(HExpr::Bin {
                        op: BinOp::Eq,
                        lhs: Box::new(HExpr::Var {
                            name: "self".into(),
                            sym: Some(ids[0]),
                            span,
                        }),
                        rhs: Box::new(HExpr::Var {
                            name: "other".into(),
                            sym: Some(ids[1]),
                            span,
                        }),
                        span,
                    }),
                    span,
                }]
            },
        )
    }
}

/// **ST-871** — kiểu template `Name[T1, T2]` dạng `TypeRef` (ký hiệu tham số kiểu).
fn kieu_generic_tmpl(ten: &str, params: &[String]) -> Type {
    Type::TypeRef {
        name: ten.to_string(),
        args: params
            .iter()
            .map(|p| Type::TypeRef {
                name: p.clone(),
                args: Vec::new(),
            })
            .collect(),
    }
}

/// **ST-60c (B5)** + **ST-316b (`#7`)** — kiểu có chứa **`float`/hàm** ở **bất kỳ độ sâu** không
/// (`Eq` đòi so sánh **toàn phần**). Đệ quy qua `List`/`Map`/`Opt`/`Result`/`Tuple`/`TypeRef`
/// (generic) **và** bản ghi/enum lồng qua [`TypeTable`]; `da_tham` giữ các `RecId`/`EnumId` đã
/// soi để kiểu **tự quy chiếu** (`type Node: next: Node?`) không đệ quy vô hạn.
pub(super) fn co_float_sau(
    t: &Type,
    tbl: &vis_hir::ty::TypeTable,
    da_tham: &mut Vec<(u8, u32)>,
) -> bool {
    match t {
        Type::Float | Type::Fn(..) => true,
        Type::List(x) | Type::Set(x) | Type::Opt(x) => co_float_sau(x, tbl, da_tham),
        Type::Map(k, v) | Type::Result(k, v) => {
            co_float_sau(k, tbl, da_tham) || co_float_sau(v, tbl, da_tham)
        }
        // `TypeRef` = `tuple` nhiều phần tử, `Task[T]`, generic chưa thay ⇒ soi **mọi** đối số.
        Type::TypeRef { args, .. } => args.iter().any(|a| co_float_sau(a, tbl, da_tham)),
        Type::Record(id) => {
            if da_tham.contains(&(0, id.0)) {
                return false;
            }
            da_tham.push((0, id.0));
            tbl.rec(*id)
                .is_some_and(|d| d.fields.iter().any(|f| co_float_sau(&f.ty, tbl, da_tham)))
        }
        Type::Enum(id) => {
            if da_tham.contains(&(1, id.0)) {
                return false;
            }
            da_tham.push((1, id.0));
            tbl.enum_def(*id).is_some_and(|d| {
                d.variants
                    .iter()
                    .any(|v| v.fields.iter().any(|f| co_float_sau(&f.ty, tbl, da_tham)))
            })
        }
        _ => false,
    }
}

/// Kiểu của một trường có **so sánh toàn phần** không (đệ quy **sâu** — ST-60c; `#7`: cả
/// bản ghi/enum lồng).
fn co_truong_khong_eq(truong: &[(String, Type)], tbl: &vis_hir::ty::TypeTable) -> bool {
    truong.iter().any(|(_, t)| {
        let mut da_tham = Vec::new();
        co_float_sau(t, tbl, &mut da_tham)
    })
}
