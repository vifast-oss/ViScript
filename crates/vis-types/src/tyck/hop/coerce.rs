// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A1** — tự nâng (`coerce`), kiểu-cuối, literal.

use super::{than_truc_tiep, truc_tiep_mo_rong};
use crate::tyck::*;

impl<'a> Checker<'a> {
    pub(crate) fn coerce(&mut self, from: &Type, to: &Type, span: Span, what: &str) -> bool {
        // ST-13b (mục 1): khối phân kỳ (`never`) nhận mọi kiểu — không có giá trị để sai kiểu.
        if matches!(from, Type::Never) || matches!(to, Type::Never) {
            return true;
        }
        // **ST-546 (soundness)**: cùng họ generic nhưng đối số khác nhau (vd `Hop[M]` → `Hop[dyn Base]`)
        // phải bị chối. Trước đây `chuan` hạ cả hai về bản gốc, trường generic đã erase `{error}`
        // nên `same` wildcard nhận bừa ⇒ check xanh, chạy trap `VS0501`.
        let generic_lech = match (self.generic_family(from), self.generic_family(to)) {
            // Bỏ qua `a.0/b.0`: cùng họ có thể đến từ `TypeRef{Box,[M]}` (generic fn)
            // và `Record(inst Box[dyn])` (annotation) — tên + arity mới là chuẩn so.
            (Some(a), Some(b)) if a.1 == b.1 && a.2.len() == b.2.len() => {
                !a.2.iter().zip(b.2.iter()).all(|(x, y)| self.same(x, y))
            }
            _ => false,
        };
        if generic_lech {
            let msg = format!(
                "{what}: đối số generic khác nhau — cần `{}`, được `{}`",
                self.types.show(to),
                self.types.show(from)
            );
            self.diag_msg(
                MISMATCH,
                msg,
                span,
                vis_diag::MsgId::TypeMismatch,
                vec![ctx_en(what), self.types.show(to), self.types.show(from)],
            );
            return false;
        }
        let (from, to) = (&self.chuan(from), &self.chuan(to));
        if self.same(from, to) {
            return true;
        }
        // ST-412c (ADR-014 Pha 3B): ép T -> dyn Trait / list[T] -> list[dyn Trait].
        if let Type::DynTrait(tr) = to {
            if self.thoa_dyn_trait(from, tr) {
                return true;
            }
        }
        if let (Type::List(a), Type::List(b)) = (from, to) {
            if let Type::DynTrait(tr) = b.as_ref() {
                if self.thoa_dyn_trait(a, tr) {
                    return true;
                }
            }
        }
        // **VD-241 §3 (A0)**: nâng **một lớp** duy nhất ở chuyển đổi annot/đối số/return;
        // `T??` = `Option[Option[T]]`; chấp nhận khi lõi khớp, đích ≥ 1 lớp `Opt`,
        // `from_layers == to_layers - 1`.
        let mut from_peel = from;
        let mut from_layers = 0usize;
        while let Type::Opt(inner) = from_peel {
            from_layers += 1;
            from_peel = inner;
        }
        let mut to_peel = to;
        let mut to_layers = 0usize;
        while let Type::Opt(inner) = to_peel {
            to_layers += 1;
            to_peel = inner;
        }
        if to_layers >= 1 && from_layers == to_layers - 1 && self.same(from_peel, to_peel) {
            return true;
        }
        // ST-516 (#238): container lồng chỉ khác nhau ở lá dyn theo chiều
        // tổ tiên (map/Opt/Result/list lồng) — `same` giữ nguyên ở trên.
        if self.dyn_upcast_ok(from, to) {
            return true;
        }
        // ST-12b (BLOCKER #2): **không** nâng `int → float` đại trà — chỉ literal số nguyên
        // (§3.5). Việc nâng literal do `coerce_e` quyết định theo biểu thức nguồn.
        let msg = format!(
            "{what}: cần `{}`, được `{}`",
            self.types.show(to),
            self.types.show(from)
        );
        self.diag_msg(
            MISMATCH,
            msg,
            span,
            vis_diag::MsgId::TypeMismatch,
            vec![ctx_en(what), self.types.show(to), self.types.show(from)],
        );
        false
    }

    /// **R17 (VD-178)**: điều kiện `if`/`while` chỉ `bool`; list/map/str ⇒ gợi ý `.is_empty()`.
    pub(crate) fn coerce_cond(&mut self, e: &HExpr, t: &Type, what: &str) -> bool {
        if matches!(t, Type::List(_) | Type::Set(_) | Type::Map(..) | Type::Str) {
            let ten = match e {
                HExpr::Var { name, .. } => name.clone(),
                _ => "xs".to_string(),
            };
            // **ST-686 (VD-738)**: nêu **cả hai** chiều — `if xs:` cần `not xs.is_empty()`,
            // còn `if not xs:` cần `xs.is_empty()`; trước đây gợi ý thiếu `not` nên sai nghĩa.
            let got = self.show(t);
            let msg = format!(
                "{what}: cần `bool`, được `{got}` — gợi ý: `not {ten}.is_empty()` (khác rỗng) hoặc `{ten}.is_empty()` (rỗng)"
            );
            self.diag_msg(
                MISMATCH,
                msg,
                e.span(),
                vis_diag::MsgId::TypeMismatch,
                vec![ctx_en(what), "bool".to_string(), got],
            );
            return false;
        }
        self.coerce(t, &Type::Bool, e.span(), what)
    }

    /// Ép kiểu **có biết biểu thức nguồn**: chỉ nâng `int → float` khi nguồn là **literal** số
    /// nguyên (§3.5, ngoại lệ duy nhất của "không chuyển đổi ngầm").
    /// **ST-514 lát B′ return**: `coerce_e` có cổng đích tường minh — `dest_raw` là
    /// kiểu đích **khai báo gốc** (chưa erase) để cổng chặt ghi ngược id cho trường
    /// generic `Var`/`Call` mang `{error}` ở lớp đã xoá nhưng khớp `args[pos]` gốc.
    pub(crate) fn coerce_e_dest(
        &mut self,
        e: &HExpr,
        from: &Type,
        to: &Type,
        dest_raw: Option<&Type>,
        what: &str,
    ) -> bool {
        let gate = dest_raw.and_then(|d| self.trich_dest(d));
        self.coerce_e_g(e, from, to, what, gate)
    }

    /// Trích `(base, args)` từ kiểu đích khai báo gốc: bóc mọi lớp `Opt`, rồi
    /// `TypeRef` đã khai ⇒ base + args gốc; `Record(inst)` ⇒ base + args instantiation.
    pub(super) fn trich_dest(&self, dest: &Type) -> Option<(RecId, Vec<Type>)> {
        let mut t = dest.clone();
        loop {
            match &t {
                Type::Opt(inner) => t = (**inner).clone(),
                Type::TypeRef { name, args }
                    if (name == "Opt" || name == "Option") && args.len() == 1 =>
                {
                    t = args[0].clone();
                }
                _ => break,
            }
        }
        match t {
            Type::TypeRef { name, args } => self.types.find_rec_base(&name).map(|id| (id, args)),
            Type::Record(id) => match self.types.rec_inst_of(id) {
                Some((n, args)) => {
                    let args = args.clone();
                    self.types.find_rec_base(n).map(|b| (b, args))
                }
                None => Some((id, Vec::new())),
            },
            _ => None,
        }
    }

    /// **ST-514 #223**: cổng kiểu-cuối — ép biên thành công nhờ wildcard `{error}`
    /// của `same` nhưng kiểu nguồn còn `{error}` lồng ở phần tử cuối mà không có
    /// nguồn generic (`co_gen`), không sinh từ rỗng (`rong`, A1), và đích không tự
    /// gánh `{error}` ⇒ `VS0412` gợi ý chú thích tại điểm khai báo.
    /// **ST-515 #242**: vế hai `(pat_ban && chua_error_bat_ky(from))` waive
    /// `truc_tiep` theo provenance — biểu thức chứa biến trích `{error}` trần
    /// từ pattern chưa suy (`pat_err_sym`) thì trần cũng bẩn; vế một giữ nguyên.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn kiem_kieu_cuoi(
        &mut self,
        ok: bool,
        from: &Type,
        to: &Type,
        co_gen: bool,
        rong: bool,
        pat_ban: bool,
        truc_tiep: bool,
        span: Span,
        what: &str,
    ) -> bool {
        // **ST-515e C3**: trần `Unknown` vào đích `Opt` là đường nâng `T → T?`
        // hợp lệ (vd thân lambda `fn(x) -> int?` trả tham số chưa chú thích) —
        // chỉ tha riêng trần-Unknown vào `Opt`, trần vào đích cụ thể vẫn bắt.
        // **ST-515f (N1)**: trần `Unknown` là *chưa suy* (khác `{error}` phục
        // hồi sau lỗi) nên bắt ở mọi biên có chú thích bất kể dạng biểu-thức —
        // không cho "rửa qua lời gọi" (`let w: int = f("s")` với `f` chưa chú
        // thích) lọt như lỗ hổng cũ của đường `{error}`.
        let tha_opt = matches!(from, Type::Unknown) && matches!(to, Type::Opt(_));
        let ban_long = !tha_opt
            && ((truc_tiep && self.chua_error_long(from))
                || matches!(from, Type::Unknown)
                || self.chua_unknown_long(from));
        // **ST-517 #245 R1**: `pat_ban` (biên đọc cờ arm-local đã restore env) là đủ
        // khi biên mang **giá trị thật** — `from` phía trên là kiểu *hợp nhất* đã
        // rửa sạch (vd `int`), không còn phản ánh Var trần trong nhánh. Biên `()`
        // (thân chỉ in ấn / `return` trần) không mang giá trị nên giữ luật cũ để
        // không chặn oan `print(x)` không chú thích (hợp đồng #242).
        let ban_pat =
            pat_ban && (!matches!(from, Type::Unit | Type::Never) || self.chua_error_bat_ky(from));
        if ok && (ban_long || ban_pat) && !co_gen && !rong && !self.chua_error_bat_ky(to) {
            self.diag(
                MISMATCH,
                format!(
                    "{what}: kiểu cuối còn chứa `{{error}}` (được `{}`) — phần tử chưa suy được kiểu và không suy từ tham số generic; chú thích kiểu tường minh tại điểm khai báo hoặc điền phần tử cụ thể",
                    self.types.show(from)
                ),
                span,
            );
            false
        } else {
            ok
        }
    }

    /// Wrapper A (#223): base `coerce_e`, nguồn là biểu thức.
    pub(crate) fn coerce_cuoi(&mut self, e: &HExpr, from: &Type, to: &Type, what: &str) -> bool {
        let ok = self.coerce_e(e, from, to, what);
        let (cg, cr, mut cp) = (
            self.expr_co_gen(e),
            self.expr_rong_sym(e),
            self.expr_pat_err(e),
        );
        // **ST-517 #245 R1**: đuôi match/if có arm-local bẩn đã restore env — đọc scratch.
        if matches!(e, HExpr::If { .. } | HExpr::Match { .. }) {
            cp |= std::mem::take(&mut self.arm_pat_ban);
        }
        let from_hieu = self.bo_phantom_kieu(e, from, to);
        let truc = truc_tiep_mo_rong(e);
        self.kiem_kieu_cuoi(ok, &from_hieu, to, cg, cr, cp, truc, e.span(), what)
    }

    /// Wrapper A ép buộc cổng (#223): biên khai báo trường (`with`) luôn áp cổng
    /// kiểu-cuối bất kể hình dạng biểu thức trường — đích là kiểu trường đã khai.
    pub(crate) fn coerce_cuoi_bat(
        &mut self,
        e: &HExpr,
        from: &Type,
        to: &Type,
        what: &str,
    ) -> bool {
        let ok = self.coerce_e(e, from, to, what);
        let (cg, cr, mut cp) = (
            self.expr_co_gen(e),
            self.expr_rong_sym(e),
            self.expr_pat_err(e),
        );
        if matches!(e, HExpr::If { .. } | HExpr::Match { .. }) {
            cp |= std::mem::take(&mut self.arm_pat_ban);
        }
        let from_hieu = self.bo_phantom_kieu(e, from, to);
        self.kiem_kieu_cuoi(ok, &from_hieu, to, cg, cr, cp, true, e.span(), what)
    }

    /// Wrapper B (#223): base `coerce_e_dest`; `co_gen_opt` = cờ capture ở đuôi thân.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn coerce_e_dest_cuoi(
        &mut self,
        e: &HExpr,
        from: &Type,
        to: &Type,
        dest_raw: Option<&Type>,
        what: &str,
        co_gen_opt: Option<bool>,
        pat_opt: Option<bool>,
    ) -> bool {
        let ok = self.coerce_e_dest(e, from, to, dest_raw, what);
        let cg = co_gen_opt.unwrap_or_else(|| self.expr_co_gen(e));
        let mut cp = pat_opt.unwrap_or_else(|| self.expr_pat_err(e));
        if matches!(e, HExpr::If { .. } | HExpr::Match { .. }) {
            cp |= std::mem::take(&mut self.arm_pat_ban);
        }
        let from_hieu = self.bo_phantom_kieu(e, from, to);
        let truc = truc_tiep_mo_rong(e);
        self.kiem_kieu_cuoi(
            ok,
            &from_hieu,
            to,
            cg,
            self.expr_rong_sym(e),
            cp,
            truc,
            e.span(),
            what,
        )
    }

    /// Wrapper C (#223): base `coerce` thẳng; **ST-514m**: áp phantom khi có biểu
    /// thức đi kèm (đối số/biến-thể truyền kiểu thật từng đối số) như wrapper A/B.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn coerce_cuoi_thang(
        &mut self,
        from: &Type,
        to: &Type,
        expr: Option<&HExpr>,
        span: Span,
        what: &str,
        co_gen: bool,
        rong: bool,
        truc_tiep: bool,
    ) -> bool {
        let ok = self.coerce(from, to, span, what);
        let from_hieu = match expr {
            Some(e) => self.bo_phantom_kieu(e, from, to),
            None => from.clone(),
        };
        let mut cp = expr.map(|e| self.expr_pat_err(e)).unwrap_or(false);
        if expr.is_some_and(|e| matches!(e, HExpr::If { .. } | HExpr::Match { .. })) {
            cp |= std::mem::take(&mut self.arm_pat_ban);
        }
        self.kiem_kieu_cuoi(ok, &from_hieu, to, co_gen, rong, cp, truc_tiep, span, what)
    }

    /// Wrapper D (#223): đuôi thân dạng câu lệnh; cờ nguồn là giá trị đã capture.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn coerce_cuoi_st(
        &mut self,
        body: &[vis_hir::hir::HStmt],
        from: &Type,
        to: &Type,
        span: Span,
        what: &str,
        co_gen_captured: bool,
        pat_captured: bool,
    ) -> bool {
        let ok = self.coerce(from, to, span, what);
        let from_hieu: Type = self.bo_phantom_than(body, from, to);
        self.kiem_kieu_cuoi(
            ok,
            &from_hieu,
            to,
            co_gen_captured,
            self.than_rong_sym(body),
            pat_captured,
            than_truc_tiep(body),
            span,
            what,
        )
    }

    pub(crate) fn coerce_e(&mut self, e: &HExpr, from: &Type, to: &Type, what: &str) -> bool {
        self.coerce_e_g(e, from, to, what, None)
    }

    pub(super) fn coerce_e_g(
        &mut self,
        e: &HExpr,
        from: &Type,
        to: &Type,
        what: &str,
        gate: Option<(RecId, Vec<Type>)>,
    ) -> bool {
        // ST-412c: list literal -> list[dyn Trait] kiểm từng phần tử.
        if let (HExpr::List { items, .. }, Type::List(inner)) = (e, to) {
            if let Type::DynTrait(tr) = inner.as_ref() {
                let mut ok = true;
                for it in items {
                    let t = self.kiem_expr(it);
                    if !self.thoa_dyn_trait(&t, tr) {
                        self.diag(
                            MISMATCH,
                            format!(
                                "phần tử `list`: kiểu `{}` không thoả `dyn {tr}`",
                                self.show(&t)
                            ),
                            it.span(),
                        );
                        ok = false;
                    }
                }
                return ok;
            }
        }
        // **VD-238** (giữ) + **VD-241 §7**: `None` hợp lệ khi kiểu đích **ngoài cùng** là `Option`.
        if vd238::la_none_bare(e) && !vd238::la_none_dich_opt(to) {
            let to_s = self.types.show(to);
            self.diag_msg(
                MISMATCH,
                format!("`{what}`: `None` chỉ gán được cho `T?`, được `{to_s}` (VD-238)"),
                e.span(),
                vis_diag::MsgId::TypeMismatch,
                vec![ctx_en(what), to_s, "None".to_string()],
            );
            return false;
        }
        // Gợi ý cho record literal ẩn danh đi thẳng vào `dyn Trait`: literal chưa có
        // tên kiểu để dispatch, nên chỉ cách sửa là dựng bằng constructor có tên
        // hoặc gán vào biến có annot kiểu trước khi truyền.
        if let (HExpr::Record { fields, .. }, Type::DynTrait(tr), Type::Record(from_id)) =
            (e, to, from)
        {
            let la_an_danh = self
                .types
                .rec(*from_id)
                .is_some_and(|d| d.name.is_none() && d.anonymous);
            if la_an_danh && !self.thoa_dyn_trait(from, tr) {
                let mut ung_vien: Vec<(RecId, String, String)> = Vec::new();
                for (i, def) in self.types.recs().iter().enumerate() {
                    let Some(ten) = &def.name else {
                        continue;
                    };
                    if def.anonymous {
                        continue;
                    }
                    let cand = Type::Record(RecId(i as u32));
                    if self.co_impl_trait(&cand, tr) && self.same_record(*from_id, RecId(i as u32))
                    {
                        let truong: Vec<String> = def
                            .fields
                            .iter()
                            .map(|f| format!("{}: ...", f.name))
                            .collect();
                        ung_vien.push((RecId(i as u32), ten.clone(), truong.join(", ")));
                    }
                }
                // Ứng viên duy nhất + mọi trường khớp thật (không {error}, không
                // int→float): ghi ngược id rồi cho qua thay vì chỉ gợi ý.
                if ung_vien.len() == 1 {
                    let (cand_id, _, _) = ung_vien[0];
                    if let Some(def) = self.types.rec(cand_id).cloned() {
                        let da_luu = self.diags.len();
                        let mut ok_all = fields.len() == def.fields.len();
                        let mut co_loi = false;
                        if ok_all {
                            for f in &def.fields {
                                let Some((_, fe)) = fields.iter().find(|(n, _)| n == &f.name)
                                else {
                                    ok_all = false;
                                    break;
                                };
                                let vt = self.kiem_expr(fe);
                                self.diags.truncate(da_luu);
                                if vt.is_error() {
                                    co_loi = true;
                                    ok_all = false;
                                    break;
                                }
                                if !self.coerce_e(fe, &vt, &f.ty.clone(), "trường bản ghi") {
                                    return false;
                                }
                            }
                        }
                        if ok_all && !co_loi {
                            self.ghi_rec_ghi(e.span(), cand_id);
                            return true;
                        }
                    }
                }
                let goi_y = if ung_vien.len() == 1 {
                    let (_, ten, truong) = &ung_vien[0];
                    format!(
                        "dùng constructor `{ten}({truong})` hoặc gán bản ghi vào biến có annot kiểu `{ten}` trước khi truyền"
                    )
                } else {
                    format!(
                        "dùng constructor của kiểu đã cài `dyn {tr}` hoặc gán bản ghi vào biến có annot kiểu tường minh trước khi truyền"
                    )
                };
                self.diag(
                    MISMATCH,
                    format!(
                        "{what}: cần `{}`, được `{}` — gợi ý: {goi_y}",
                        self.types.show(to),
                        self.types.show(from)
                    ),
                    e.span(),
                );
                return false;
            }
        }
        if matches!((from, to), (Type::Int, Type::Float)) && vd238::is_int_lit(e) {
            return true;
        }
        // **ST-524a (VD-617)**: literal `int` vào `float?` — **đúng một lớp** `Opt`;
        // `float?? = 1` vẫn chối. Auto-lift `T → T?` của interp/codegen bọc `Some` sau đó.
        if let Type::Opt(inner) = to {
            if matches!((from, inner.as_ref()), (Type::Int, Type::Float)) && vd238::is_int_lit(e) {
                return true;
            }
        }
        // ST-35: `Or.Trai(1)` gán vào `Or[int, str]` — kiểm **đối số biến thể** theo bản
        // instantiation (bản gốc đã xoá kiểu nên không tự bắt được).
        if let (HExpr::EnumLit { variant, args, .. }, Type::Enum(inst)) = (e, to) {
            if let Some(def) = self.types.enum_def(*inst).cloned() {
                if let Some(v) = def.variants.iter().find(|v| &v.name == variant) {
                    let fields = v.fields.clone();
                    for (i, a) in args.iter().enumerate() {
                        if let Some(f) = fields.get(i) {
                            let t = self.kiem_expr(a);
                            let want = f.ty.clone();
                            if !self.coerce_e(a, &t, &want, "đối số biến thể") {
                                return false;
                            }
                        }
                    }
                    return true;
                }
            }
        }
        // Record literal ẩn danh sang đích bản ghi có tên: kiểm từng trường bằng
        // kiểu tyck suy cho biểu thức trường thay vì tin kiểu trường `{error}` do
        // tầng hạ chốt vào định nghĩa ẩn danh. Chẩn đoán từ lần kiểm lại bị cắt bỏ
        // để không trùng.
        if let (HExpr::Record { fields, .. }, Type::Record(from_id)) = (e, from) {
            let anon_def = self.types.rec(*from_id).cloned();
            let la_an_danh = anon_def
                .as_ref()
                .is_some_and(|d| d.name.is_none() && d.anonymous);
            if la_an_danh {
                let mut t_core = self.chuan(to);
                while let Type::Opt(inner) = &t_core {
                    t_core = (**inner).clone();
                }
                if let Type::Record(to_id) = &t_core {
                    if let Some(def) = self.types.rec(*to_id).cloned() {
                        if def.name.is_some()
                            && fields.len() == def.fields.len()
                            && def
                                .fields
                                .iter()
                                .all(|f| fields.iter().any(|(n, _)| n == &f.name))
                        {
                            let da_luu = self.diags.len();
                            let mut ok_all = true;
                            let mut co_truong_error = false;
                            for f in &def.fields {
                                let Some((_, fe)) = fields.iter().find(|(n, _)| n == &f.name)
                                else {
                                    ok_all = false;
                                    break;
                                };
                                let vt = self.kiem_expr(fe);
                                self.diags.truncate(da_luu);
                                if vt.is_error() {
                                    co_truong_error = true;
                                }
                                // `Opt[T]` viết tường minh lưu dạng TypeRef chưa chuẩn hoá:
                                // quy về `Type::Opt` để so với kiểu tyck suy cho `Some(…)`.
                                let want_n = match &f.ty {
                                    Type::TypeRef { name, args }
                                        if (name == "Opt" || name == "Option")
                                            && args.len() == 1 =>
                                    {
                                        Type::Opt(Box::new(args[0].clone()))
                                    }
                                    other => other.clone(),
                                };
                                if !self.coerce_e(fe, &vt, &want_n, "trường bản ghi") {
                                    return false;
                                }
                            }
                            if ok_all {
                                // B′: ghi ngược id khi không trường nào mang {error},
                                // hoặc cổng chặt: đích gốc symbolic khớp mọi trường
                                // (`af.ty == args[pos]`, base trùng, arg không lỗi) —
                                // cứu trường Var/Call generic; BinOp chạm T có
                                // `af={error}` nên không qua cổng (giữ trap, neo ở test).
                                let ghi = !co_truong_error
                                    || gate.as_ref().is_some_and(|(base, args)| {
                                        let cung_base = *base == *to_id
                                            || self
                                                .types
                                                .rec(*to_id)
                                                .and_then(|d| d.name.clone())
                                                .is_some_and(|tn| {
                                                    self.types
                                                        .rec(*base)
                                                        .and_then(|d| d.name.clone())
                                                        .as_deref()
                                                        == Some(tn.as_str())
                                                });
                                        cung_base
                                            && def.fields.iter().enumerate().all(|(idx, f)| {
                                                let Some(Some(pi)) =
                                                    self.types.rec_pos(*to_id).get(idx)
                                                else {
                                                    return false;
                                                };
                                                let Some(arg) = args.get(*pi) else {
                                                    return false;
                                                };
                                                if arg.is_error() {
                                                    return false;
                                                }
                                                match &anon_def {
                                                    Some(ad) => ad
                                                        .fields
                                                        .iter()
                                                        .find(|af| af.name == f.name)
                                                        .is_some_and(|af| &af.ty == arg),
                                                    None => false,
                                                }
                                            })
                                    });
                                if ghi {
                                    self.ghi_rec_ghi(e.span(), *to_id);
                                }
                                return true;
                            }
                        }
                    }
                }
            }
        }
        let span = e.span();
        self.coerce(from, to, span, what)
    }

    /// Ép kiểu có **cờ literal** (tầng toán tử chỉ còn kiểu + cờ).
    pub(crate) fn coerce_lit(
        &mut self,
        from: &Type,
        to: &Type,
        span: Span,
        what: &str,
        from_lit: bool,
    ) -> bool {
        if from_lit && matches!((from, to), (Type::Int, Type::Float)) {
            return true;
        }
        self.coerce(from, to, span, what)
    }

    /// Phân giải một kiểu **chú thích**: `TypeRef` chưa biết ⇒ `VS0301` (VD-43 #3).
    /// **#217**: chẩn đoán khoá xấu qua chú thích, khử trùng khi cả literal lẫn
    /// chú thích cùng sai tại một span (đường var/let resolve bằng `init.span()`).
    pub(super) fn chan_doan_khoa_neu_chua_co(&mut self, span: Span, msg: String) {
        let da_co = self.diags.iter().any(|d| {
            d.code.short == MISMATCH.short
                && d.span == span
                && d.message.contains("so sánh bằng được theo cấu trúc")
        });
        if !da_co {
            self.diag(MISMATCH, msg, span);
        }
    }
}

/// **ST-825** — ngữ cảnh `what` (tiếng Việt) → cụm tiếng Anh ổn định cho mẫu `TypeMismatch`.
/// Khoá lạ ⇒ rỗng (không dịch nửa vời); `message` tiếng Việt vẫn là fallback.
fn ctx_en(what: &str) -> String {
    match what {
        "khai báo `let`" => "let declaration",
        "khai báo `var`" => "var declaration",
        "gán" => "assignment",
        "đối số" => "argument",
        "trả về" => "return",
        "hằng" | "khởi tạo hằng" => "constant",
        "trường" => "record field",
        "phần tử" => "element",
        "giá trị trả về" => "return value",
        "`return`" => "return",
        "điều kiện `if`" => "if condition",
        "guard `if`" => "if guard",
        "trường bản ghi" => "record field",
        "đối số biến thể" => "variant argument",
        "đối số có tên" => "named argument",
        _ => "",
    }
    .to_string()
}
