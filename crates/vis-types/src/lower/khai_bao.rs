// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hạ **khai báo item** (fn/type/enum/trait/impl/extern/alias/const) — ST-108 tách từ `lower.rs`;
//! thuần refactor, không đổi logic/thứ tự chẩn đoán.

use super::*;

impl<'a> Lowerer<'a> {
    // ----- lượt 1: khai báo trước -----

    /// **ST-880d (ADR-033)**: HIR `is_pub` chỉ `true` với `pub` công khai; `pub(pkg)` giữ
    /// `Visibility::Package` trong bảng ký hiệu và ẩn khỏi bề mặt tài liệu/LSP công khai.
    fn la_cong_khai_node(&self, node: &Node) -> bool {
        self.visibility_cua_node(node) == Visibility::Public
    }

    fn visibility_cua_node(&self, node: &Node) -> Visibility {
        vis_syntax::use_spec::visibility_cua_node(node, &self.cst.tokens)
    }

    /// **ST-880d (ADR-033)**: ràng buộc generic trỏ trait `pub(pkg)` ngoài gói ⇒ VS0301.
    fn kiem_bounds_an(&mut self, bounds: &[(String, Vec<String>)], span: vis_syntax::Span) {
        for (_, trs) in bounds {
            for tr in trs {
                if self.trait_khong_thay(tr) {
                    self.diag_mau(
                        &vis_diag::NAME_CODES[0],
                        "t0054",
                        span,
                        std::slice::from_ref(&(tr).to_string()),
                    );
                }
            }
        }
    }

    pub(crate) fn predeclare_item(&mut self, node: &Node) {
        match node.kind {
            NodeKind::TypeDecl => {
                let Some(name) = self.decl_name(node) else {
                    return;
                };
                let id = self.declare(&name, SymKind::Item, node.span, None);
                let vis = self.visibility_cua_node(node);
                if vis != Visibility::Private {
                    if let Some(p) = self.symbols.pub_of.get_mut(id as usize) {
                        *p = vis;
                    }
                }
                self.item_syms.insert(name.clone(), id);
                let rid = RecId(self.tbl.recs().len() as u32);
                self.tbl.push_rec(RecDef {
                    name: Some(name.clone()),
                    fields: Vec::new(),
                    span: node.span,
                    anonymous: false,
                });
                self.rec_names.push((name, rid));
            }
            NodeKind::EnumDecl => {
                let Some(name) = self.decl_name(node) else {
                    return;
                };
                let id = self.declare(&name, SymKind::Item, node.span, None);
                let vis = self.visibility_cua_node(node);
                if vis != Visibility::Private {
                    if let Some(p) = self.symbols.pub_of.get_mut(id as usize) {
                        *p = vis;
                    }
                }
                self.item_syms.insert(name.clone(), id);
                let eid = EnumId(self.tbl.enums().len() as u32);
                self.tbl.push_enum(EnumDef {
                    name: name.clone(),
                    variants: Vec::new(),
                    span: node.span,
                });
                self.enum_names.push((name, eid));
                let mut idx = 0usize;
                for v in node.children().filter(|n| n.kind == NodeKind::Variant) {
                    if let Some(vn) = self.decl_name(v) {
                        self.variant_index.push((vn, eid, idx));
                        idx += 1;
                    }
                }
            }
            NodeKind::FnDecl
            | NodeKind::CmdDecl
            | NodeKind::TestDecl
            | NodeKind::BenchDecl
            | NodeKind::TraitDecl
            | NodeKind::ExternDecl
            | NodeKind::AliasDecl
            | NodeKind::NewtypeDecl
            | NodeKind::ConstDecl => {
                // **R20b-fix (VD-178)**: `test fn tên()` — `test` cũng là `Ident` ⇒ lấy ident **thứ hai**.
                let ten = if matches!(node.kind, NodeKind::TestDecl | NodeKind::BenchDecl) {
                    node.tokens(&self.cst.tokens)
                        .filter(|t| t.kind == Kind::Ident)
                        .nth(1)
                        .map(|t| t.text.clone())
                } else {
                    self.decl_name(node)
                };
                if let Some(name) = ten {
                    let id = self.declare(&name, SymKind::Item, node.span, None);
                    // **ST-880d (ADR-033)**: `pub` ⇒ `Public`; `pub(pkg)` ⇒ `Package`.
                    let vis = self.visibility_cua_node(node);
                    if vis != Visibility::Private {
                        if let Some(p) = self.symbols.pub_of.get_mut(id as usize) {
                            *p = vis;
                        }
                    }
                    self.item_syms.insert(name, id);
                }
            }
            _ => {}
        }
    }

    // ----- lượt 2: dựng item -----

    pub(crate) fn build_item(&mut self, node: &Node) -> Vec<HItem> {
        // **Sóng 161 (VD-559)**: `async` chỉ hợp lệ cho hàm (`fn` cấp tệp, `impl`, `cmd`) —
        // SPEC §"async sai chỗ" đòi `VS0415` cho `type`/`enum`/`trait`/`const`; trước đây parser
        // nhận modifier rồi lowering bỏ qua ⇒ chương trình sai vẫn exit 0.
        if matches!(
            node.kind,
            NodeKind::TypeDecl | NodeKind::EnumDecl | NodeKind::TraitDecl | NodeKind::ConstDecl
        ) && self.has_token(node, "async")
        {
            self.diag_mau(&vis_diag::TYPE_CODES[7], "t0055", node.span, &[]);
        }
        match node.kind {
            NodeKind::FnDecl => vec![HItem::Fn(self.lower_fn(node, FnKind::Fn))],
            NodeKind::CmdDecl => vec![HItem::Fn(self.lower_fn(node, FnKind::Cmd))],
            NodeKind::TestDecl => vec![HItem::Fn(self.lower_fn(node, FnKind::Test))],
            NodeKind::BenchDecl => vec![HItem::Fn(self.lower_fn(node, FnKind::Bench))],
            NodeKind::ExternDecl => vec![HItem::Extern(self.lower_extern(node))],
            NodeKind::TypeDecl => self.lower_rec(node).into_iter().map(HItem::Rec).collect(),
            NodeKind::EnumDecl => self.lower_enum(node).into_iter().map(HItem::Enum).collect(),
            NodeKind::AliasDecl | NodeKind::NewtypeDecl => {
                self.lower_alias(node).into_iter().collect()
            }
            NodeKind::ConstDecl => self.lower_const(node).into_iter().collect(),
            NodeKind::UseDecl | NodeKind::FromUseDecl => {
                // **ST-868 (VD-894)**: mỗi mục con một `HUse` (giữ span riêng + alias).
                // **ST-1399**: giữ thêm `decl_span` của cả câu lệnh để REPL cắt prefix đúng.
                let decl_span = node.span;
                vis_syntax::use_spec::doc_use_node(node, &self.cst.tokens, self.text)
                    .into_iter()
                    .map(|b| {
                        HItem::Use(HUse {
                            path: b.path,
                            mode: match b.mode {
                                vis_syntax::use_spec::UseMode::Namespace => {
                                    vis_hir::hir::UseMode::Namespace
                                }
                                vis_syntax::use_spec::UseMode::From => vis_hir::hir::UseMode::From,
                            },
                            item: b.item,
                            alias: b.alias,
                            vis: b.vis,
                            span: b.span,
                            decl_span,
                        })
                    })
                    .collect()
            }
            NodeKind::TraitDecl => self.lower_trait(node).into_iter().collect(),
            NodeKind::ImplDecl => self.lower_impl(node).into_iter().collect(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn generics_of(&self, node: &Node) -> Vec<String> {
        node.child(NodeKind::Generics)
            .map(|g| {
                g.children()
                    .filter(|n| n.kind == NodeKind::Generic)
                    .filter_map(|g| self.decl_name(g))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// **ST-808 (đóng #249)** — trích ràng buộc trait của tham số kiểu (`[T: Show]`,
    /// `[T: A + B]`). Nhánh `has { ... }` không có `DottedPath` con nên được bỏ qua an toàn.
    pub(crate) fn generic_bounds_of(&self, node: &Node) -> Vec<(String, Vec<String>)> {
        node.child(NodeKind::Generics)
            .map(|g| {
                g.children()
                    .filter(|n| n.kind == NodeKind::Generic)
                    .filter_map(|gen| {
                        let name = self.decl_name(gen)?;
                        let traits: Vec<String> = gen
                            .children()
                            .filter(|c| c.kind == NodeKind::DottedPath)
                            .map(|p| self.dotted_text(p))
                            .collect();
                        if traits.is_empty() {
                            None
                        } else {
                            Some((name, traits))
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// **VD-270** — tham số kiểu của `impl` (`impl Hop[T]:`).
    ///
    /// Parser hạ `[T]` **bên trong** node `Type` của kiểu nhận (không phải `Generics` anh em như
    /// `fn f[T]`), nên không dùng được [`Self::generics_of`]. Ở đây chỉ nhận đối số là **một
    /// ident trần** chưa được khai là kiểu (`T`, không phải `Hop[int]`/`T?`/`list[T]`); tên đã
    /// khai (`type`/`enum`/`alias`/`newtype`/dựng sẵn) là kiểu **cụ thể**, không phải tham số.
    /// Giữ đúng thứ tự nguồn, bỏ trùng.
    pub(crate) fn impl_generics_of(&self, node: &Node) -> Vec<String> {
        let Some(ty) = node.child(NodeKind::Type) else {
            return Vec::new();
        };
        let Some(g) = ty.child(NodeKind::Generics) else {
            return Vec::new();
        };
        // Tham số **khai báo** của kiểu nhận (`type Hop[T]`/`enum E[A, B]`) — template đã dựng
        // ở pre-pass nên có mặt ở đây. Nhờ vậy `impl Hop[KhongCo]` **không** bị coi là generic.
        let recv_params: Option<Vec<String>> = ty
            .child(NodeKind::DottedPath)
            .map(|p| self.dotted_text(p))
            .and_then(|name| {
                self.rec_tmpl
                    .iter()
                    .find(|(n, _, _)| *n == name)
                    .map(|(_, ps, _)| ps.clone())
                    .or_else(|| {
                        self.enum_tmpl
                            .iter()
                            .find(|(n, _, _)| *n == name)
                            .map(|(_, ps, _)| ps.clone())
                    })
            });
        let mut out: Vec<String> = Vec::new();
        for arg in g.children().filter(|n| n.kind == NodeKind::Type) {
            // Chỉ đối số **trần** `T`: không có generics lồng (`Hop[int]`), không hậu tố `?`,
            // không đường dẫn chấm (`std.X`).
            if arg.child(NodeKind::Generics).is_some()
                || arg.tokens(&self.cst.tokens).any(|t| t.is_punct("?"))
            {
                continue;
            }
            let Some(name) = arg.child(NodeKind::DottedPath).map(|p| self.dotted_text(p)) else {
                continue;
            };
            if name.contains('.') || name.is_empty() {
                continue;
            }
            if let Some(ps) = &recv_params {
                if !ps.contains(&name) {
                    continue;
                }
            }
            if Type::builtin(&name).is_some()
                || self.rec_names.iter().any(|(n, _)| *n == name)
                || self.enum_names.iter().any(|(n, _)| *n == name)
                || self.aliases.iter().any(|(n, _)| *n == name)
                || self.newtypes.iter().any(|(n, _)| n == &name)
            {
                continue;
            }
            if !out.contains(&name) {
                out.push(name);
            }
        }
        out
    }

    /// **VD-270** — `generics` của phương thức = tham số của chính hàm **∪** tham số của `impl`
    /// (giữ thứ tự: hàm trước, impl sau; bỏ trùng). Nhờ vậy `T` trong `fn get(self) -> T`
    /// thuộc `impl Hop[T]` là **ký hiệu** khi hạ chữ ký và bị `erase_gen` trong thân — cùng quy
    /// tắc `fn f[T]`.
    pub(crate) fn generics_phuong_thuc(&self, node: &Node) -> Vec<String> {
        let mut generics = self.generics_of(node);
        for g in &self.cur_impl_generics {
            if !generics.contains(g) {
                generics.push(g.clone());
            }
        }
        generics
    }

    fn lower_fn(&mut self, node: &Node, kind: FnKind) -> HFn {
        // **R20b-fix (VD-178)**: `test fn tên()` — `test` cũng là `Ident` ⇒ lấy ident **thứ hai**.
        let name = if matches!(kind, FnKind::Test | FnKind::Bench) {
            node.tokens(&self.cst.tokens)
                .filter(|t| t.kind == Kind::Ident)
                .nth(1)
                .map(|t| t.text.clone())
                .unwrap_or_default()
        } else {
            self.decl_name(node).unwrap_or_default()
        };
        // **VD-270**: phương thức của `impl Hop[T]` mang thêm tham số kiểu của `impl` — chữ ký
        // giữ `T` dạng ký hiệu (`TypeRef`) như `fn f[T]`, thân xoá generic khi tyck.
        let generics = if kind == FnKind::ImplMethod {
            self.generics_phuong_thuc(node)
        } else {
            self.generics_of(node)
        };
        let is_pub = self.la_cong_khai_node(node);
        let is_async = self.has_token(node, "async");
        self.push_frame(FrameKind::Fn, node.span);
        let sym = match kind {
            FnKind::Fn | FnKind::Cmd | FnKind::Test | FnKind::Bench => self.item_sym(&name),
            FnKind::ImplMethod => {
                // **ST-807 (đóng #235)**: tra `sym` O(1) trực tiếp theo `node.span` của `FnDecl`
                // đã cấp ở lượt 1b (`collect_impl`) — loại bỏ hoàn toàn `.find()` nên hai `impl`
                // (kể cả trùng tên, khác trait hay `Hop[T]`/`Hop[int]`) không bao giờ dùng chung sym.
                self.impl_method_syms
                    .get(&node.span)
                    .copied()
                    .unwrap_or_else(|| self.declare(&name, SymKind::Item, node.span, None))
            }
            FnKind::TraitMethod => self.declare(&name, SymKind::Item, node.span, None),
        };
        for g in &generics {
            self.declare(g, SymKind::Generic, node.span, None);
        }
        // ST-35: tham số kiểu của **chính hàm** phải có hiệu lực khi hạ chữ ký — nhờ vậy `Hop[T]`
        // trong chú thích giữ được **ký hiệu** `T` (không xoá thành `{error}`) để tyck hợp nhất.
        let luu_gen = std::mem::replace(&mut self.generic_scope, generics.clone());
        // ST-35: trong **chữ ký** hàm generic, `T` giữ dạng **ký hiệu** (không xoá thành `{error}`) để
        // call-site hợp nhất được; thân hàm vẫn dùng bản đã xoá (tyck `erase_gen`).
        let luu_sym = std::mem::replace(&mut self.sym_generic, !generics.is_empty());
        let mut params = self.lower_params(node);
        // **VD-265**: `self` trong phương thức `impl` mang kiểu nhận cho **dispatch tĩnh**
        // (`self.m()` → `Call(Var(sym))`, như `p.m()` với `p` có annot). Không ghi vào
        // `type_env`: checker vẫn thấy `self` là `{error}` như VD-262, nên `self.khong_co`
        // giữ nguyên lỗi **lúc chạy** (VS0501) thay vì đổi thành VS0405.
        if kind == FnKind::ImplMethod {
            if let Some(t) = &self.cur_impl_ty {
                for p in params.iter().filter(|p| p.is_self) {
                    self.self_ty.insert(p.sym, t.clone());
                }
            }
        } else if kind == FnKind::TraitMethod {
            // Thân mặc định: `self` là `dyn Trait` để lời gọi nội bộ đi đường động
            // (dispatch tới bản ghi đè của kiểu cụ thể lúc chạy), không phải tĩnh.
            if let Some(tn) = &self.cur_trait {
                let dyn_ty = Type::DynTrait(tn.clone());
                for p in params.iter().filter(|p| p.is_self) {
                    self.self_ty.insert(p.sym, dyn_ty.clone());
                }
            }
        }
        let ret = node
            .child(NodeKind::Type)
            .map(|t| self.resolve_type(t))
            .unwrap_or(Type::Unit);
        self.sym_generic = luu_sym;
        self.generic_scope = luu_gen;
        // **VD-263**: đối số call-site + `return`/biểu thức cuối mang `instantiation` theo
        // chữ ký (không chỉ theo annot `let`/`var`).
        self.fn_params.insert(
            sym,
            params
                .iter()
                .map(|p| (p.name.clone(), p.ty.clone()))
                .collect(),
        );
        self.fn_ret.insert(sym, ret.clone());
        // **#249-A**: ngoại lệ **generic-only** — `impl Hop[T]` (đối số ký hiệu thuộc
        // `generics` của phương thức) intern instantiation ký hiệu `Hop[T]` và ghi vào
        // `HParam.ty` của `self`, để trường `T` mang `TypeRef{T}` thật trong thân
        // (E-lat). Đặt **sau** `fn_params` ở trên: chữ ký call-site giữ nguyên
        // `self = {error}` như cũ; chỉ HIR thân thấy instantiation ký hiệu.
        // `impl` không-generic, `impl Hop[cụ-thể]` và receiver nguyên thuỷ giữ
        // nguyên `{error}`/hành vi VD-265.
        if kind == FnKind::ImplMethod {
            let t = self.cur_impl_ty.clone();
            if let Some(Type::TypeRef { name, args }) = t {
                let co_ky_hieu = args.iter().any(|a| {
                    matches!(a, Type::TypeRef { name: n, args: a2 }
                        if a2.is_empty() && generics.iter().any(|g| g == n))
                });
                if co_ky_hieu {
                    let rec_id = self
                        .rec_names
                        .iter()
                        .find(|(n, _)| n == &name)
                        .map(|(_, id)| *id);
                    let enum_id = self
                        .enum_names
                        .iter()
                        .find(|(n, _)| n == &name)
                        .map(|(_, id)| *id);
                    let ty_self = match (rec_id, enum_id) {
                        (Some(id), _) => self.inst_rec(&name, id, args.clone()).map(Type::Record),
                        (None, Some(id)) => self.inst_enum(&name, id, args.clone()).map(Type::Enum),
                        (None, None) => None,
                    };
                    if let Some(ts) = ty_self {
                        for p in params.iter_mut().filter(|p| p.is_self) {
                            p.ty = ts.clone();
                        }
                    }
                }
            }
        }
        let luu_ret = self.cur_ret.replace(ret.clone());
        let body = node
            .child(NodeKind::Suite)
            .map(|s| self.lower_suite_ret(s, Some(ret.clone())))
            .unwrap_or_default();
        let generic_bounds = self.generic_bounds_of(node);
        self.kiem_bounds_an(&generic_bounds, node.span);
        self.cur_ret = luu_ret;
        self.pop_frame();
        HFn {
            name,
            span: node.span,
            sym,
            kind,
            is_pub,
            is_async,
            generics,
            generic_bounds,
            params,
            ret,
            body,
        }
    }

    fn lower_params(&mut self, node: &Node) -> Vec<HParam> {
        let Some(params) = node.child(NodeKind::Params) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for p in params.children().filter(|n| n.kind == NodeKind::Param) {
            let is_self = self.has_token(p, "self");
            let is_var_self = is_self && self.has_token(p, "var");
            // `--tên` là tham số **có tên** (docs §5.1) — hợp lệ ở mọi hàm; là cờ ở chế độ lệnh.
            let named = p
                .tokens(&self.cst.tokens)
                .take(2)
                .filter(|t| t.is_punct("-"))
                .count()
                == 2;
            let name = match self.first_ident(p) {
                Some((n, _)) => n,
                None if is_self => "self".to_string(),
                None => continue,
            };
            // ST-27: `...rest: str` — lexer không có `...` ⇒ ba token `..` `.` `rest`.
            let variadic = p
                .tokens(&self.cst.tokens)
                .take(2)
                .filter(|t| t.is_punct("..") || t.is_punct("."))
                .count()
                >= 2
                && p.tokens(&self.cst.tokens).any(|t| t.is_punct(".."));
            // **ST-788**: parser nhận cả `..rest`, nhưng chỉ `...rest` (ba chấm) là variadic theo
            // SPEC §3.4; hai chấm đầu tham số **không** được lặng lẽ thành tham số thường.
            if !variadic && p.tokens(&self.cst.tokens).take(1).any(|t| t.is_punct("..")) {
                self.diag_mau(&vis_diag::SYNTAX_CODES[0], "t0056", p.span, &[]);
            }
            let ty = match p.child(NodeKind::Type) {
                Some(t) => self.resolve_type(t),
                None => Type::Error,
            };
            // Giá trị mặc định: node con không phải `Type`/`GrantList` (đối số `@path` là token).
            // Hạ với kiểu tham số làm mong đợi để literal bản ghi trong mặc định mang
            // đúng id có tên như các vị trí annot khác.
            let default = p
                .children()
                .filter(|c| c.kind != NodeKind::Type && c.kind != NodeKind::GrantList)
                .last()
                .map(|c| self.lower_expr_as(c, Some(ty.clone())));
            // **ST-72 (VD-106 (2))**: `@ p"…"`/`@ "host"` + `(write)` chỉ hợp lệ trên `cap[...]`.
            self.kiem_cap_param(p, &ty);
            // ST-27: tham số variadic nhận **list** phần tử (vd `...rest: str` ⇒ `list[str]`).
            let ty = if variadic {
                Type::List(Box::new(ty))
            } else {
                ty
            };
            let sym = self.declare(&name, SymKind::Param, p.span, Some(ty.clone()));
            // ST-29: kiểu tĩnh của tham số (từ **chú thích**) để dispatch phương thức impl.
            if !matches!(ty, Type::Error) {
                self.type_env.insert(sym, ty.clone());
            }
            out.push(HParam {
                name,
                span: p.span,
                sym,
                ty,
                named,
                is_self,
                is_var_self,
                default,
                variadic,
            });
        }
        out
    }

    fn lower_extern(&mut self, node: &Node) -> HSig {
        let name = self.decl_name(node).unwrap_or_default();
        let sym = self.item_sym(&name);
        self.push_frame(FrameKind::Fn, node.span);
        let params = self.lower_params(node);
        self.pop_frame();
        // **VD-265**: như hàm thường — call-site (kể cả trước khai báo) dùng kiểu tham số.
        self.fn_params.insert(
            sym,
            params
                .iter()
                .map(|p| (p.name.clone(), p.ty.clone()))
                .collect(),
        );
        HSig {
            name,
            span: node.span,
            sym,
            params,
        }
    }

    pub(crate) fn field_of(&mut self, f: &Node) -> HField {
        let name = self.decl_name(f).unwrap_or_default();
        let ty = match f.child(NodeKind::Type) {
            Some(t) => self.resolve_type(t),
            None => Type::Error,
        };
        let default = f
            .children()
            .filter(|c| c.kind != NodeKind::Type)
            .last()
            .map(|c| self.lower_expr_as(c, Some(ty.clone())));
        let has_default = default.is_some();
        HField {
            name,
            span: f.span,
            ty,
            default,
            has_default,
        }
    }

    fn lower_rec(&mut self, node: &Node) -> Option<HRec> {
        let luu_generic = std::mem::take(&mut self.generic_scope);
        self.generic_scope = self.generics_of(node);
        let name = self.decl_name(node)?;
        let sym = self.item_sym(&name);
        let derives = self.derives_of(node);
        let fields: Vec<HField> = node
            .children()
            .filter(|n| n.kind == NodeKind::TypeField)
            .map(|f| self.field_of(f))
            .collect();
        let field_tys: Vec<Type> = fields.iter().map(|f| f.ty.clone()).collect();
        self.kiem_derives(node, &derives, &field_tys, None);
        // ST-35: dựng **template** (kiểu còn ký hiệu `T`) để instantiation `Hop[int]` thay được.
        // **VD-265**: pre-pass đã dựng template cùng tên — không giải lại kiểu ký hiệu.
        if !self.generic_scope.is_empty() && !self.rec_tmpl.iter().any(|(n, _, _)| n == &name) {
            self.dung_template_rec(node, &name);
        }
        let id = self
            .rec_names
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, id)| *id)?;
        if let Some(def) = self.tbl.rec_mut(id) {
            def.fields = fields
                .iter()
                .map(|f| FieldDef {
                    name: f.name.clone(),
                    ty: f.ty.clone(),
                    span: f.span,
                    has_default: f.has_default,
                })
                .collect();
        }
        self.generic_scope = luu_generic;
        let generic_bounds = self.generic_bounds_of(node);
        self.kiem_bounds_an(&generic_bounds, node.span);
        Some(HRec {
            id,
            name,
            span: node.span,
            sym,
            // **ST-316b (`#48`)**: giữ cờ `pub` để LSP lọc item công khai của module.
            is_pub: self.la_cong_khai_node(node),
            generics: self.generics_of(node),
            generic_bounds,
            fields,
            derives,
        })
    }

    fn lower_enum(&mut self, node: &Node) -> Option<HEnum> {
        let luu_generic = std::mem::take(&mut self.generic_scope);
        self.generic_scope = self.generics_of(node);
        let name = self.decl_name(node)?;
        let sym = self.item_sym(&name);
        let derives = self.derives_of(node);
        let mut variants: Vec<HVariant> = Vec::new();
        for v in node.children().filter(|n| n.kind == NodeKind::Variant) {
            let vname = self.decl_name(v)?;
            let fields: Vec<HField> = v
                .children()
                .filter(|n| n.kind == NodeKind::VariantField)
                .map(|f| self.field_of(f))
                .collect();
            variants.push(HVariant {
                name: vname,
                span: v.span,
                fields,
            });
        }
        let mut vt: Vec<Type> = Vec::new();
        let mut nhom: Vec<Vec<Type>> = Vec::new();
        for v in &variants {
            let mut fs: Vec<Type> = Vec::new();
            for f in &v.fields {
                vt.push(f.ty.clone());
                fs.push(f.ty.clone());
            }
            nhom.push(fs);
        }
        self.kiem_derives(node, &derives, &vt, Some(&nhom));
        // ST-35: template biến thể (kiểu còn ký hiệu `T`) cho instantiation `Or[int, str]`.
        // **VD-265**: pre-pass đã dựng template cùng tên — không giải lại kiểu ký hiệu.
        if !self.generic_scope.is_empty() && !self.enum_tmpl.iter().any(|(n, _, _)| n == &name) {
            self.dung_template_enum(node, &name);
        }
        let id = self
            .enum_names
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, id)| *id)?;
        if let Some(def) = self.tbl.enum_mut(id) {
            def.variants = variants
                .iter()
                .map(|v| VariantDef {
                    name: v.name.clone(),
                    fields: v
                        .fields
                        .iter()
                        .map(|f| FieldDef {
                            name: f.name.clone(),
                            ty: f.ty.clone(),
                            span: f.span,
                            has_default: f.has_default,
                        })
                        .collect(),
                    span: v.span,
                })
                .collect();
        }
        self.generic_scope = luu_generic;
        let generic_bounds = self.generic_bounds_of(node);
        self.kiem_bounds_an(&generic_bounds, node.span);
        Some(HEnum {
            id,
            name,
            span: node.span,
            sym,
            // **ST-316b (`#48`)**: giữ cờ `pub` để LSP lọc item công khai của module.
            is_pub: self.la_cong_khai_node(node),
            generics: self.generics_of(node),
            generic_bounds,
            variants,
            derives,
        })
    }

    pub(crate) fn derives_of(&self, node: &Node) -> Vec<String> {
        node.child(NodeKind::Derives)
            .map(|d| {
                d.children()
                    .filter(|n| n.kind == NodeKind::DottedPath)
                    .map(|p| self.dotted_text(p))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn lower_alias(&mut self, node: &Node) -> Option<HItem> {
        let is_newtype = node.kind == NodeKind::NewtypeDecl;
        let name = self.decl_name(node)?;
        let sym = self.item_sym(&name);
        let ty = match node.child(NodeKind::Type) {
            Some(t) => self.resolve_type(t),
            None => Type::Error,
        };
        // `alias` = tên khác của cùng kiểu; `newtype` = kiểu mới (ST-12 phân giải tiếp).
        if !is_newtype {
            // **VD-265**: pre-pass đã ghi alias (để template thấy) — **thay** bản cùng tên,
            // không nhân đôi.
            if let Some(e) = self.aliases.iter_mut().find(|(n, _)| n == &name) {
                e.1 = ty.clone();
            } else {
                self.aliases.push((name.clone(), ty.clone()));
            }
        } else {
            // **R12a (VD-178)**: `type Email(str)` — newtype **trong suốt**. **ST-783**: giữ
            // kiểu nền để chỗ dùng `Email` phân giải thành `str`.
            if let Some(e) = self.newtypes.iter_mut().find(|(n, _)| n == &name) {
                e.1 = ty.clone();
            } else {
                self.newtypes.push((name.clone(), ty.clone()));
            }
        }
        Some(HItem::Alias(HAlias {
            name,
            span: node.span,
            sym,
            // **ST-316b (`#48`)**: giữ cờ `pub` để LSP lọc item công khai của module.
            is_pub: self.la_cong_khai_node(node),
            ty,
            is_newtype,
        }))
    }

    fn lower_const(&mut self, node: &Node) -> Option<HItem> {
        let name = self.decl_name(node)?;
        let sym = self.item_sym(&name);
        let ty = match node.child(NodeKind::Type) {
            Some(t) => self.resolve_type(t),
            None => Type::Error,
        };
        let value = node
            .children()
            .filter(|c| c.kind != NodeKind::Type)
            .last()
            .map(|c| self.lower_expr_as(c, Some(ty.clone())))
            .unwrap_or(HExpr::Error { span: node.span });
        Some(HItem::Const(HConst {
            name,
            span: node.span,
            sym,
            // **ST-316b (`#48`)**: giữ cờ `pub` để LSP lọc item công khai của module.
            is_pub: self.la_cong_khai_node(node),
            ty,
            value,
        }))
    }

    fn lower_trait(&mut self, node: &Node) -> Option<HItem> {
        let name = self.decl_name(node)?;
        let sym = self.item_sym(&name);
        let supertraits = node
            .children()
            .filter(|n| n.kind == NodeKind::DottedPath)
            .map(|p| self.dotted_text(p))
            .collect();
        let mut methods = Vec::new();
        let luu_trait = self.cur_trait.replace(name.clone());
        for m in node.children().filter(|n| n.kind == NodeKind::TraitItem) {
            let f = self.lower_fn(m, FnKind::TraitMethod);
            if m.child(NodeKind::Suite).is_some() {
                self.trait_defaults
                    .insert((name.clone(), f.name.clone()), f.clone());
            }
            // ST-412c: lưu chữ ký cho gọi method qua `dyn Trait`.
            // ST-514 lát 1: mang kiểu từng tham số (không kể self) để tyck siết
            // đối số qua dyn; `origin` là trait khai báo gốc (lát flatten #228).
            let params: Vec<vis_hir::ty::Type> = f
                .params
                .iter()
                .filter(|p| !p.is_self)
                .map(|p| p.ty.clone())
                .collect();
            let co_than = m.child(NodeKind::Suite).is_some();
            self.tbl.trait_methods.push((
                name.clone(),
                f.name.clone(),
                vis_hir::TraitMethodSig {
                    params,
                    origin: name.clone(),
                    ret: f.ret.clone(),
                    co_than,
                    is_async: f.is_async,
                },
            ));
            methods.push(f);
        }
        self.cur_trait = luu_trait;
        Some(HItem::Trait(HTrait {
            name,
            span: node.span,
            sym,
            // **ST-316b (`#48`)**: giữ cờ `pub` để LSP lọc item công khai của module.
            is_pub: self.la_cong_khai_node(node),
            supertraits,
            methods,
        }))
    }

    fn lower_impl(&mut self, node: &Node) -> Option<HItem> {
        let trait_name = node
            .child(NodeKind::DottedPath)
            .map(|p| self.dotted_text(p));
        let ty = node
            .child(NodeKind::Type)
            .map(|t| self.resolve_type(t))
            .unwrap_or(Type::Error);
        let mut methods = Vec::new();
        let truct = self.ten_kieu(&ty);
        self.cur_impl = truct.clone();
        self.cur_impl_ty = Some(ty.clone());
        // **VD-270**: `impl Hop[T]` — `T` có hiệu lực trong **mọi** phương thức (params/return).
        let luu_gen = std::mem::take(&mut self.cur_impl_generics);
        self.cur_impl_generics = self.impl_generics_of(node);
        for m in node.children().filter(|n| n.kind == NodeKind::FnDecl) {
            methods.push(self.lower_fn(m, FnKind::ImplMethod));
        }
        self.cur_impl_generics = luu_gen;
        self.cur_impl = None;
        self.cur_impl_ty = None;
        self.kiem_impl_khop(node, &trait_name, &ty, &methods);
        Some(HItem::Impl(HImpl {
            trait_name,
            ty,
            span: node.span,
            methods,
        }))
    }
}
