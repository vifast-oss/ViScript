// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1388 (0.13-2a, ADR-038)** — `derives Default/Ord/Hash`: dựng giá trị mặc định, mô tả
//! thứ tự biến thể cho `Ord`, và các predicate kiểm float/fn cho hai chiều (CST + `TypeTable`).
//!
//! `Ord`/`Hash` sinh thân HIR mỏng gọi builtin nội bộ `$derive:cmp`/`$derive:hash` để hai máy
//! interp/VM dùng chung ngữ nghĩa đệ quy trong `vis-runtime` (không thêm opcode/ABI). `Default`
//! dựng thẳng HIR literal (record/enum/container) nên không cần runtime.

use super::super::{BanDoKieu, KieuEnumBd, Lowerer};
use super::*;
use vis_hir::hir::{HExpr, HFn, HStmt, Lit, LitKind};
use vis_hir::ty::{EnumId, RecId, Type};
use vis_syntax::{Node, NodeKind, Span};

impl<'a> Lowerer<'a> {
    /// Đọc toàn bộ khai báo `type`/`enum` từ CST (kèm kiểu trường đã phân giải trong phạm vi
    /// generic của khai báo). Chẩn đoán tạm thời bị bỏ để không phát trùng với lượt hạ thật.
    pub(super) fn dung_ban_do_kieu(&mut self) -> BanDoKieu {
        let luu_diag = self.diags.len();
        let mut bd = BanDoKieu::default();
        let nodes: Vec<Node> = self.cst.root.children().cloned().collect();
        for node in &nodes {
            match node.kind {
                NodeKind::TypeDecl => {
                    let Some(name) = self.decl_name(node) else {
                        continue;
                    };
                    let Some((_, id)) = self.rec_names.iter().find(|(n, _)| n == &name).cloned()
                    else {
                        continue;
                    };
                    let generics = self.generics_of(node);
                    let luu_gen = std::mem::replace(&mut self.generic_scope, generics);
                    let luu_sym = std::mem::replace(&mut self.sym_generic, true);
                    let fields: Vec<(String, Type)> = node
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
                    bd.rec.insert(id.0, fields);
                }
                NodeKind::EnumDecl => {
                    let Some(name) = self.decl_name(node) else {
                        continue;
                    };
                    let Some((_, id)) = self.enum_names.iter().find(|(n, _)| n == &name).cloned()
                    else {
                        continue;
                    };
                    let generics = self.generics_of(node);
                    let luu_gen = std::mem::replace(&mut self.generic_scope, generics);
                    let luu_sym = std::mem::replace(&mut self.sym_generic, true);
                    let variants: Vec<(String, Vec<(String, Type)>)> = node
                        .children()
                        .filter(|n| n.kind == NodeKind::Variant)
                        .filter_map(|v| {
                            let vn = self.decl_name(v)?;
                            let fs = v
                                .children()
                                .filter(|n| n.kind == NodeKind::VariantField)
                                .filter_map(|f| {
                                    Some((
                                        self.decl_name(f)?,
                                        f.child(NodeKind::Type)
                                            .map(|t| self.resolve_type(t))
                                            .unwrap_or(Type::Error),
                                    ))
                                })
                                .collect();
                            Some((vn, fs))
                        })
                        .collect();
                    self.sym_generic = luu_sym;
                    self.generic_scope = luu_gen;
                    bd.enum_.insert(id.0, (name, variants));
                }
                _ => {}
            }
        }
        self.diags.truncate(luu_diag);
        bd
    }

    /// Bản đồ kiểu đã lưu từ lượt 1c (hoặc dựng bù nếu vắng).
    pub(super) fn ban_do_hien_tai(&mut self) -> BanDoKieu {
        match &self.ban_do_derive {
            Some(b) => b.clone(),
            None => self.dung_ban_do_kieu(),
        }
    }

    fn rec_fields_bd(&self, id: RecId, bd: &BanDoKieu) -> Option<Vec<(String, Type)>> {
        if let Some(fs) = bd.rec.get(&id.0) {
            return Some(fs.clone());
        }
        if let Some(r) = self.tbl.rec(id) {
            if !r.fields.is_empty() {
                return Some(
                    r.fields
                        .iter()
                        .map(|f| (f.name.clone(), f.ty.clone()))
                        .collect(),
                );
            }
        }
        let base = self.tbl.rec_base_id(id);
        if let Some(fs) = bd.rec.get(&base.0) {
            return Some(fs.clone());
        }
        self.tbl.rec(base).map(|r| {
            r.fields
                .iter()
                .map(|f| (f.name.clone(), f.ty.clone()))
                .collect()
        })
    }

    pub(super) fn enum_info_bd(&self, id: EnumId, bd: &BanDoKieu) -> Option<KieuEnumBd> {
        if self.tbl.enum_inst_of(id).is_some() {
            if let Some(e) = self.tbl.enum_def(id) {
                if !e.variants.is_empty() {
                    return Some((
                        e.name.clone(),
                        e.variants
                            .iter()
                            .map(|v| {
                                (
                                    v.name.clone(),
                                    v.fields
                                        .iter()
                                        .map(|f| (f.name.clone(), f.ty.clone()))
                                        .collect(),
                                )
                            })
                            .collect(),
                    ));
                }
            }
        }
        if let Some(vs) = bd.enum_.get(&id.0) {
            return Some(vs.clone());
        }
        if let Some(e) = self.tbl.enum_def(id) {
            if !e.variants.is_empty() {
                return Some((
                    e.name.clone(),
                    e.variants
                        .iter()
                        .map(|v| {
                            (
                                v.name.clone(),
                                v.fields
                                    .iter()
                                    .map(|f| (f.name.clone(), f.ty.clone()))
                                    .collect(),
                            )
                        })
                        .collect(),
                ));
            }
        }
        let base = self.tbl.enum_base_id(id);
        if let Some(vs) = bd.enum_.get(&base.0) {
            return Some(vs.clone());
        }
        self.tbl.enum_def(base).map(|e| {
            (
                e.name.clone(),
                e.variants
                    .iter()
                    .map(|v| {
                        (
                            v.name.clone(),
                            v.fields
                                .iter()
                                .map(|f| (f.name.clone(), f.ty.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            )
        })
    }

    // ------------------------------------------------------------------
    // Predicate: kiểu so được (Ord/Hash) — từ chối float/fn ở mọi độ sâu
    // ------------------------------------------------------------------
    pub(super) fn so_duoc_type_cst(&self, t: &Type, bd: &BanDoKieu) -> bool {
        self.so_duoc_sau(t, bd, &mut Vec::new(), true)
    }

    pub(super) fn so_duoc_type_tbl(&self, t: &Type, bd: &BanDoKieu) -> bool {
        self.so_duoc_sau(t, bd, &mut Vec::new(), false)
    }

    fn so_duoc_sau(
        &self,
        t: &Type,
        bd: &BanDoKieu,
        da: &mut Vec<(u8, u32)>,
        allow_generic: bool,
    ) -> bool {
        match t {
            Type::Float | Type::Fn(..) | Type::DynTrait(_) => false,
            Type::List(a) | Type::Set(a) | Type::Opt(a) | Type::Stream(a) => {
                self.so_duoc_sau(a, bd, da, allow_generic)
            }
            Type::Map(a, b) | Type::Result(a, b) => {
                self.so_duoc_sau(a, bd, da, allow_generic)
                    && self.so_duoc_sau(b, bd, da, allow_generic)
            }
            Type::TypeRef { name, args } => match name.as_str() {
                "cap" | "Chan" | "Task" | "ref" | "weak" | "stream" => false,
                "tuple" => args
                    .iter()
                    .all(|a| self.so_duoc_sau(a, bd, da, allow_generic)),
                _ if args.is_empty() => allow_generic,
                _ => args
                    .iter()
                    .all(|a| self.so_duoc_sau(a, bd, da, allow_generic)),
            },
            Type::Record(id) => {
                if da.contains(&(0, id.0)) {
                    return true;
                }
                da.push((0, id.0));
                let ok = self
                    .rec_fields_bd(*id, bd)
                    .map(|fs| {
                        fs.iter()
                            .all(|(_, ft)| self.so_duoc_sau(ft, bd, da, allow_generic))
                    })
                    .unwrap_or(true);
                da.pop();
                ok
            }
            Type::Enum(id) => {
                if da.contains(&(1, id.0)) {
                    return true;
                }
                da.push((1, id.0));
                let ok = self
                    .enum_info_bd(*id, bd)
                    .map(|(_, vs)| {
                        vs.iter().all(|(_, fs)| {
                            fs.iter()
                                .all(|(_, ft)| self.so_duoc_sau(ft, bd, da, allow_generic))
                        })
                    })
                    .unwrap_or(true);
                da.pop();
                ok
            }
            _ => true,
        }
    }

    // ------------------------------------------------------------------
    // Predicate: kiểu có giá trị mặc định (Default)
    // ------------------------------------------------------------------
    pub(super) fn defaultable_type_cst(
        &self,
        t: &Type,
        bd: &BanDoKieu,
        allow_generic: bool,
        da: &mut Vec<(u8, u32)>,
    ) -> bool {
        self.defaultable_sau(t, bd, allow_generic, da)
    }

    fn defaultable_sau(
        &self,
        t: &Type,
        bd: &BanDoKieu,
        allow_generic: bool,
        da: &mut Vec<(u8, u32)>,
    ) -> bool {
        match t {
            Type::Fn(..) | Type::DynTrait(_) => false,
            Type::List(_) | Type::Set(_) | Type::Map(..) | Type::Opt(_) => true,
            Type::Result(a, b) => {
                self.defaultable_sau(a, bd, allow_generic, da)
                    || self.defaultable_sau(b, bd, allow_generic, da)
            }
            Type::TypeRef { name, args } => match name.as_str() {
                "cap" | "Chan" | "Task" | "ref" | "weak" | "stream" => false,
                "tuple" => args
                    .iter()
                    .all(|a| self.defaultable_sau(a, bd, allow_generic, da)),
                _ if args.is_empty() => allow_generic,
                _ => false,
            },
            Type::Record(id) => {
                if da.contains(&(0, id.0)) {
                    return false;
                }
                da.push((0, id.0));
                let ok = self
                    .rec_fields_bd(*id, bd)
                    .map(|fs| {
                        fs.iter()
                            .all(|(_, ft)| self.defaultable_sau(ft, bd, allow_generic, da))
                    })
                    .unwrap_or(true);
                da.pop();
                ok
            }
            Type::Enum(id) => {
                if da.contains(&(1, id.0)) {
                    return false;
                }
                da.push((1, id.0));
                let ok = self
                    .enum_info_bd(*id, bd)
                    .map(|(_, vs)| {
                        vs.iter().any(|(_, fs)| {
                            fs.iter()
                                .all(|(_, ft)| self.defaultable_sau(ft, bd, allow_generic, da))
                        })
                    })
                    .unwrap_or(false);
                da.pop();
                ok
            }
            _ => true,
        }
    }

    // ------------------------------------------------------------------
    // Dựng HIR giá trị mặc định
    // ------------------------------------------------------------------
    fn lit(kind: LitKind, text: &str, ty: Type, span: Span) -> HExpr {
        HExpr::Lit {
            lit: Lit {
                kind,
                text: text.to_string(),
            },
            ty,
            span,
        }
    }

    fn primitive_default(t: &Type, span: Span) -> Option<HExpr> {
        Some(match t {
            Type::Int => Self::lit(LitKind::Int, "0", Type::Int, span),
            Type::Float => Self::lit(LitKind::Float, "0.0", Type::Float, span),
            Type::Bool => Self::lit(LitKind::Bool, "false", Type::Bool, span),
            Type::Str => Self::lit(LitKind::Str, "\"\"", Type::Str, span),
            Type::Bytes => Self::lit(LitKind::Bytes, "b\"\"", Type::Bytes, span),
            Type::Path => Self::lit(LitKind::Path, "p\"\"", Type::Path, span),
            Type::Char => Self::lit(LitKind::Char, "'\\0'", Type::Char, span),
            Type::Size => Self::lit(LitKind::Size, "0b", Type::Size, span),
            Type::Duration => Self::lit(LitKind::Duration, "0ms", Type::Duration, span),
            Type::Percent => Self::lit(LitKind::Percent, "0pct", Type::Percent, span),
            Type::Unit => HExpr::Tuple {
                items: Vec::new(),
                ty: Type::Unit,
                span,
            },
            _ => return None,
        })
    }

    fn call_ten(name: &str, args: Vec<HExpr>, span: Span) -> HExpr {
        HExpr::Call {
            callee: Box::new(HExpr::Var {
                name: name.to_string(),
                sym: None,
                span,
            }),
            args,
            named: Vec::new(),
            span,
        }
    }

    pub(super) fn default_expr_record_cst(
        &self,
        id: u32,
        fields: &[(String, Type)],
        bd: &BanDoKieu,
        da: &mut Vec<(u8, u32)>,
        span: Span,
    ) -> Option<HExpr> {
        if da.contains(&(0, id)) {
            return None;
        }
        da.push((0, id));
        let mut out = Vec::with_capacity(fields.len());
        let mut ok = true;
        for (name, ft) in fields {
            match self.default_expr_type_cst(ft, bd, da, span) {
                Some(v) => out.push((name.clone(), v)),
                None => {
                    ok = false;
                    break;
                }
            }
        }
        da.pop();
        if !ok {
            return None;
        }
        Some(HExpr::Record {
            fields: out,
            ty: Type::Record(RecId(id)),
            span,
        })
    }

    pub(super) fn default_expr_enum_cst(
        &self,
        id: u32,
        bd: &BanDoKieu,
        da: &mut Vec<(u8, u32)>,
        span: Span,
    ) -> Option<HExpr> {
        if da.contains(&(1, id)) {
            return None;
        }
        let (ename, variants) = self.enum_info_bd(EnumId(id), bd)?;
        da.push((1, id));
        let mut out = None;
        for (vname, vfields) in &variants {
            let mut args = Vec::with_capacity(vfields.len());
            let mut ok = true;
            for (_, ft) in vfields {
                match self.default_expr_type_cst(ft, bd, da, span) {
                    Some(v) => args.push(v),
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                out = Some(HExpr::EnumLit {
                    enum_id: Some(EnumId(id)),
                    path: vec![ename.clone()],
                    variant: vname.clone(),
                    args,
                    ty: Type::Enum(EnumId(id)),
                    span,
                });
                break;
            }
        }
        da.pop();
        out
    }

    pub(super) fn default_expr_type_cst(
        &self,
        t: &Type,
        bd: &BanDoKieu,
        da: &mut Vec<(u8, u32)>,
        span: Span,
    ) -> Option<HExpr> {
        if let Some(v) = Self::primitive_default(t, span) {
            return Some(v);
        }
        match t {
            Type::List(x) => Some(HExpr::List {
                items: Vec::new(),
                elem: (**x).clone(),
                span,
            }),
            Type::Set(x) => Some(HExpr::Set {
                items: Vec::new(),
                elem: (**x).clone(),
                span,
            }),
            Type::Map(k, v) => Some(HExpr::Map {
                entries: Vec::new(),
                key: (**k).clone(),
                value: (**v).clone(),
                span,
            }),
            Type::Opt(_) => Some(HExpr::Opt {
                value: None,
                ty: t.clone(),
                span,
            }),
            Type::Result(a, b) => {
                if let Some(x) = self.default_expr_type_cst(a, bd, da, span) {
                    return Some(Self::call_ten("Ok", vec![x], span));
                }
                if let Some(x) = self.default_expr_type_cst(b, bd, da, span) {
                    return Some(Self::call_ten("Err", vec![x], span));
                }
                None
            }
            Type::Record(id) => {
                let fs = self.rec_fields_bd(*id, bd)?;
                self.default_expr_record_cst(id.0, &fs, bd, da, span)
            }
            Type::Enum(id) => self.default_expr_enum_cst(id.0, bd, da, span),
            Type::TypeRef { name, args } if name == "tuple" => {
                let mut items = Vec::with_capacity(args.len());
                for a in args {
                    items.push(self.default_expr_type_cst(a, bd, da, span)?);
                }
                Some(HExpr::Tuple {
                    items,
                    ty: t.clone(),
                    span,
                })
            }
            _ => None,
        }
    }

    pub(super) fn default_expr_type_tbl(
        &self,
        t: &Type,
        bd: &BanDoKieu,
        da: &mut Vec<(u8, u32)>,
        span: Span,
    ) -> Option<HExpr> {
        if let Some(v) = Self::primitive_default(t, span) {
            return Some(v);
        }
        match t {
            Type::List(x) => Some(HExpr::List {
                items: Vec::new(),
                elem: (**x).clone(),
                span,
            }),
            Type::Set(x) => Some(HExpr::Set {
                items: Vec::new(),
                elem: (**x).clone(),
                span,
            }),
            Type::Map(k, v) => Some(HExpr::Map {
                entries: Vec::new(),
                key: (**k).clone(),
                value: (**v).clone(),
                span,
            }),
            Type::Opt(_) => Some(HExpr::Opt {
                value: None,
                ty: t.clone(),
                span,
            }),
            Type::Result(a, b) => {
                if let Some(x) = self.default_expr_type_tbl(a, bd, da, span) {
                    return Some(Self::call_ten("Ok", vec![x], span));
                }
                if let Some(x) = self.default_expr_type_tbl(b, bd, da, span) {
                    return Some(Self::call_ten("Err", vec![x], span));
                }
                None
            }
            Type::Record(id) => {
                if da.contains(&(0, id.0)) {
                    return None;
                }
                da.push((0, id.0));
                let fs = self
                    .rec_fields_bd(*id, bd)
                    .or_else(|| {
                        self.tbl.rec(*id).map(|r| {
                            r.fields
                                .iter()
                                .map(|f| (f.name.clone(), f.ty.clone()))
                                .collect()
                        })
                    })
                    .unwrap_or_default();
                let mut out = Vec::with_capacity(fs.len());
                let mut ok = true;
                for (name, ft) in fs {
                    match self.default_expr_type_tbl(&ft, bd, da, span) {
                        Some(v) => out.push((name, v)),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                da.pop();
                if ok {
                    Some(HExpr::Record {
                        fields: out,
                        ty: Type::Record(*id),
                        span,
                    })
                } else {
                    None
                }
            }
            Type::Enum(id) => {
                if da.contains(&(1, id.0)) {
                    return None;
                }
                let (ename, variants) = self.enum_info_bd(*id, bd)?;
                da.push((1, id.0));
                let mut out = None;
                for (vname, vfields) in &variants {
                    let mut args = Vec::with_capacity(vfields.len());
                    let mut ok = true;
                    for (_, ft) in vfields {
                        match self.default_expr_type_tbl(ft, bd, da, span) {
                            Some(v) => args.push(v),
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        out = Some(HExpr::EnumLit {
                            enum_id: Some(*id),
                            path: vec![ename.clone()],
                            variant: vname.clone(),
                            args,
                            ty: Type::Enum(*id),
                            span,
                        });
                        break;
                    }
                }
                da.pop();
                out
            }
            Type::TypeRef { name, args } if name == "tuple" => {
                let mut items = Vec::with_capacity(args.len());
                for a in args {
                    items.push(self.default_expr_type_tbl(a, bd, da, span)?);
                }
                Some(HExpr::Tuple {
                    items,
                    ty: t.clone(),
                    span,
                })
            }
            _ => None,
        }
    }

    // ------------------------------------------------------------------
    // Descriptor thứ tự biến thể enum cho `$derive:cmp`
    // ------------------------------------------------------------------
    pub(super) fn desc_enum_cst(&self, seeds: &[Type], bd: &BanDoKieu) -> String {
        let mut ds: Vec<(String, Vec<String>)> = Vec::new();
        let mut da: Vec<(u8, u32)> = Vec::new();
        for t in seeds {
            self.gom_enum_cst(t, bd, &mut da, &mut ds);
        }
        Self::ma_hoa_desc(&mut ds)
    }

    pub(super) fn desc_enum_tbl(&self, seeds: &[Type], bd: &BanDoKieu) -> String {
        let mut ds: Vec<(String, Vec<String>)> = Vec::new();
        let mut da: Vec<(u8, u32)> = Vec::new();
        for t in seeds {
            self.gom_enum_tbl(t, bd, &mut da, &mut ds);
        }
        Self::ma_hoa_desc(&mut ds)
    }

    fn ma_hoa_desc(ds: &mut Vec<(String, Vec<String>)>) -> String {
        ds.sort_by(|a, b| a.0.cmp(&b.0));
        ds.dedup_by(|a, b| a.0 == b.0);
        ds.iter()
            .map(|(n, vs)| format!("{n}={}", vs.join(",")))
            .collect::<Vec<_>>()
            .join(";")
    }

    fn gom_enum_cst(
        &self,
        t: &Type,
        bd: &BanDoKieu,
        da: &mut Vec<(u8, u32)>,
        ds: &mut Vec<(String, Vec<String>)>,
    ) {
        match t {
            Type::List(a) | Type::Set(a) | Type::Opt(a) | Type::Stream(a) => {
                self.gom_enum_cst(a, bd, da, ds)
            }
            Type::Map(a, b) | Type::Result(a, b) => {
                self.gom_enum_cst(a, bd, da, ds);
                self.gom_enum_cst(b, bd, da, ds);
            }
            Type::TypeRef { args, .. } => {
                for a in args {
                    self.gom_enum_cst(a, bd, da, ds);
                }
            }
            Type::Record(id) => {
                if da.contains(&(0, id.0)) {
                    return;
                }
                da.push((0, id.0));
                if let Some(fs) = self.rec_fields_bd(*id, bd) {
                    for (_, ft) in &fs {
                        self.gom_enum_cst(ft, bd, da, ds);
                    }
                }
                da.pop();
            }
            Type::Enum(id) => {
                if da.contains(&(1, id.0)) {
                    return;
                }
                da.push((1, id.0));
                if let Some((name, vs)) = self.enum_info_bd(*id, bd) {
                    ds.push((
                        name,
                        vs.iter().map(|(vn, _)| vn.clone()).collect::<Vec<_>>(),
                    ));
                    for (_, fs) in &vs {
                        for (_, ft) in fs {
                            self.gom_enum_cst(ft, bd, da, ds);
                        }
                    }
                }
                da.pop();
            }
            _ => {}
        }
    }

    fn gom_enum_tbl(
        &self,
        t: &Type,
        bd: &BanDoKieu,
        da: &mut Vec<(u8, u32)>,
        ds: &mut Vec<(String, Vec<String>)>,
    ) {
        match t {
            Type::List(a) | Type::Set(a) | Type::Opt(a) | Type::Stream(a) => {
                self.gom_enum_tbl(a, bd, da, ds)
            }
            Type::Map(a, b) | Type::Result(a, b) => {
                self.gom_enum_tbl(a, bd, da, ds);
                self.gom_enum_tbl(b, bd, da, ds);
            }
            Type::TypeRef { args, .. } => {
                for a in args {
                    self.gom_enum_tbl(a, bd, da, ds);
                }
            }
            Type::Record(id) => {
                if da.contains(&(0, id.0)) {
                    return;
                }
                da.push((0, id.0));
                if let Some(fs) = self.rec_fields_bd(*id, bd) {
                    for (_, ft) in &fs {
                        self.gom_enum_tbl(ft, bd, da, ds);
                    }
                }
                da.pop();
            }
            Type::Enum(id) => {
                if da.contains(&(1, id.0)) {
                    return;
                }
                da.push((1, id.0));
                if let Some((name, vs)) = self.enum_info_bd(*id, bd) {
                    ds.push((
                        name,
                        vs.iter().map(|(vn, _)| vn.clone()).collect::<Vec<_>>(),
                    ));
                    for (_, fs) in &vs {
                        for (_, ft) in fs {
                            self.gom_enum_tbl(ft, bd, da, ds);
                        }
                    }
                }
                da.pop();
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------
    // Sinh phương thức `default` / `cmp` / `hash`
    // ------------------------------------------------------------------
    pub(super) fn sinh_default(
        &mut self,
        ty: Type,
        ten: &str,
        value: HExpr,
        span: Span,
    ) -> Option<HFn> {
        let ret = ty.clone();
        self.sinh_pt(
            &ty,
            PtSinh {
                ten,
                ten_pt: "default",
                trait_: Some("Default"),
                ret,
                tham: Vec::new(),
                span,
            },
            move |_ids| {
                vec![HStmt::Return {
                    value: Some(value),
                    span,
                }]
            },
        )
    }

    pub(super) fn sinh_cmp(&mut self, ty: Type, ten: &str, desc: &str, span: Span) -> Option<HFn> {
        let desc = desc.to_string();
        self.sinh_pt(
            &ty,
            PtSinh {
                ten,
                ten_pt: "cmp",
                trait_: Some("Ord"),
                ret: Type::Int,
                tham: vec![("self", ty.clone()), ("other", ty.clone())],
                span,
            },
            move |ids| {
                let me = HExpr::Var {
                    name: "self".into(),
                    sym: Some(ids[0]),
                    span,
                };
                let other = HExpr::Var {
                    name: "other".into(),
                    sym: Some(ids[1]),
                    span,
                };
                let d = HExpr::Lit {
                    lit: Lit {
                        kind: LitKind::Str,
                        text: format!("{desc:?}"),
                    },
                    ty: Type::Str,
                    span,
                };
                let call = HExpr::Call {
                    callee: Box::new(HExpr::Var {
                        name: "$derive:cmp".into(),
                        sym: None,
                        span,
                    }),
                    args: vec![me, other, d],
                    named: Vec::new(),
                    span,
                };
                vec![HStmt::Return {
                    value: Some(call),
                    span,
                }]
            },
        )
    }

    pub(super) fn sinh_hash(&mut self, ty: Type, ten: &str, span: Span) -> Option<HFn> {
        self.sinh_pt(
            &ty,
            PtSinh {
                ten,
                ten_pt: "hash",
                trait_: Some("Hash"),
                ret: Type::Int,
                tham: vec![("self", ty.clone())],
                span,
            },
            move |ids| {
                let me = HExpr::Var {
                    name: "self".into(),
                    sym: Some(ids[0]),
                    span,
                };
                let call = HExpr::Call {
                    callee: Box::new(HExpr::Var {
                        name: "$derive:hash".into(),
                        sym: None,
                        span,
                    }),
                    args: vec![me],
                    named: Vec::new(),
                    span,
                };
                vec![HStmt::Return {
                    value: Some(call),
                    span,
                }]
            },
        )
    }
}
