// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A4** — instantiation generic record/enum + `maybe_enum_lit` của
//! `lower::expr::goi`, tách khỏi `goi.rs` để giữ tệp ≤ 1.000 dòng (**chỉ di chuyển mã**).

use super::*;

impl<'a> Lowerer<'a> {
    /// **ST-549 (#252)** — suy **instantiation** record generic từ kiểu field của literal
    /// ngay tại tầng hạ (khi không có `expect`): `Box(w: N(v:1))` ⇒ `Box[N]` thay vì rơi
    /// về base có trường `T` đã erase `{error}`. Trả `None` ⇒ giữ base (hành vi cũ) khi
    /// tham số còn ký hiệu generic, field `{error}`, thiếu tham số hoặc xung đột.
    fn suy_inst_rec_tu_truong(
        &mut self,
        base: RecId,
        fields: &mut [(String, HExpr)],
    ) -> Option<RecId> {
        let ten = self.rec_names.iter().find(|(_, b)| *b == base)?.0.clone();
        let (params, tmpl) = self
            .rec_tmpl
            .iter()
            .find(|(n, _, _)| n == &ten)
            .map(|(_, p, t)| (p.clone(), t.clone()))
            .or_else(|| {
                self.symbols
                    .rec_tmpl
                    .iter()
                    .find(|(n, _, _)| n == &ten)
                    .map(|(_, p, t)| (p.clone(), t.clone()))
            })?;
        if params.is_empty() {
            return None;
        }
        let def = self.tbl.rec(base)?.clone();
        if def.fields.len() != tmpl.len() {
            return None;
        }
        let mut binds: Vec<Option<Type>> = vec![None; params.len()];
        for (fname, fexpr) in fields.iter_mut() {
            self.suy_long_record(fexpr);
            let Some(idx) = def.fields.iter().position(|f| &f.name == fname) else {
                continue;
            };
            let Some(that) = self.kieu_item_ha(fexpr) else {
                continue;
            };
            if that.is_error_or_unknown() {
                continue;
            }
            // Xung đột cứng: `hop_generic_ha` trả false nhưng bind đầu vẫn giữ —
            // instantiation cụ thể để tyck chối field lệch (không rơi base erase).
            self.hop_generic_ha(&tmpl[idx], &that, &params, &mut binds);
        }
        self.chot_inst_rec(&ten, base, binds)
    }

    /// **ST-549** — như [`Self::suy_inst_rec_tu_truong`] cho biến thể enum positional.
    fn suy_inst_enum_tu_bien(
        &mut self,
        eid: EnumId,
        variant: &str,
        args: &mut [HExpr],
    ) -> Option<EnumId> {
        let ten = self.enum_names.iter().find(|(_, id)| *id == eid)?.0.clone();
        let (params, vs) = self
            .enum_tmpl
            .iter()
            .find(|(n, _, _)| n == &ten)
            .map(|(_, p, v)| (p.clone(), v.clone()))
            .or_else(|| {
                self.symbols
                    .enum_tmpl
                    .iter()
                    .find(|(n, _, _)| n == &ten)
                    .map(|(_, p, v)| (p.clone(), v.clone()))
            })?;
        if params.is_empty() {
            return None;
        }
        let tmpl = vs.iter().find(|(n, _)| n == variant)?.1.clone();
        if tmpl.len() != args.len() {
            return None;
        }
        let mut binds: Vec<Option<Type>> = vec![None; params.len()];
        for (mau, that) in tmpl.iter().zip(args.iter_mut()) {
            self.suy_long_record(that);
            let Some(ty) = self.kieu_item_ha(that) else {
                continue;
            };
            if ty.is_error_or_unknown() {
                continue;
            }
            self.hop_generic_ha(mau, &ty, &params, &mut binds);
        }
        let args = self.chot_args_inst(binds)?;
        self.inst_enum(&ten, eid, args)
    }

    /// **ST-549** — literal record generic lồng chưa có instantiation: suy & ghi đè `ty`
    /// trước khi outer unify đọc `kieu_item_ha`.
    fn suy_long_record(&mut self, e: &mut HExpr) {
        if let HExpr::Record { fields, ty, .. } = e {
            if let Type::Record(id) = *ty {
                if self.tbl.rec_inst_of(id).is_none() {
                    if let Some(fid) = self.suy_inst_rec_tu_truong(id, fields) {
                        *ty = Type::Record(fid);
                    }
                }
            }
        }
    }

    /// **ST-549** — hợp nhất kiểu template `mau` với kiểu thật `that`, buộc tham số
    /// generic theo vị trí; trả `false` khi ràng buộc xung đột (fallback base).
    fn hop_generic_ha(
        &self,
        mau: &Type,
        that: &Type,
        params: &[String],
        binds: &mut [Option<Type>],
    ) -> bool {
        match mau {
            Type::TypeRef { name, args } if args.is_empty() => {
                if let Some(i) = params.iter().position(|p| p == name) {
                    match &binds[i] {
                        None => {
                            binds[i] = Some(that.clone());
                            true
                        }
                        Some(cur) => match (cur, that) {
                            // Literal `int` ở vị trí `float` (như tyck §3.5): nâng bind.
                            (Type::Int, Type::Float) => {
                                binds[i] = Some(Type::Float);
                                true
                            }
                            (Type::Float, Type::Int) => true,
                            // Xung đột cứng: giữ bind đầu để instantiation còn kiểu
                            // cụ thể — tyck sẽ chối đúng field lệch (không fallback base).
                            _ => self.khop_exact_ha(cur, that, 0),
                        },
                    }
                } else {
                    match that {
                        Type::TypeRef { name: n2, args: a2 } if n2 == name => {
                            args.len() == a2.len()
                                && args
                                    .iter()
                                    .zip(a2)
                                    .all(|(x, y)| self.hop_generic_ha(x, y, params, binds))
                        }
                        // Kiểu cụ thể không phải param: để tyck phán, không chặn suy.
                        _ => true,
                    }
                }
            }
            Type::Error | Type::Unknown => true,
            Type::List(x) | Type::Set(x) | Type::Stream(x) | Type::Opt(x) => match that {
                Type::List(y) | Type::Set(y) | Type::Stream(y) | Type::Opt(y) => {
                    self.hop_generic_ha(x, y, params, binds)
                }
                _ => true,
            },
            Type::Map(k, v) => match that {
                Type::Map(k2, v2) => {
                    self.hop_generic_ha(k, k2, params, binds)
                        && self.hop_generic_ha(v, v2, params, binds)
                }
                _ => true,
            },
            Type::Result(a, b) => match that {
                Type::Result(a2, b2) => {
                    self.hop_generic_ha(a, a2, params, binds)
                        && self.hop_generic_ha(b, b2, params, binds)
                }
                _ => true,
            },
            Type::TypeRef { name, args } => match that {
                Type::TypeRef { name: n2, args: a2 } if n2 == name && args.len() == a2.len() => {
                    args.iter()
                        .zip(a2)
                        .all(|(x, y)| self.hop_generic_ha(x, y, params, binds))
                }
                _ => true,
            },
            _ => true,
        }
    }

    fn chot_args_inst(&self, binds: Vec<Option<Type>>) -> Option<Vec<Type>> {
        let args: Vec<Type> = binds.into_iter().collect::<Option<_>>()?;
        if args
            .iter()
            .any(|a| self.chua_tham_so_kieu(a) || a.is_error_or_unknown())
        {
            return None;
        }
        Some(args)
    }

    fn chot_inst_rec(&mut self, ten: &str, base: RecId, binds: Vec<Option<Type>>) -> Option<RecId> {
        let args = self.chot_args_inst(binds)?;
        self.inst_rec(ten, base, args)
    }

    /// **VD-263** — chọn `RecId` **instantiation** khi kiểu mong đợi là `Type::Record(id)` cùng
    /// họ tên với bản khai báo `base`; ngược lại giữ `base`.
    pub(super) fn rec_inst_theo(&self, base: RecId, expect: Option<&Type>) -> RecId {
        let Some(Type::Record(id)) = expect.map(bo_opt) else {
            return base;
        };
        let Some((ten_inst, _)) = self.tbl.rec_inst_of(*id) else {
            return base;
        };
        let Some((ten_base, _)) = self.rec_names.iter().find(|(_, b)| *b == base) else {
            return base;
        };
        if ten_inst == ten_base {
            *id
        } else {
            base
        }
    }

    /// Như [`Lowerer::rec_inst_theo`] cho enum.
    pub(super) fn enum_inst_theo(&self, base: EnumId, expect: Option<&Type>) -> EnumId {
        let Some(Type::Enum(id)) = expect.map(bo_opt) else {
            return base;
        };
        let Some((ten_inst, _)) = self.tbl.enum_inst_of(*id) else {
            return base;
        };
        let Some((ten_base, _)) = self.enum_names.iter().find(|(_, b)| *b == base) else {
            return base;
        };
        if ten_inst == ten_base {
            *id
        } else {
            base
        }
    }

    /// **ST-817** — như [`Lowerer::lower_args_expect`] nhưng chèn `lhs` của pipe vào **vị trí
    /// placeholder `_`** (hoặc đầu danh sách nếu không có `_`). Quét placeholder trên **con
    /// trực tiếp** của `Args` nên `_` lồng trong `g(_)`/`(_)` không bị nhận nhầm. Trả `None`
    /// khi có lỗi tĩnh (đã phát chẩn đoán) để caller hạ thành `HExpr::Error`.
    #[allow(clippy::type_complexity)]
    pub(crate) fn lower_args_chen_lhs(
        &mut self,
        args: &Node,
        callee: &HExpr,
        expect: Option<&Type>,
        lhs: &Node,
        span: Span,
    ) -> Option<(Vec<HExpr>, Vec<(String, HExpr)>)> {
        let (pos_expect, named_expect) = self.expect_call_args(callee, expect);
        let mut positional = Vec::new();
        let mut named: Vec<(String, HExpr)> = Vec::new();
        let mut named_idx = 0usize;
        let mut da_chen = false;
        let mut loi = false;
        for e in args.children() {
            match e.kind {
                NodeKind::NamedArg => {
                    let name = self.decl_name(e).unwrap_or_default();
                    if e.children().next().is_some_and(|c| {
                        c.kind == NodeKind::Ident && self.decl_name(c).as_deref() == Some("_")
                    }) {
                        self.diag(
                            &vis_diag::TYPE_CODES[0],
                            "placeholder `_` chỉ dùng ở đối số vị trí, không ở `--tên`",
                            e.span,
                        );
                        loi = true;
                        continue;
                    }
                    let want = named_expect
                        .iter()
                        .find(|(n, _)| n == &name)
                        .map(|(_, t)| t.clone())
                        .or_else(|| {
                            if named_expect.is_empty() {
                                pos_expect.get(named_idx).cloned()
                            } else {
                                None
                            }
                        });
                    named_idx += 1;
                    let value = e
                        .children()
                        .next()
                        .map(|c| self.lower_expr_as(c, want))
                        .unwrap_or_else(|| HExpr::Lit {
                            lit: Lit {
                                kind: LitKind::Bool,
                                text: "true".to_string(),
                            },
                            ty: Type::Bool,
                            span: e.span,
                        });
                    named.push((name, value));
                }
                _ => {
                    let la_placeholder =
                        e.kind == NodeKind::Ident && self.decl_name(e).as_deref() == Some("_");
                    if la_placeholder {
                        if da_chen {
                            self.diag(
                                &vis_diag::TYPE_CODES[0],
                                "`|>` chỉ nhận **đúng một** placeholder `_` — bỏ bớt hoặc gọi thẳng hàm",
                                e.span,
                            );
                            loi = true;
                            continue;
                        }
                        let want = pos_expect.get(positional.len()).cloned();
                        positional.push(self.lower_expr_as(lhs, want));
                        da_chen = true;
                    } else {
                        let want = pos_expect.get(positional.len()).cloned();
                        positional.push(self.lower_expr_as(e, want));
                    }
                }
            }
        }
        if loi {
            return None;
        }
        if !da_chen {
            // Không có `_`: chèn vào **đối số đầu** (giữ thứ tự eval của lời gọi thẳng).
            let want = pos_expect.first().cloned();
            let v = self.lower_expr_as(lhs, want);
            positional.insert(0, v);
        }
        let _ = span;
        Some((positional, named))
    }

    /// **VD-263** — kiểu mong đợi của từng đối số theo **hình dạng lời gọi**:
    /// `Some(x)` dưới `T?`, `Ok(x)`/`Err(e)` dưới `Result`, đối số biến thể/trường của
    /// `EnumId`/`RecId` **instantiation**. Không khớp ⇒ rỗng (hạ như cũ).
    /// **ST-823** — unit variant trần theo **kiểu đích**: `let m: Mau = Do`, `f(Do)`,
    /// `return Do`. Chỉ phân giải khi tên chưa bind (caller đã thử `resolve`), `expect` là
    /// `Enum` và khớp **đúng một** unit variant của họ enum đó (kể cả instantiation generic).
    pub(crate) fn unit_variant_theo_expect(
        &self,
        name: &str,
        span: Span,
        expect: Option<&Type>,
    ) -> Option<HExpr> {
        let Some(Type::Enum(exp_id)) = expect.map(bo_opt) else {
            return None;
        };
        let mut cands: Vec<(EnumId, usize)> = self
            .variant_index
            .iter()
            .filter(|(n, eid, idx)| {
                n == name
                    && self.enum_inst_theo(*eid, expect) == *exp_id
                    && self
                        .tbl
                        .enum_def(*eid)
                        .and_then(|d| d.variants.get(*idx))
                        .is_some_and(|v| v.fields.is_empty())
            })
            .map(|(_, eid, idx)| (*eid, *idx))
            .collect();
        cands.dedup();
        let [(base_eid, _)] = cands.as_slice() else {
            return None;
        };
        let base_eid = *base_eid;
        if self.sqlvalue_id() == Some(base_eid) && !self.sqlite_item_duoc_nhap("SqlValue") {
            return None;
        }
        let e_path = self
            .enum_names
            .iter()
            .find(|(_, id)| *id == base_eid)
            .map(|(n, _)| n.clone())?;
        Some(HExpr::EnumLit {
            enum_id: Some(*exp_id),
            path: vec![e_path],
            variant: name.to_string(),
            args: Vec::new(),
            ty: Type::Enum(*exp_id),
            span,
        })
    }

    /// **ST-868 (VD-894)** — đổi đối số `--tên` của biến thể enum sang thứ tự trường khai báo
    /// (`Shape.Circle(r: 2.0)` như ADR-024). Trả `None` nếu thiếu/thừa/trùng trường.
    fn enum_args_tu_named(
        &mut self,
        eid: EnumId,
        variant: &str,
        args: Vec<HExpr>,
        named: Vec<(String, HExpr)>,
        span: Span,
    ) -> Option<Vec<HExpr>> {
        if named.is_empty() {
            return Some(args);
        }
        let fields = self
            .tbl
            .enum_def(eid)
            .and_then(|d| d.variants.iter().find(|v| v.name == variant))
            .map(|v| v.fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>())?;
        let mut seen = std::collections::HashSet::new();
        for (n, _) in &named {
            if !fields.iter().any(|f| f == n) {
                self.diag(
                    &vis_diag::TYPE_CODES[4],
                    format!("biến thể `{variant}` không có trường `{n}`"),
                    span,
                );
                return None;
            }
            if !seen.insert(n.clone()) {
                self.diag(
                    &vis_diag::TYPE_CODES[4],
                    format!("trường `{n}` xuất hiện nhiều lần trên biến thể `{variant}`"),
                    span,
                );
                return None;
            }
        }
        let mut out = Vec::with_capacity(fields.len());
        for f in &fields {
            let Some((_, e)) = named.iter().find(|(n, _)| n == f) else {
                self.diag(
                    &vis_diag::TYPE_CODES[4],
                    format!("thiếu trường bắt buộc `{f}` của biến thể `{variant}`"),
                    span,
                );
                return None;
            };
            out.push(e.clone());
        }
        Some(out)
    }

    /// `Circle(1.0)` / `Shape.Circle(1.0)` ⇒ [`HExpr::EnumLit`] khi biến thể **đã khai**.
    pub(crate) fn maybe_enum_lit(
        &mut self,
        callee: HExpr,
        mut args: Vec<HExpr>,
        named: Vec<(String, HExpr)>,
        expect: Option<&Type>,
        span: Span,
    ) -> HExpr {
        match &callee {
            HExpr::Var { name, .. } => {
                // **R11 (VD-178)**: `U(n: 1)` — dựng bản ghi theo **tên kiểu**.
                // **ST-823**: `Config()` rỗng được phép khi **mọi** trường có default — tái dùng
                // nguyên thân điền default bên dưới; thiếu trường bắt buộc vẫn rơi về `Call` để
                // tyck giữ nguyên thông điệp VD-260.
                let rec_rid = self.rec_ten(name);
                let rec_item = rec_rid.and_then(|rid| {
                    self.items.iter().find_map(|it| match it {
                        vis_hir::hir::HItem::Rec(r) if r.id == rid => Some(r.clone()),
                        _ => None,
                    })
                });
                let duoc_rong = args.is_empty()
                    && named.is_empty()
                    && rec_item.as_ref().is_some_and(|r| {
                        !r.fields.is_empty() && r.fields.iter().all(|f| f.default.is_some())
                    });
                if !named.is_empty() || duoc_rong {
                    if name == "RowSet" && !self.sqlite_item_duoc_nhap("RowSet") {
                        // **VD-241**: `RowSet` thuộc module `std.sqlite` — dựng ngoài phạm vi ⇒
                        // lỗi biên dịch rõ ràng, không âm thầm thành tên lạ.
                        self.diag(
                            &NAME_CODES[0],
                            "không thấy tên `RowSet`: module `std/sqlite` chưa được `use`"
                                .to_string(),
                            span,
                        );
                        return HExpr::Error { span };
                    }
                    if let Some(base_rid) = self.rec_ten(name) {
                        // **VD-263**: annot `Box[int?]` ⇒ dựng bằng **id instantiation** (trường
                        // `T?` đã thay) để biên dựng nâng đúng lớp.
                        let rid = self.rec_inst_theo(base_rid, expect);
                        // **R5a (VD-178)**: trường **thiếu** lấy **giá trị mặc định** của khai báo.
                        let mut fields = named;
                        // **VD-241 §6/B-B (A0, 2026-11-19)**: trường trùng tên ⇒ lỗi biên dịch.
                        let mut seen = std::collections::HashSet::with_capacity(fields.len());
                        for (n, _) in &fields {
                            if !seen.insert(n.clone()) {
                                self.diag(
                                    &vis_diag::TYPE_CODES[4],
                                    format!(
                                        "trường `{}` xuất hiện nhiều lần trên bản ghi `{}`",
                                        n, name
                                    ),
                                    span,
                                );
                                return HExpr::Error { span };
                            }
                        }
                        if let Some(rec) = self.items.iter().find_map(|it| match it {
                            vis_hir::hir::HItem::Rec(r) if r.id == base_rid => Some(r.clone()),
                            _ => None,
                        }) {
                            for f in &rec.fields {
                                if !fields.iter().any(|(n, _)| n == &f.name) {
                                    if let Some(d) = &f.default {
                                        fields.push((f.name.clone(), d.clone()));
                                    } else {
                                        // **VD-241 §6/B-B (A0, 2026-11-19)**: trường bắt buộc thiếu ⇒ lỗi tĩnh.
                                        self.diag(
                                            &vis_diag::TYPE_CODES[4],
                                            format!(
                                                "thiếu trường bắt buộc `{}` của bản ghi `{}`",
                                                f.name, name
                                            ),
                                            span,
                                        );
                                        return HExpr::Error { span };
                                    }
                                }
                            }
                        } else if let Some(def) = self.tbl.rec(base_rid).cloned() {
                            for f in &def.fields {
                                if !fields.iter().any(|(n, _)| n == &f.name) && !f.has_default {
                                    self.diag(
                                        &vis_diag::TYPE_CODES[4],
                                        format!(
                                            "thiếu trường bắt buộc `{}` của bản ghi `{}`",
                                            f.name, name
                                        ),
                                        span,
                                    );
                                    return HExpr::Error { span };
                                }
                            }
                        }
                        // **ST-549 (#252)**: không có `expect` ⇒ suy instantiation từ
                        // kiểu các field đã hạ; `None` thì giữ base như cũ.
                        let rid = if self.tbl.rec_inst_of(rid).is_none() {
                            self.suy_inst_rec_tu_truong(base_rid, &mut fields)
                                .unwrap_or(rid)
                        } else {
                            rid
                        };
                        return HExpr::Record {
                            fields,
                            ty: Type::Record(rid),
                            span,
                        };
                    }
                }
                if let Some((_, eid, _)) = self
                    .variant_index
                    .iter()
                    .find(|(n, _, _)| n == name)
                    .cloned()
                {
                    // **VD-241**: ctor dựng sẵn của enum `SqlValue` (thuộc module `std.sqlite`)
                    // ngoài phạm vi `use std/sqlite` ⇒ **không** phân giải thành biến thể — rơi
                    // qua đường gọi hàm (báo lỗi tên), tránh âm thầm tạo `SqlValue` "miễn phí".
                    let la_sqlvalue = self.sqlvalue_id() == Some(eid);
                    if la_sqlvalue && !self.sqlite_item_duoc_nhap("SqlValue") {
                        // rơi xuống nhánh gọi hàm thường
                    } else {
                        // **VD-241 §3/T3 (A0, 2026-11-19)**: giữ **tên enum** cho `MakeEnum` — VM dựng
                        // `Value::Enum` đúng tên (ví dụ `Arr`/`Str` ⇒ `Json`), không còn tạo biệt danh
                        // `Arr.Arr` (trước đây json.encode của VM rơi vào fallback `{"variant":…}`).
                        let Some(new_args) = self.enum_args_tu_named(eid, name, args, named, span)
                        else {
                            return HExpr::Error { span };
                        };
                        args = new_args;
                        let e_path = self
                            .enum_names
                            .iter()
                            .find(|(_, id)| id == &eid)
                            .map(|(n, _)| n.clone())
                            .or_else(|| self.tbl.enum_def(eid).map(|d| d.name.clone()))
                            .unwrap_or_else(|| name.clone());
                        let mut eid = self.enum_inst_theo(eid, expect);
                        if self.tbl.enum_inst_of(eid).is_none() {
                            if let Some(id) = self.suy_inst_enum_tu_bien(eid, name, &mut args) {
                                eid = id;
                            }
                        }
                        return HExpr::EnumLit {
                            enum_id: Some(eid),
                            path: vec![e_path],
                            variant: name.clone(),
                            args,
                            ty: Type::Enum(eid),
                            span,
                        };
                    }
                }
            }
            HExpr::Field {
                base,
                name,
                optional: false,
                ..
            } => {
                if let HExpr::Var {
                    name: enum_name, ..
                } = &**base
                {
                    if let Some(eid) = self.enum_ten(enum_name) {
                        // **VD-241**: ctor có tiền tố `SqlValue.` ngoài `use std/sqlite` ⇒ từ chối.
                        if self.sqlvalue_id() == Some(eid)
                            && !self.sqlite_item_duoc_nhap("SqlValue")
                        {
                            self.diag(
                                &NAME_CODES[0],
                                "không thấy tên `SqlValue`: module `std/sqlite` chưa được `use`"
                                    .to_string(),
                                span,
                            );
                            return HExpr::Error { span };
                        }
                        let e_ten = self
                            .tbl
                            .enum_def(eid)
                            .map(|d| d.name.clone())
                            .unwrap_or_else(|| enum_name.clone());
                        let Some(new_args) = self.enum_args_tu_named(eid, name, args, named, span)
                        else {
                            return HExpr::Error { span };
                        };
                        args = new_args;
                        let mut eid = self.enum_inst_theo(eid, expect);
                        if self.tbl.enum_inst_of(eid).is_none() {
                            if let Some(id) = self.suy_inst_enum_tu_bien(eid, name, &mut args) {
                                eid = id;
                            }
                        }
                        return HExpr::EnumLit {
                            enum_id: Some(eid),
                            path: vec![e_ten],
                            variant: name.clone(),
                            args,
                            ty: Type::Enum(eid),
                            span,
                        };
                    }
                }
            }
            _ => {}
        }
        HExpr::Call {
            callee: Box::new(callee),
            args,
            named,
            span,
        }
    }
}
