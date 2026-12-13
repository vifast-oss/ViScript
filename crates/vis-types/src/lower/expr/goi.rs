// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — gọi hàm/phương thức, đối số, dispatch kiểu của `lower::expr`.

use super::*;
use vis_hir::symbols::SymKind;

mod inst;

impl<'a> Lowerer<'a> {
    /// `nilai_kiểu` cho các vị trí cần suy ra kiểu phần tử (list/map/tuple).
    pub(super) fn type_of(&self, e: &HExpr) -> Type {
        match e {
            HExpr::Lit { ty, .. }
            | HExpr::Opt { ty, .. }
            | HExpr::Record { ty, .. }
            | HExpr::Tuple { ty, .. }
            | HExpr::If { ty, .. }
            | HExpr::Match { ty, .. }
            | HExpr::EnumLit { ty, .. } => ty.clone(),
            HExpr::List { elem, .. } => Type::List(Box::new(elem.clone())),
            HExpr::Set { elem, .. } => Type::Set(Box::new(elem.clone())),
            HExpr::Map { key, value, .. } => {
                Type::Map(Box::new(key.clone()), Box::new(value.clone()))
            }
            HExpr::Lambda { params, ret, .. } => Type::Fn(
                params
                    .iter()
                    .map(|p| p.ty.clone())
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                Box::new(ret.clone()),
            ),
            // **ST-515 (#243)**: `await` suy qua `static_ty` (giữ tên bản ghi
            // trả của lời gọi async) thay vì rơi `{error}` mặc định.
            HExpr::Await { .. } => self.static_ty(e).unwrap_or(Type::Unknown),
            // **ST-515 (#244)**: `spawn` suy qua `static_ty` như `await`
            // (ra `Task[ret]`) — đường tuple/set/map/Opt trong `lower/expr.rs`
            // gọi thẳng `type_of`, không qua `static_ty` trước.
            HExpr::Spawn { .. } => self.static_ty(e).unwrap_or(Type::Unknown),
            _ => Type::Unknown,
        }
    }

    /// **ST-514 lát 2 post-pass**: kiểu tĩnh của một phần tử container — `static_ty`
    /// trước, rồi `type_of`, rồi đuôi của `if`/`match` (thử then→elifs→else, arm đầu
    /// không-lỗi). Chỉ tiêu thụ ở tầng hạ để viết lại literal int thành float khi
    /// kênh đã suy ra `Float`; không đổi chẩn đoán tyck.
    pub(super) fn kieu_item_ha(&self, e: &HExpr) -> Option<Type> {
        if let Some(t) = self.static_ty(e).filter(|t| !t.is_error_or_unknown()) {
            return Some(t);
        }
        let t = self.type_of(e);
        if !t.is_error_or_unknown() {
            return Some(t);
        }
        match e {
            HExpr::If {
                then, elifs, else_, ..
            } => self
                .kieu_duoi_stmt(then)
                .or_else(|| elifs.iter().find_map(|(_, ss)| self.kieu_duoi_stmt(ss)))
                .or_else(|| self.kieu_duoi_stmt(else_)),
            HExpr::Match { arms, .. } => arms.iter().find_map(|a| self.kieu_duoi_stmt(&a.body)),
            _ => None,
        }
    }

    fn kieu_duoi_stmt(&self, stmts: &[vis_hir::hir::HStmt]) -> Option<Type> {
        match stmts.last()? {
            vis_hir::hir::HStmt::Expr(e) => self.kieu_item_ha(e),
            vis_hir::hir::HStmt::If {
                then, elifs, else_, ..
            } => self
                .kieu_duoi_stmt(then)
                .or_else(|| elifs.iter().find_map(|(_, ss)| self.kieu_duoi_stmt(ss)))
                .or_else(|| else_.as_deref().and_then(|ss| self.kieu_duoi_stmt(ss))),
            _ => None,
        }
    }

    /// **ST-514 lát 2**: viết lại trực tiếp mọi literal `Int` trong kênh thành
    /// `Float` khi kênh đã suy ra `Float` (post-pass list/map). Text dương `2^63`
    /// decode `Err` ⇒ giữ nguyên (tyck báo `VS0104`).
    pub(super) fn viet_lai_int_float(items: &mut [HExpr]) {
        for it in items.iter_mut() {
            if let HExpr::Lit { lit, ty, .. } = it {
                if lit.kind == LitKind::Int {
                    if let Some(s2) = super::chuoi::so_nguyen_thap_phan(&lit.text) {
                        lit.kind = LitKind::Float;
                        lit.text = s2;
                        *ty = Type::Float;
                    }
                }
            }
        }
    }

    /// **ST-514 lát 2 post-pass mở rộng (nhóm suy-luận-anh-em H02/A9/A11)**: list/map
    /// không annot chứa bản ghi generic — kiểu trường `T` chỉ suy được từ phần tử
    /// anh em (`Hop[float]` đã annot, hoặc trường float của `Record(base)` đầu tiên).
    /// Rút binding `(base, param_idx) → Type` (đầu tiên thắng, như tyck suy `T`), rồi
    /// viết lại literal `Int` trực tiếp trong các trường record cùng base khi binding
    /// là `Float`. Không expect ngoài ⇒ không phụ thuộc ctx; không nới chấp nhận
    /// (binding xung đột thì tyck vẫn chối như cũ).
    pub(super) fn viet_lai_record_generic(&mut self, items: &mut [&mut HExpr]) {
        use std::collections::HashMap;
        let mut binds: HashMap<(u32, usize), Type> = HashMap::new();
        // Giai đoạn 1: rút binding từ phần tử anh em.
        for it in items.iter() {
            let Some(Type::Record(rid)) = self.kieu_item_ha(it) else {
                continue;
            };
            if let Some((bname, args)) = self.tbl.rec_inst_of(rid).cloned() {
                let Some((_, base)) = self.rec_names.iter().find(|(n, _)| n == &bname) else {
                    continue;
                };
                let base = *base;
                let Some((_, params, _)) = self.rec_tmpl.iter().find(|(n, _, _)| n == &bname)
                else {
                    continue;
                };
                for (i, a) in args.iter().enumerate().take(params.len()) {
                    binds.entry((base.0, i)).or_insert_with(|| a.clone());
                }
            } else if let HExpr::Record { fields, .. } = &**it {
                let Some(def) = self.tbl.rec(rid) else {
                    continue;
                };
                if def.fields.is_empty() {
                    continue;
                }
                let pos: Vec<Option<usize>> = self.tbl.rec_pos(rid).to_vec();
                for (fname, fexpr) in fields {
                    let Some(idx) = def.fields.iter().position(|f| &f.name == fname) else {
                        continue;
                    };
                    let Some(Some(pi)) = pos.get(idx) else {
                        continue;
                    };
                    if let Some(bt) = self.kieu_item_ha(fexpr) {
                        binds.entry((rid.0, *pi)).or_insert(bt);
                    }
                }
            }
        }
        if binds.is_empty() {
            return;
        }
        // Giai đoạn 2: viết lại literal int trong trường record cùng base.
        for it in items.iter_mut() {
            let HExpr::Record { fields, ty, .. } = &mut **it else {
                continue;
            };
            let Type::Record(rid) = ty else {
                continue;
            };
            // **ST-549**: element có thể đã mang *instantiation* (suy từ field lúc hạ);
            // quy về base để tra `pos`/định vị trường, giữ args cũ để nâng lại sau.
            let inst = self.tbl.rec_inst_of(*rid).cloned();
            let base = match &inst {
                Some((ten, _)) => self
                    .rec_names
                    .iter()
                    .find(|(n, _)| n == ten)
                    .map(|(_, b)| *b),
                None => Some(*rid),
            };
            let Some(base) = base else {
                continue;
            };
            let pos: Vec<Option<usize>> = self.tbl.rec_pos(base).to_vec();
            let Some(def) = self.tbl.rec(base) else {
                continue;
            };
            let mut da_viet = false;
            for (fname, fexpr) in fields.iter_mut() {
                let Some(idx) = def.fields.iter().position(|f| &f.name == fname) else {
                    continue;
                };
                let Some(Some(pi)) = pos.get(idx) else {
                    continue;
                };
                if binds.get(&(base.0, *pi)) != Some(&Type::Float) {
                    continue;
                }
                if let HExpr::Lit { lit, ty: lty, .. } = fexpr {
                    if lit.kind == LitKind::Int {
                        if let Some(s2) = super::chuoi::so_nguyen_thap_phan(&lit.text) {
                            lit.kind = LitKind::Float;
                            lit.text = s2;
                            *lty = Type::Float;
                            da_viet = true;
                        }
                    }
                }
            }
            // Literal đã thành float ⇒ id phải là instantiation float tương ứng,
            // nếu không `[Hop(v:1.0), Hop(v:1)]` lệch đối số (ST-546) trước post-pass.
            if da_viet {
                if let Some((ten, mut args)) = inst {
                    if let Some((_, params, _)) = self.rec_tmpl.iter().find(|(n, _, _)| n == &ten) {
                        let params = params.clone();
                        if args.len() == params.len() {
                            for (i, _) in params.iter().enumerate() {
                                if binds.get(&(base.0, i)) == Some(&Type::Float) {
                                    args[i] = Type::Float;
                                }
                            }
                            if let Some(id) = self.inst_rec(&ten, base, args) {
                                *ty = Type::Record(id);
                            }
                        }
                    }
                }
            }
        }
    }

    /// `true` nếu kiểu còn chứa tham số kiểu chưa giải của generic đang hiệu lực
    /// (`TypeRef{"T"}`): ở tầng hạ chưa chốt được kiểu này cho bản ghi ẩn danh,
    /// coi như chưa suy được (để tyck phán bằng đường cũ).
    pub(super) fn chua_tham_so_kieu(&self, ty: &Type) -> bool {
        match ty {
            Type::TypeRef { name, args } => {
                self.generic_scope.iter().any(|g| g == name)
                    || args.iter().any(|a| self.chua_tham_so_kieu(a))
            }
            Type::List(t) | Type::Set(t) | Type::Stream(t) | Type::Opt(t) => {
                self.chua_tham_so_kieu(t)
            }
            Type::Map(k, v) => self.chua_tham_so_kieu(k) || self.chua_tham_so_kieu(v),
            Type::Result(a, b) => self.chua_tham_so_kieu(a) || self.chua_tham_so_kieu(b),
            Type::Fn(ps, r) => {
                ps.iter().any(|p| self.chua_tham_so_kieu(p)) || self.chua_tham_so_kieu(r)
            }
            _ => false,
        }
    }

    /// **ST-514 lambda-expect**: `TypeRef` chưa khai bao giờ (tên không thuộc
    /// rec/enum/alias/generic đang hiệu lực/builtin của hệ) — cổng chỉ-điền-kiểu-cụ-thể.
    pub(super) fn chua_typeref_chua_biet(&self, ty: &Type) -> bool {
        match ty {
            Type::TypeRef { name, args } => {
                let da_biet = self.rec_names.iter().any(|(n, _)| n == name)
                    || self.enum_names.iter().any(|(n, _)| n == name)
                    || self.aliases.iter().any(|(n, _)| n == name)
                    || self.generic_scope.iter().any(|g| g == name)
                    || Type::builtin(name).is_some()
                    || matches!(
                        name.as_str(),
                        "list"
                            | "set"
                            | "map"
                            | "stream"
                            | "Chan"
                            | "chan"
                            | "Task"
                            | "task"
                            | "cap"
                            | "Cap"
                            | "tuple"
                            | "Option"
                            | "option"
                            | "Result"
                            | "result"
                    );
                !da_biet || args.iter().any(|a| self.chua_typeref_chua_biet(a))
            }
            Type::List(t) | Type::Set(t) | Type::Stream(t) | Type::Opt(t) => {
                self.chua_typeref_chua_biet(t)
            }
            Type::Map(k, v) => self.chua_typeref_chua_biet(k) || self.chua_typeref_chua_biet(v),
            Type::Result(a, b) => self.chua_typeref_chua_biet(a) || self.chua_typeref_chua_biet(b),
            Type::Fn(ps, r) => {
                ps.iter().any(|p| self.chua_typeref_chua_biet(p)) || self.chua_typeref_chua_biet(r)
            }
            // `{error}` lồng cũng chặn điền (trần đã có `!is_error()` ở cổng).
            Type::Error | Type::Unknown => true,
            _ => false,
        }
    }

    /// Cổng chỉ-điền-kiểu-cụ-thể (lambda-expect): không `{error}`, không tham số
    /// generic chưa giải, không `TypeRef` chưa biết.
    pub(super) fn duoc_dien_tu_expect(&self, t: &Type) -> bool {
        !t.is_error_or_unknown() && !self.chua_tham_so_kieu(t) && !self.chua_typeref_chua_biet(t)
    }

    /// Khớp **chính xác** về cấu trúc khi quyết định record literal có mang id của
    /// bản ghi có tên hay không: chỉ khớp khi chứng minh được bằng nhau từng lớp
    /// cấu trúc — `{error}` (chưa xác định được ở tầng hạ) **không** coi là khớp,
    /// và không tính các nới ép của tyck (nâng `T?`, `int` sang `float`...). Giới
    /// hạn độ sâu để kiểu đệ quy không lặp vô hạn; quá giới hạn thì coi như khớp
    /// (tyck vẫn kiểm).
    pub(super) fn khop_exact_ha(&self, a: &Type, b: &Type, depth: u32) -> bool {
        if depth > 32 || a == b {
            return true;
        }
        if a.is_error_or_unknown() || b.is_error_or_unknown() {
            return false;
        }
        match (a, b) {
            (Type::Record(x), Type::Record(y)) => {
                let (Some(rx), Some(ry)) = (self.tbl.rec(*x), self.tbl.rec(*y)) else {
                    return false;
                };
                rx.fields.len() == ry.fields.len()
                    && rx.fields.iter().all(|af| {
                        ry.fields
                            .iter()
                            .find(|bf| bf.name == af.name)
                            .is_some_and(|bf| self.khop_exact_ha(&af.ty, &bf.ty, depth + 1))
                    })
            }
            (Type::Enum(x), Type::Enum(y)) => {
                match (self.tbl.enum_def(*x), self.tbl.enum_def(*y)) {
                    (Some(ex), Some(ey)) => ex.name == ey.name,
                    _ => false,
                }
            }
            (Type::List(x), Type::List(y))
            | (Type::Set(x), Type::Set(y))
            | (Type::Stream(x), Type::Stream(y))
            | (Type::Opt(x), Type::Opt(y)) => self.khop_exact_ha(x, y, depth + 1),
            (Type::Map(k1, v1), Type::Map(k2, v2)) => {
                self.khop_exact_ha(k1, k2, depth + 1) && self.khop_exact_ha(v1, v2, depth + 1)
            }
            (Type::Result(a1, b1), Type::Result(a2, b2)) => {
                self.khop_exact_ha(a1, a2, depth + 1) && self.khop_exact_ha(b1, b2, depth + 1)
            }
            (Type::Fn(p1, r1), Type::Fn(p2, r2)) => {
                p1.len() == p2.len()
                    && p1
                        .iter()
                        .zip(p2.iter())
                        .all(|(x, y)| self.khop_exact_ha(x, y, depth + 1))
                    && self.khop_exact_ha(r1, r2, depth + 1)
            }
            (Type::TypeRef { name: n1, args: a1 }, Type::TypeRef { name: n2, args: a2 }) => {
                n1 == n2
                    && a1.len() == a2.len()
                    && a1
                        .iter()
                        .zip(a2.iter())
                        .all(|(x, y)| self.khop_exact_ha(x, y, depth + 1))
            }
            // Trường đích `dyn Trait`: nhận mọi bản ghi cụ thể ở tầng hạ, tyck phán trait.
            (Type::Record(_), Type::DynTrait(_)) => true,
            _ => false,
        }
    }

    /// Khớp kiểu của một biểu thức trường **có tính expect**: trước hết thử khớp
    /// chính xác bằng kiểu tự suy; không được thì so theo hình dạng của biểu thức
    /// với kiểu trường đã khai (literal rỗng `[]`/`{}`, `None`/`Some(x)`). Chỉ biến
    /// bind từ pattern chưa có kiểu tĩnh ở tầng hạ mới được coi là khớp để tyck
    /// phán; lời gọi chưa suy được kiểu và số nguyên vào trường `float` thì không.
    pub(super) fn khop_expect_ha(&self, v: &HExpr, want: &Type, depth: u32) -> bool {
        if depth > 32 {
            return true;
        }
        let tu = self.static_ty(v).unwrap_or_else(|| self.type_of(v));
        if self.khop_exact_ha(&tu, want, 0) {
            return true;
        }
        match (v, want) {
            (HExpr::List { items, .. }, Type::List(e)) => {
                items.iter().all(|i| self.khop_expect_ha(i, e, depth + 1))
            }
            (HExpr::Set { items, .. }, Type::Set(e)) => {
                items.iter().all(|i| self.khop_expect_ha(i, e, depth + 1))
            }
            (HExpr::Map { entries, .. }, Type::Map(k, val)) => entries.iter().all(|(ek, ev)| {
                self.khop_expect_ha(ek, k, depth + 1) && self.khop_expect_ha(ev, val, depth + 1)
            }),
            (HExpr::Opt { value: None, .. }, Type::Opt(_)) => true,
            (
                HExpr::Opt {
                    value: Some(inner), ..
                },
                Type::Opt(e),
            ) => self.khop_expect_ha(inner, e, depth + 1),
            (HExpr::EnumLit { variant, args, .. }, Type::Opt(_)) => {
                variant == "None" && args.is_empty()
            }
            // Số nguyên literal vào trường `float`: theo quy tắc biên let/ctor.
            (HExpr::Lit { lit, .. }, Type::Float) => lit.kind == LitKind::Int,
            // `Some(x)`/`Ok(x)`/`Err(x)` có thể hạ thành lời gọi tới hàm dựng sẵn
            // thay vì enum literal: nhận diện theo tên callee và soát đối số duy nhất.
            (HExpr::Call { callee, args, .. }, Type::Opt(e)) => {
                if let HExpr::Var { name, .. } = &**callee {
                    if name == "None" && args.is_empty() {
                        return true;
                    }
                    if name == "Some" && args.len() == 1 {
                        return self.khop_expect_ha(&args[0], e, depth + 1);
                    }
                }
                // Bóc đúng một lớp Option như coerce của tyck.
                if matches!(e.as_ref(), Type::Opt(_)) {
                    false
                } else {
                    self.khop_expect_ha(v, e, depth + 1)
                }
            }
            (HExpr::Call { callee, args, .. }, Type::Result(ok, err)) => {
                if let HExpr::Var { name, .. } = &**callee {
                    let want = match name.as_str() {
                        "Ok" => Some(ok),
                        "Err" => Some(err),
                        _ => None,
                    };
                    if let Some(w) = want {
                        if args.len() == 1 {
                            return self.khop_expect_ha(&args[0], w, depth + 1);
                        }
                    }
                }
                false
            }
            // `None` trần hạ thành biến dựng sẵn của Option.
            (HExpr::Var { name, .. }, Type::Opt(_)) if name.as_str() == "None" => true,
            // Bóc đúng một lớp Option như coerce của tyck (hop.rs): plain vào `T??`
            // không khớp ở tầng hạ, giữ đường cũ.
            (_, Type::Opt(e)) if !matches!(e.as_ref(), Type::Opt(_)) => {
                self.khop_expect_ha(v, e, depth + 1)
            }
            (HExpr::Record { .. }, Type::DynTrait(_)) => true,
            // Chỉ biến bind từ pattern chưa có kiểu tĩnh mới nhường cho tyck phán;
            // các biến khác chưa suy được kiểu thì giữ đường cũ.
            (HExpr::Var { sym: Some(id), .. }, _) => {
                self.static_ty(v).is_none()
                    && tu.is_error()
                    && self
                        .symbols
                        .get(*id)
                        .is_some_and(|s| s.kind == SymKind::PatBind)
            }
            _ => false,
        }
    }

    /// (đối số vị trí, đối số có tên) từ node `Args`.
    pub(super) fn lower_args(&mut self, args: &Node) -> (Vec<HExpr>, Vec<(String, HExpr)>) {
        let mut positional = Vec::new();
        let mut named = Vec::new();
        for e in args.children() {
            match e.kind {
                NodeKind::NamedArg => {
                    let name = self.decl_name(e).unwrap_or_default();
                    let value = e
                        .children()
                        .next()
                        .map(|c| self.lower_expr(c))
                        // **ST-783**: `--desc` (cờ không giá trị) = `true` — trước đây hạ
                        // `{error}` im lặng nên `check` xanh còn hai engine lỗi khác nhau.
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
                _ => positional.push(self.lower_expr(e)),
            }
        }
        (positional, named)
    }

    /// **VD-263** — như [`Lowerer::lower_args`] nhưng truyền **kiểu mong đợi** của tham số
    /// (`Some(x)` dưới annot `T?`, đối số biến thể/trường của instantiation) xuống từng biểu thức.
    pub(super) fn lower_args_expect(
        &mut self,
        args: &Node,
        callee: &HExpr,
        expect: Option<&Type>,
    ) -> (Vec<HExpr>, Vec<(String, HExpr)>) {
        let (pos_expect, named_expect) = self.expect_call_args(callee, expect);
        let mut positional = Vec::new();
        let mut named = Vec::new();
        let mut named_idx = 0usize;
        for e in args.children() {
            match e.kind {
                NodeKind::NamedArg => {
                    let name = self.decl_name(e).unwrap_or_default();
                    // **ST-514 lát 2 (iv)**: biến kiểu `Fn` không mang tên tham số
                    // (`Type::Fn`) nên `named_expect` rỗng; runtime gắn named theo
                    // thứ tự xuất hiện ⇒ expect theo đúng thứ tự đó để literal
                    // int→float được viết lại. Nguồn có tên thật giữ nguyên.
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
                        // **ST-783**: cờ `--ten` không giá trị = `true` (xem `lower_args`).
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
                    let want = pos_expect.get(positional.len()).cloned();
                    positional.push(self.lower_expr_as(e, want));
                }
            }
        }
        (positional, named)
    }

    /// **ST-817** — như [`Lowerer::lower_args_expect`] nhưng chèn `lhs` của pipe vào **vị trí
    /// placeholder `_`** (hoặc đầu danh sách nếu không có `_`). Quét placeholder trên **con
    /// trực tiếp** của `Args` nên `_` lồng trong `g(_)`/`(_)` không bị nhận nhầm. Trả `None`
    /// khi có lỗi tĩnh (đã phát chẩn đoán) để caller hạ thành `HExpr::Error`.
    #[allow(clippy::type_complexity)]
    pub(super) fn lower_args_chen_lhs(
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
    pub(super) fn expect_call_args(
        &self,
        callee: &HExpr,
        expect: Option<&Type>,
    ) -> (Vec<Type>, Vec<(String, Type)>) {
        // **VD-263**: chữ ký hàm đã hạ (`fn f(b: Box[int?])`) là kiểu mong đợi của đối số.
        // **VD-265**: pre-pass nạp **mọi** chữ ký (hàm khai sau call-site), kiểu `fn(…)` của
        // biến (giá trị hàm/closure), và chữ ký phương thức `impl` khi bên nhận có kiểu tĩnh.
        let (mut pos, named) = match callee {
            HExpr::Var {
                name: vname,
                sym: Some(id),
                ..
            } => match self.fn_params.get(id) {
                Some(ps) => (
                    ps.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>(),
                    ps.clone(),
                ),
                None => match self.type_env.get(id) {
                    Some(Type::Fn(ps, _)) => (ps.to_vec(), Vec::new()),
                    _ => {
                        // **ST-514 lát 2 (a)-1**: ctor chưa annot (kể cả khai trước
                        // `type`) — fallback khung trường non-generic từ pre-pass.
                        // Chỉ khi callee là chính item kiểu (Item), không phải biến thường.
                        let la_item = self
                            .symbols
                            .get(*id)
                            .is_some_and(|sy| sy.kind == SymKind::Item);
                        let ctor_named = if la_item {
                            self.rec_names
                                .iter()
                                .find(|(n, _)| n == vname)
                                .and_then(|(_, rid)| self.tbl.rec(*rid))
                                .map(|d| {
                                    d.fields
                                        .iter()
                                        .map(|f| (f.name.clone(), f.ty.clone()))
                                        .collect::<Vec<_>>()
                                })
                                .unwrap_or_default()
                        } else {
                            Vec::new()
                        };
                        (Vec::new(), ctor_named)
                    }
                },
            },
            HExpr::Lambda { params, .. } => (
                params.iter().map(|p| p.ty.clone()).collect(),
                params
                    .iter()
                    .map(|p| (p.name.clone(), p.ty.clone()))
                    .collect(),
            ),
            HExpr::Field {
                base,
                name,
                optional: false,
                ..
            } => match self.tham_so_phuong_thuc(base, name) {
                Some(ps) => {
                    // `fn_params` của phương thức có `self` đầu; đối số call-site **không** có.
                    let ps: &[(String, Type)] = if ps.first().is_some_and(|(n, _)| n == "self") {
                        &ps[1..]
                    } else {
                        &ps[..]
                    };
                    (ps.iter().map(|(_, t)| t.clone()).collect(), ps.to_vec())
                }
                None => {
                    // **ST-514 lambda-expect tổng hợp HOF**: receiver `list[elem]`
                    // với 6 list-method lõi ⇒ đối số lambda nhận Fn([elem], {error}).
                    let hof = if matches!(
                        name.as_str(),
                        "map" | "filter" | "each" | "any" | "all" | "find"
                    ) {
                        match self.kieu_item_ha(base) {
                            Some(Type::List(e)) => Some(*e),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    match hof {
                        Some(elem) => (
                            vec![Type::Fn(
                                vec![elem].into_boxed_slice(),
                                Box::new(Type::Error),
                            )],
                            Vec::new(),
                        ),
                        None => (Vec::new(), Vec::new()),
                    }
                }
            },
            _ => (Vec::new(), Vec::new()),
        };
        let Some(expect) = expect else {
            return (pos, named);
        };
        if let HExpr::Var { name, .. } = callee {
            match (name.as_str(), expect) {
                ("Some", Type::Opt(inner)) => {
                    return (vec![(**inner).clone()], Vec::new());
                }
                ("Ok", Type::Result(ok, _)) => {
                    return (vec![(**ok).clone()], Vec::new());
                }
                ("Err", Type::Result(_, err)) => {
                    return (vec![(**err).clone()], Vec::new());
                }
                _ => {}
            }
        }
        // Ctor trực tiếp dưới `T?`/`T??` vẫn dựng kiểu **lõi** trước khi biên annot nâng.
        match bo_opt(expect) {
            Type::Enum(inst) => {
                // **ST-514 lát 2 (mở enum gốc)**: expect là enum gốc (không phải
                // instantiation) cũng cấp trường biến thể làm expect đối số.
                let ten_inst = match self.tbl.enum_inst_of(*inst) {
                    Some((n, _)) => n.clone(),
                    None => match self.tbl.enum_def(*inst) {
                        Some(d) => d.name.clone(),
                        None => return (pos, named),
                    },
                };
                let variant = match callee {
                    HExpr::Var { name, .. } => Some(name.as_str()),
                    HExpr::Field { base, name, .. } => match &**base {
                        HExpr::Var { name: en, .. } if en == &ten_inst => Some(name.as_str()),
                        _ => None,
                    },
                    _ => None,
                };
                let Some(v) = variant else {
                    return (pos, named);
                };
                if let Some(vd) = self.tbl.variant(*inst, v) {
                    pos = vd.fields.iter().map(|f| f.ty.clone()).collect();
                }
            }
            Type::Record(inst) => {
                let HExpr::Var { name, .. } = callee else {
                    return (pos, named);
                };
                let Some((base, _)) = self.tbl.rec_inst_of(*inst) else {
                    return (pos, named);
                };
                if base == name {
                    if let Some(r) = self.tbl.rec(*inst) {
                        return (
                            Vec::new(),
                            r.fields
                                .iter()
                                .map(|f| (f.name.clone(), f.ty.clone()))
                                .collect(),
                        );
                    }
                }
            }
            _ => {}
        }
        (pos, named)
    }

    /// **VD-265** — chữ ký phương thức `impl` cho `base.name` khi `base` có kiểu **tĩnh** và tên
    /// phương thức khớp **đúng một** impl (giống [`Lowerer::dispatch_tinh`] nhưng không chẩn đoán).
    pub(super) fn tham_so_phuong_thuc(
        &self,
        base: &HExpr,
        name: &str,
    ) -> Option<Vec<(String, Type)>> {
        let ty = self.static_ty(base)?;
        // **ST-514 lát 2 cầu dyn (a)-3**: receiver `dyn Trait` không có `method_sym`;
        // lấy kiểu tham số từ bảng chữ ký trait. `trait_methods` chỉ đầy đủ khi trait
        // đã hạ (fn khai trước trait sẽ miss) ⇒ fallback bảng lượt 1b `traits`/
        // `traits_ngoai` (params kể cả self ⇒ bỏ đầu).
        if let Type::DynTrait(tr) = &ty {
            if let Some((_, _, sig)) = self
                .tbl
                .trait_methods
                .iter()
                .find(|(t, m, _)| t == tr && m == name)
            {
                return Some(
                    sig.params
                        .iter()
                        .enumerate()
                        .map(|(i, t)| (format!("p{i}"), t.clone()))
                        .collect(),
                );
            }
            // Fallback lượt 1b + **ST-514 flatten**: BFS cả tổ tiên (method thừa
            // hưởng chưa có hàng `trait_methods` lúc hạ thân — flatten ở finish()
            // chạy sau lượt 2 nên không kịp cho expect ở tầng hạ).
            {
                use std::collections::HashSet;
                let mut hang_doi: Vec<String> = vec![tr.clone()];
                let mut da_tham: HashSet<String> = HashSet::new();
                while let Some(co) = hang_doi.first().cloned() {
                    hang_doi.remove(0);
                    if !da_tham.insert(co.clone()) {
                        continue;
                    }
                    let ts = self
                        .traits
                        .iter()
                        .chain(self.traits_ngoai.iter())
                        .find(|t| t.name == co);
                    let Some(ts) = ts else {
                        continue;
                    };
                    if let Some((_, _, _, params, _)) =
                        ts.methods.iter().find(|(mn, _, _, _, _)| mn == name)
                    {
                        let bth: &[Type] = if params.is_empty() {
                            &params[..]
                        } else {
                            &params[1..]
                        };
                        return Some(
                            bth.iter()
                                .enumerate()
                                .map(|(i, t)| (format!("p{i}"), t.clone()))
                                .collect(),
                        );
                    }
                    for st in &ts.supertraits {
                        if !da_tham.contains(st) {
                            hang_doi.push(st.clone());
                        }
                    }
                }
            }
            return None;
        }
        let sym = self.method_sym(&ty, name)?;
        self.fn_params.get(&sym).cloned()
    }

    /// **VD-265** — kiểu `fn(…) -> …` của một **giá trị hàm**: lambda, hoặc tên hàm đã có chữ ký
    /// trong pre-pass. `None` nếu không chắc.
    pub(crate) fn fn_value_ty(&self, e: &HExpr) -> Option<Type> {
        match e {
            HExpr::Lambda { .. } => match self.type_of(e) {
                t @ Type::Fn(..) => Some(t),
                _ => None,
            },
            HExpr::Var { sym: Some(id), .. } => {
                let ps = self.fn_params.get(id)?;
                let ret = self.fn_ret.get(id).cloned().unwrap_or(Type::Unit);
                Some(Type::Fn(
                    ps.iter()
                        .map(|(_, t)| t.clone())
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    Box::new(ret),
                ))
            }
            _ => None,
        }
    }

    /// Gọi `std.<module>.<fn>(…)` khi `<module>` đã `use` (ST-26) — tên đầy đủ `std.m.f`.
    pub(super) fn std_call_named(
        &mut self,
        m: String,
        f: String,
        args: Vec<HExpr>,
        named: Vec<(String, HExpr)>,
        span: Span,
    ) -> HExpr {
        let ngan = format!("{m}.{f}");
        // **ST-60b**: `std.*` **chỉ** có đối số **vị trí** — trước đây `--desc` bị **bỏ im lặng**
        // (`named: Vec::new()` dưới kia). Nay **từ chối** `VS0401`, nêu đúng tên.
        if let Some((ten, a)) = named.first() {
            let span_a = a.span();
            self.diag(
                &vis_diag::TYPE_CODES[0],
                format!(
                    "`std.{ngan}` không nhận tham số **tên** `--{ten}` — `std.*` chỉ có đối số vị trí"
                ),
                span_a,
            );
            return HExpr::Error { span };
        }
        if vis_types_stdlib::hoan(&ngan) {
            self.diag(&NAME_CODES[0], format!("`{ngan}` chưa hỗ trợ (VS1b)"), span);
            return HExpr::Error { span };
        }
        if !vis_types_stdlib::la_std(&ngan) {
            self.diag(
                &NAME_CODES[0],
                format!("module `std.{m}` không có hàm `{f}`"),
                span,
            );
            return HExpr::Error { span };
        }
        HExpr::Call {
            callee: Box::new(HExpr::Var {
                name: format!("std.{ngan}"),
                sym: None,
                span,
            }),
            args,
            named: Vec::new(),
            span,
        }
    }

    /// ST-29 — **dispatch tĩnh**: `x.m(…)` với `x` có kiểu tĩnh **record/enum** ⇒ tìm `impl` và hạ
    /// thành gọi **trực tiếp** hàm impl (chèn `self`/`dt` làm đối số đầu). Không có ⇒ `VS0403`;
    /// nhiều ⇒ `VS0403` (mơ hồ). Kiểu không tĩnh ⇒ để nguyên (nội tại/`VS0403` ở tầng sau).
    pub(super) fn dispatch_tinh(
        &mut self,
        callee: &HExpr,
        args: &[HExpr],
        span: Span,
    ) -> Option<HExpr> {
        let HExpr::Field {
            base,
            name,
            optional: false,
            ..
        } = callee
        else {
            return None;
        };
        let Some(ty) = self.static_ty(base) else {
            // ST-29: kiểu bên nhận **không tĩnh** (generic/`{error}`) — nếu tên khớp một phương thức
            // `impl` nào đó thì báo rõ (VS1b), thay vì để lỗi mờ lúc chạy.
            // **ST-516 S4**: VS1b chỉ dành cho kiểu tra tên được (`ten_kieu`);
            // impl nguyên thủy/container đi đường động cho tyck phân giải.
            if self
                .impls
                .iter()
                .any(|(t, n, _)| n == name && self.ten_kieu(t).is_some())
            {
                self.diag(
                    &TYPE_CODES[2],
                    format!(
                        "không phân giải được phương thức `{name}` cho kiểu không tĩnh (VS1b — thêm chú thích kiểu)"
                    ),
                    span,
                );
                return Some(HExpr::Error { span });
            }
            return None;
        };
        // ST-412c (ADR-014 Pha 3B): receiver `dyn Trait` — để codegen/VM dùng CallMethod động.
        if let Type::DynTrait(_trait_name) = &ty {
            return None;
        }
        let ten = self.ten_kieu(&ty)?;
        let khop = self.khop_impl(&ten, name);
        match khop.len() {
            1 => {
                // Đối số đầu = chính biểu thức nhận (`self`/`dt` theo giá trị).
                let mut ds: Vec<HExpr> = Vec::with_capacity(args.len() + 1);
                ds.push((**base).clone());
                ds.extend(args.iter().cloned());
                Some(HExpr::Call {
                    callee: Box::new(HExpr::Var {
                        name: format!("{ten}.{name}"),
                        sym: Some(khop[0]),
                        span,
                    }),
                    args: ds,
                    named: Vec::new(),
                    span,
                })
            }
            0 => {
                // Bản ghi dựng sẵn có phương thức ở runtime (không có hàm impl để
                // tra): `Span.to_str` ở `span_method`, `Error.show` qua đường show
                // phổ quát. Để nguyên lời gọi động thay vì kết luận thiếu impl.
                // (`vis_hir::builtin_method` — bảng dùng chung ST-516/S1.)
                if vis_hir::builtin_method::tra(ten.as_str(), name.as_str()).is_some() {
                    return None;
                }
                let co_trait = self
                    .traits
                    .iter()
                    .chain(self.traits_ngoai.iter())
                    .find(|t| t.methods.iter().any(|(mn, _, _, _, _)| mn == name))
                    .map(|t| t.name.clone());
                let msg = match co_trait {
                    Some(tn) => format!(
                        "trait `{tn}` có phương thức `{name}` nhưng `{ten}` chưa cài (`impl {tn} for {ten}`)"
                    ),
                    None => format!("không có phương thức `{name}` cho `{ten}` (VS0403)"),
                };
                self.diag(&TYPE_CODES[2], msg, span);
                Some(HExpr::Error { span })
            }
            n => {
                self.diag(
                    &TYPE_CODES[2],
                    format!("mơ hồ: {n} impl cùng cung cấp phương thức `{name}` cho `{ten}`"),
                    span,
                );
                Some(HExpr::Error { span })
            }
        }
    }

    /// **ST-800** — HOF "chế độ lệnh" (`sort_by`/`where`/`each`/`select`/`get`) gọi ở **chế độ
    /// biểu thức** với 0–1 đối số: trước đây lọt `check` (tyck chỉ kiểm chữ ký khi ≥ 2 để giữ
    /// pipeline `.vis` cũ) rồi trap `VS0501` lúc chạy. Nay báo `VS0401` tại chỗ, trả `{error}`.
    pub(super) fn hof_lenh_bieu_thuc(
        &mut self,
        callee: &HExpr,
        so_args: usize,
        span: Span,
    ) -> Option<HExpr> {
        if self.opts.che_do_lenh || so_args >= 2 {
            return None;
        }
        let HExpr::Var {
            name,
            sym: None,
            span: sp_c,
        } = callee
        else {
            return None;
        };
        if !matches!(
            name.as_str(),
            "where" | "each" | "select" | "get" | "sort_by"
        ) {
            return None;
        }
        self.diag(
            &TYPE_CODES[0],
            format!(
                "`{name}` cần ít nhất 2 đối số ở chế độ biểu thức (nguồn + hàm/khoá) — dạng \
                 rút gọn chỉ có ở `.vish`; xem `docs/xu-ly-ham.md` §7"
            ),
            *sp_c,
        );
        Some(HExpr::Error { span })
    }
}
