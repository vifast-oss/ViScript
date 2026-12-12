// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-311d (VD-286)** — hợp nhất kiểu, so khớp, tự nâng (`coerce`) và phân giải tên kiểu.
//!
//! Tách **nguyên văn** khỏi `tyck/mod.rs` (impl `Checker`) để giữ mỗi tệp ≤ 1.150 dòng.
//! Không đổi ngữ nghĩa: mọi hàm vẫn là phương thức của [`Checker`], chỉ đổi tệp chứa.

use super::*;

// **ST-514 #223 trực-tiếp-dựng**: cổng kiểu-cuối chỉ áp cho biểu thức dựng giá trị
// trực tiếp tại chỗ (literal/container/record/lambda/đuôi if-match toàn trực-tiếp).
// Nguồn qua pipeline/call/field/variable mang `{error}` placeholder của suy-diễn
// tyck (vd `[...] | get a`, `cmd ls | where`) không bị cổng chạm.
pub(crate) fn truc_tiep_dung(e: &HExpr) -> bool {
    match e {
        HExpr::List { .. }
        | HExpr::Set { .. }
        | HExpr::Map { .. }
        | HExpr::Tuple { .. }
        | HExpr::Record { .. }
        | HExpr::EnumLit { .. }
        | HExpr::With { .. } => true,
        // Lambda trực tiếp: thuộc miền lát lambda-expect (điền param từ Fn-expect),
        // cổng này không chạm — lambda trong list vẫn bị bắt qua ListLit bao ngoài.
        HExpr::Lambda { .. } => false,
        HExpr::Opt { value: Some(v), .. } => truc_tiep_dung(v),
        HExpr::If {
            then, elifs, else_, ..
        } => {
            than_truc_tiep(then)
                && elifs.iter().all(|(_, ss)| than_truc_tiep(ss))
                && !else_.is_empty()
                && than_truc_tiep(else_)
        }
        HExpr::Match { arms, .. } => {
            !arms.is_empty() && arms.iter().all(|a| than_truc_tiep(&a.body))
        }
        _ => false,
    }
}

/// **ST-514n (#223)**: cổng kiểu-cuối mở rộng cho lá `Var` — biến đã lưu mang
/// kiểu thật chưa suy (`let v = h("s")` rồi `let w: Result[int,str] = v`) bị
/// chối như nằm trong container; ô ảo constructor qua `ao_ctor` vẫn được cứu ở
/// `bo_phantom_kieu`. Các lá khác (Call/Field/Try/pipeline) giữ miễn trừ
/// ST-514i vì kiểu của chúng chứa `{error}` placeholder hợp lệ (vd lệnh `cmd`).
pub(crate) fn truc_tiep_mo_rong(e: &HExpr) -> bool {
    truc_tiep_dung(e) || matches!(e, HExpr::Var { .. })
}

fn than_truc_tiep(body: &[vis_hir::hir::HStmt]) -> bool {
    match body.last() {
        Some(vis_hir::hir::HStmt::Expr(e)) => truc_tiep_mo_rong(e),
        Some(vis_hir::hir::HStmt::If {
            then, elifs, else_, ..
        }) => {
            than_truc_tiep(then)
                && elifs.iter().all(|(_, ss)| than_truc_tiep(ss))
                && else_
                    .as_deref()
                    .is_some_and(|ss| !ss.is_empty() && than_truc_tiep(ss))
        }
        Some(vis_hir::hir::HStmt::Match { arms, .. }) => {
            !arms.is_empty() && arms.iter().all(|a| than_truc_tiep(&a.body))
        }
        Some(vis_hir::hir::HStmt::Scope { body, .. })
        | Some(vis_hir::hir::HStmt::Block { body, .. }) => than_truc_tiep(body),
        _ => false,
    }
}

impl<'a> Checker<'a> {
    // ----- kiểu: so khớp, tự nâng, tên kiểu -----

    /// ST-28 — **hợp nhất** kiểu khai báo generic với kiểu đối số thật; trả `false` (và báo
    /// `VS0412`) khi mâu thuẫn. `bang` giữ `T → int` đã suy.
    pub(crate) fn hop_nhat(
        &mut self,
        mau: &Type,
        that: &Type,
        gens: &[String],
        bang: &mut Vec<(String, Type)>,
        ten: &str,
        span: Span,
    ) -> bool {
        if matches!(that, Type::Error | Type::Unknown) {
            return true;
        }
        match mau {
            Type::TypeRef { name, args } if args.is_empty() && gens.iter().any(|g| g == name) => {
                match bang.iter().find(|(n, _)| n == name) {
                    Some((_, da)) => {
                        if self.same(da, that) {
                            true
                        } else {
                            let msg = format!(
                                "`{ten}`: tham số kiểu `{name}` đã suy là `{}`, đối số này có `{}`",
                                self.types.show(da),
                                self.types.show(that)
                            );
                            self.diag(MISMATCH, msg, span);
                            false
                        }
                    }
                    None => {
                        bang.push((name.clone(), that.clone()));
                        true
                    }
                }
            }
            // ST-35: `Hop[T]` — thay ràng buộc đã biết; khớp theo **instantiation** (id riêng) nên
            // `Hop[int]` ≠ `Hop[str]`; chưa suy được `T` ⇒ **bỏ qua** (giữ hành vi xoá kiểu ST-28).
            Type::TypeRef { name, args } if !args.is_empty() => {
                // **ST-706 (VD-757)**: `tuple[K, V]` ở **vị trí tham số** (vd
                // `map.from_entries`) — khớp cấu trúc theo arity rồi buộc từng biến kiểu.
                // Trước đây tuple chỉ đi qua `thay_gen` ở vị trí **trả** nên `K`/`V` chưa suy.
                if name == "tuple" {
                    if let Type::TypeRef { name: n2, args: a2 } = that {
                        if n2 == "tuple" && a2.len() == args.len() {
                            return args
                                .iter()
                                .zip(a2.iter())
                                .all(|(m, t)| self.hop_nhat(m, t, gens, bang, ten, span));
                        }
                    }
                    return self.hop_nhat_loi(mau, that, ten, span);
                }
                // ST-412e: `stream[T]` có thể còn ở dạng TypeRef trong raw param.
                if name == "stream" && args.len() == 1 {
                    return match that {
                        Type::Stream(b) => self.hop_nhat(&args[0], b, gens, bang, ten, span),
                        Type::TypeRef { name: n2, args: a2 } if n2 == "stream" && a2.len() == 1 => {
                            self.hop_nhat(&args[0], &a2[0], gens, bang, ten, span)
                        }
                        _ => self.hop_nhat_loi(mau, that, ten, span),
                    };
                }
                // **VD-270**: kiểu nhận của phương thức `impl Hop[T]` là `TypeRef{"Hop",[T]}`;
                // đối số thật thường là **instantiation** `Record(id)` (không phải `TypeRef`) ⇒
                // buộc `T` theo **vị trí** từ `rec_inst_of`/`enum_inst_of`. Nhờ vậy `a.get()`
                // trả `int` (không còn ký hiệu `T`) và đối số sau bị kiểm theo `T` đã suy.
                let inst = match that {
                    Type::Record(id) => self.types.rec_inst_of(*id).cloned(),
                    Type::Enum(id) => self.types.enum_inst_of(*id).cloned(),
                    // **ST-599 (VD-666, nợ #249b)**: `thay_gen` giữ `TypeRef{Hop,[int]}` ở
                    // call-site generic; buộc `T` theo **vị trí** như instantiation `Record`.
                    Type::TypeRef { name: n2, args: a2 }
                        if n2 == name
                            && a2.len() == args.len()
                            && (self.types.find_rec_base(name).is_some()
                                || self.types.find_enum_base(name).is_some()) =>
                    {
                        Some((n2.clone(), a2.clone()))
                    }
                    _ => None,
                };
                if let Some((ten, ds)) = inst {
                    if ten == *name && ds.len() == args.len() {
                        let mut ok = true;
                        for (mau, that_arg) in args.iter().zip(ds.iter()) {
                            if !self.hop_nhat(mau, that_arg, gens, bang, &ten, span) {
                                ok = false;
                            }
                        }
                        return ok;
                    }
                }
                let cu: Vec<Type> = args.iter().map(|a| thay_gen(a, bang)).collect();
                if cu
                    .iter()
                    .any(|t| matches!(t, Type::TypeRef { args, .. } if args.is_empty()))
                {
                    return true;
                }
                if let Some(id) = self.types.find_rec_inst(name, &cu) {
                    return self.hop_nhat(&Type::Record(id), that, gens, bang, ten, span);
                }
                if let Some(id) = self.types.find_enum_inst(name, &cu) {
                    return self.hop_nhat(&Type::Enum(id), that, gens, bang, ten, span);
                }
                // Chưa có instantiation trong bảng (vd chưa ai viết `let x: Hop[int]`): khớp
                // **cấu trúc** theo vị trí tham số của trường ⇒ vẫn buộc được `T` và báo sai kiểu.
                if let (Type::Record(that_id), Some(base)) = (that, self.types.find_rec_base(name))
                {
                    let (Some(def), Some(that_def)) = (
                        self.types.rec(base).cloned(),
                        self.types.rec(*that_id).cloned(),
                    ) else {
                        return self.hop_nhat_loi(mau, that, ten, span);
                    };
                    let pos = self.types.rec_pos(base).to_vec();
                    if def.fields.len() == that_def.fields.len()
                        && def
                            .fields
                            .iter()
                            .zip(that_def.fields.iter())
                            .all(|(f, g)| f.name == g.name)
                    {
                        let mut ok = true;
                        for (i, g) in that_def.fields.iter().enumerate() {
                            match pos.get(i).copied().flatten() {
                                Some(p) => {
                                    let want = cu.get(p).cloned().unwrap_or(Type::Error);
                                    if !self.hop_nhat(&want, &g.ty, gens, bang, ten, span) {
                                        ok = false;
                                    }
                                }
                                None => {
                                    if !self.same(&def.fields[i].ty, &g.ty) {
                                        ok = false;
                                    }
                                }
                            }
                        }
                        return ok;
                    }
                }
                if self.same(mau, that) {
                    true
                } else {
                    self.hop_nhat_loi(mau, that, ten, span)
                }
            }
            Type::List(a) => match that {
                Type::List(b) => self.hop_nhat(a, b, gens, bang, ten, span),
                _ => self.hop_nhat_loi(mau, that, ten, span),
            },
            Type::Set(a) => match that {
                Type::Set(b) => self.hop_nhat(a, b, gens, bang, ten, span),
                _ => self.hop_nhat_loi(mau, that, ten, span),
            },
            Type::Stream(a) => match that {
                Type::Stream(b) => self.hop_nhat(a, b, gens, bang, ten, span),
                Type::TypeRef { name, args } if name == "stream" && args.len() == 1 => {
                    self.hop_nhat(a, &args[0], gens, bang, ten, span)
                }
                _ => self.hop_nhat_loi(mau, that, ten, span),
            },
            Type::DynTrait(tr) => match that {
                Type::DynTrait(b) if b == tr => true,
                Type::Error | Type::Unknown | Type::Never => true,
                other => {
                    if self.thoa_dyn_trait(other, tr) {
                        true
                    } else {
                        self.hop_nhat_loi(mau, that, ten, span)
                    }
                }
            },
            Type::Opt(a) => match that {
                Type::Opt(b) => self.hop_nhat(a, b, gens, bang, ten, span),
                _ => true, // tự nâng `T → T?` (§4.4)
            },
            Type::Map(k1, v1) => match that {
                Type::Map(k2, v2) => {
                    self.hop_nhat(k1, k2, gens, bang, ten, span)
                        && self.hop_nhat(v1, v2, gens, bang, ten, span)
                }
                _ => self.hop_nhat_loi(mau, that, ten, span),
            },
            Type::Result(a1, b1) => match that {
                Type::Result(a2, b2) => {
                    self.hop_nhat(a1, a2, gens, bang, ten, span)
                        && self.hop_nhat(b1, b2, gens, bang, ten, span)
                }
                _ => self.hop_nhat_loi(mau, that, ten, span),
            },
            _ => {
                if self.same(mau, that) {
                    true
                } else {
                    self.hop_nhat_loi(mau, that, ten, span)
                }
            }
        }
    }

    fn hop_nhat_loi(&mut self, mau: &Type, that: &Type, ten: &str, span: Span) -> bool {
        let msg = format!(
            "`{ten}`: cần `{}`, được `{}`",
            self.types.show(mau),
            self.types.show(that)
        );
        self.diag(MISMATCH, msg, span);
        false
    }

    pub(crate) fn co_show(&self, ty: &Type) -> bool {
        // ST-412c: gần như mọi giá trị Viscript có `show()`; từ chối hàm/kiểu chưa phân giải.
        !matches!(ty, Type::Fn(_, _) | Type::TypeRef { .. })
    }

    fn co_impl_trait(&self, ty: &Type, tr: &str) -> bool {
        let tn = match ty {
            Type::Int => Some("int".to_string()),
            Type::Float => Some("float".to_string()),
            Type::Str => Some("str".to_string()),
            Type::Bool => Some("bool".to_string()),
            Type::Unit => Some("()".to_string()),
            // **ST-517b (S3b/#250)**: container ép `dyn` theo tên trần — runtime
            // host/MethodRet đã đăng ký `list`/`map`/`set`/`stream` (S4).
            Type::List(_) => Some("list".to_string()),
            Type::Map(..) => Some("map".to_string()),
            Type::Set(_) => Some("set".to_string()),
            Type::Stream(_) => Some("stream".to_string()),
            Type::Record(id) => self.types.rec(*id).and_then(|r| r.name.clone()),
            Type::Enum(id) => self.types.enum_def(*id).map(|e| e.name.clone()),
            _ => None,
        };
        if let Some(tn) = tn {
            if self.impl_traits.contains(&(tn.clone(), tr.to_string())) {
                return true;
            }
            // Fallback: chỉ nhận khi trait có >=1 method bắt buộc và kiểu thoả MỌI
            // phương thức bắt buộc (method có thân mặc định không bắt buộc cài).
            let methods: Vec<_> = self
                .types
                .trait_methods
                .iter()
                .filter(|(t, _, sig)| t == tr && !sig.co_than)
                .map(|(_, m, _)| m.as_str())
                .collect();
            if methods.is_empty() {
                return false;
            }
            return methods.iter().all(|m| {
                self.mret.sym(ty, m, self.types).is_some()
                    || self.mret.sym_theo_ten(&tn, m).is_some()
            });
        }
        false
    }

    pub(crate) fn thoa_dyn_trait(&self, from: &Type, tr: &str) -> bool {
        if matches!(from, Type::Error | Type::Unknown | Type::Never) {
            return true;
        }
        if let Type::DynTrait(b) = from {
            if b == tr {
                return true;
            }
            // **ST-516 (#238)**: upcast `dyn Sub → dyn Base` — hàng flatten của
            // `Sub` trong `trait_methods` mang `origin` = tên tổ tiên đã sao
            // (kể cả `Show` qua hàng tổng hợp), nên chiều tổ tiên đọc được ở
            // tyck mà không cần đồ thị siêu-trait riêng. Giá trị dyn không bọc
            // `VisDyn`: chiều trait là tĩnh tại điểm gọi, runtime tra tên kiểu
            // như cũ (VD-600 Q-E) nên 0 dòng lower/runtime.
            return self
                .types
                .trait_methods
                .iter()
                .any(|(t, _, sig)| t == b && sig.origin == tr);
        }
        if tr == "Show" {
            return self.co_show(from);
        }
        self.co_impl_trait(from, tr)
    }

    /// **ST-516 (#238)**: chiều `dyn → dyn` tổ tiên đệ quy qua container.
    /// **ST-517 (#250)**: lá đích `dyn` nhận mọi nguồn `thoa_dyn_trait` (concrete
    /// cài trait, `dyn` tổ tiên, `Show`) nên concrete→`dyn` trong Opt/map/Result/
    /// tuple/lồng hai lớp cũng qua; `da_nang` chặn nâng quá một lớp `Opt` mỗi ô
    /// (bài học `int → int??`, VD-241). Hàm thuần (không phát chẩn đoán) để
    /// `coerce` chỉ phát đúng một `VS0412` ở tầng ngoài khi không khớp.
    fn dyn_upcast_ok(&self, from: &Type, to: &Type) -> bool {
        self.dyn_upcast_ok_n(from, to, false)
    }

    fn dyn_upcast_ok_n(&self, from: &Type, to: &Type, da_nang: bool) -> bool {
        match (from, to) {
            (_, Type::DynTrait(tr)) => self.thoa_dyn_trait(from, tr),
            (Type::Opt(a), Type::Opt(b)) => self.dyn_upcast_ok_n(a, b, da_nang),
            // Nâng một lớp chỉ cho lá `dyn` (vd `dyn Sub → dyn Base?`) — nguồn
            // thường vào `T??` vẫn bị chối như cũ (`long-reject-d`, VD-241).
            (Type::DynTrait(_), Type::Opt(b)) => self.dyn_upcast_ok_n(from, b, da_nang),
            // **#250**: nâng đúng một lớp `Opt` khi lõi khác `same` (nếu giống thì
            // `coerce` đã xử ở tầng ngoài) và chưa nâng lần nào trên đường này
            // (`da_nang`) — giữ `int → int??`/`int → int?` trong container bị chối.
            (f, Type::Opt(b)) if !matches!(f, Type::Opt(_)) && !da_nang && !self.same(f, b) => {
                self.dyn_upcast_ok_n(f, b, true)
            }
            (Type::List(a), Type::List(b)) => self.dyn_upcast_ok_n(a, b, da_nang),
            (Type::Set(a), Type::Set(b)) => self.dyn_upcast_ok_n(a, b, da_nang),
            (Type::Stream(a), Type::Stream(b)) => self.dyn_upcast_ok_n(a, b, da_nang),
            (Type::Map(k1, v1), Type::Map(k2, v2)) => {
                self.dyn_upcast_ok_n(k1, k2, da_nang) && self.dyn_upcast_ok_n(v1, v2, da_nang)
            }
            (Type::Result(a1, b1), Type::Result(a2, b2)) => {
                self.dyn_upcast_ok_n(a1, a2, da_nang) && self.dyn_upcast_ok_n(b1, b2, da_nang)
            }
            // ST-11: tuple là `TypeRef{name:"tuple"}`; chỉ nới đúng tuple cùng arity.
            (Type::TypeRef { name: n1, args: a1 }, Type::TypeRef { name: n2, args: a2 })
                if n1 == "tuple" && n2 == "tuple" && a1.len() == a2.len() =>
            {
                a1.iter()
                    .zip(a2.iter())
                    .all(|(x, y)| self.dyn_upcast_ok_n(x, y, da_nang))
            }
            _ => self.same(from, to),
        }
    }

    /// **ST-514 #223**: `{error}` ở BẤT KỲ độ sâu nào (kể cả trần).
    /// **ST-514m**: đệ quy cả vào trường bản ghi/biến thể (trước đây mù với
    /// `Record(id)` — điểm mù ca C6); tự-tham-chiếu dừng bằng `seen`.
    pub(crate) fn chua_error_bat_ky(&self, t: &Type) -> bool {
        self.chua_err_rec(t, &mut Vec::new())
    }

    pub(crate) fn chua_err_rec(&self, t: &Type, seen: &mut Vec<(u8, u32)>) -> bool {
        match t {
            Type::Error | Type::Unknown => true,
            Type::List(a) | Type::Set(a) | Type::Stream(a) | Type::Opt(a) => {
                self.chua_err_rec(a, seen)
            }
            Type::Map(k, v) | Type::Result(k, v) => {
                self.chua_err_rec(k, seen) || self.chua_err_rec(v, seen)
            }
            Type::Fn(ps, r) => {
                ps.iter().any(|a| self.chua_err_rec(a, seen)) || self.chua_err_rec(r, seen)
            }
            Type::TypeRef { args, .. } => args.iter().any(|a| self.chua_err_rec(a, seen)),
            Type::Record(id) => {
                if seen.contains(&(0, id.0)) {
                    return false;
                }
                seen.push((0, id.0));
                let o_truong = self
                    .types
                    .rec(*id)
                    .is_some_and(|d| d.fields.iter().any(|f| self.chua_err_rec(&f.ty, seen)));
                let o_inst = self
                    .types
                    .rec_inst_of(*id)
                    .is_some_and(|(_, args)| args.iter().any(|a| self.chua_err_rec(a, seen)));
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
                        .any(|v| v.fields.iter().any(|f| self.chua_err_rec(&f.ty, seen)))
                })
            }
            _ => false,
        }
    }

    /// **ST-514 #223**: `{error}` LỒNG (độ sâu ≥ 1); trần `{error}` không tính (đường ST-28).
    pub(crate) fn chua_error_long(&self, t: &Type) -> bool {
        !matches!(t, Type::Error) && self.chua_error_bat_ky(t)
    }

    /// So khớp **cấu trúc**; `{error}` tương thích mọi kiểu (lan truyền im lặng).
    pub(crate) fn same(&self, a: &Type, b: &Type) -> bool {
        match (a, b) {
            (Type::Error, _) | (_, Type::Error) | (Type::Unknown, _) | (_, Type::Unknown) => true,
            (Type::Record(x), Type::Record(y)) => self.same_record(*x, *y),
            (Type::Enum(x), Type::Enum(y)) => self.same_enum(*x, *y),
            (Type::List(x), Type::List(y)) => self.same(x, y),
            (Type::Set(x), Type::Set(y)) => self.same(x, y),
            (Type::Stream(x), Type::Stream(y)) => self.same(x, y),
            (Type::DynTrait(a), Type::DynTrait(b)) => a == b,
            (Type::Map(k1, v1), Type::Map(k2, v2)) => self.same(k1, k2) && self.same(v1, v2),
            (Type::Opt(x), Type::Opt(y)) => self.same(x, y),
            (Type::Result(a1, b1), Type::Result(a2, b2)) => self.same(a1, a2) && self.same(b1, b2),
            (Type::Fn(p1, r1), Type::Fn(p2, r2)) => {
                p1.len() == p2.len()
                    && p1.iter().zip(p2.iter()).all(|(x, y)| self.same(x, y))
                    && self.same(r1, r2)
            }
            (Type::TypeRef { name: n1, args: a1 }, Type::TypeRef { name: n2, args: a2 }) => {
                n1 == n2
                    && a1.len() == a2.len()
                    && a1.iter().zip(a2.iter()).all(|(x, y)| self.same(x, y))
            }
            _ => a == b,
        }
    }

    /// ST-35: bản gốc ↔ bản instantiation **cùng tên enum** ⇒ coi là cùng họ (kiểm đối số ở
    /// `coerce_e` khi là literal); hai instantiation **khác đối số** vẫn **khác** (`Or[int,str] ≠ Or[str,int]`).
    fn same_enum(&self, x: EnumId, y: EnumId) -> bool {
        if x == y {
            return true;
        }
        let nx = self.types.enum_def(x).map(|d| d.name.clone());
        let ny = self.types.enum_def(y).map(|d| d.name.clone());
        match (self.types.enum_inst_of(x), self.types.enum_inst_of(y)) {
            (Some((b, _)), None) => ny.as_deref() == Some(b.as_str()),
            (None, Some((b, _))) => nx.as_deref() == Some(b.as_str()),
            _ => false,
        }
    }

    fn same_record(&self, x: RecId, y: RecId) -> bool {
        if x == y {
            return true;
        }
        let (Some(rx), Some(ry)) = (self.types.rec(x), self.types.rec(y)) else {
            return false;
        };
        // **VD-241 §6/B-B (A0, 2026-11-19)** — bản ghi so khớp theo **tên trường**; thứ tự khai báo
        // không quyết định (`{b: 1, a: "s"}` ≡ `{a: "s", b: 1}`).
        rx.fields.len() == ry.fields.len()
            && rx.fields.iter().all(|af| {
                ry.fields
                    .iter()
                    .find(|bf| bf.name == af.name)
                    .map(|bf| self.same(&af.ty, &bf.ty))
                    .unwrap_or(false)
            })
    }

    /// Ép `from` về `to` **có báo lỗi**: tự nâng `T → T?`, literal `int` ở vị trí `float` (§3.5).
    /// ST-35: `Hop[{error}]` (đã xoá generic) ⇒ bản ghi **gốc** `Hop`; `Or[..]` ⇒ enum gốc.
    pub(crate) fn chuan(&self, t: &Type) -> Type {
        if let Type::TypeRef { name, .. } = t {
            if let Some(id) = self.types.find_rec_base(name) {
                return Type::Record(id);
            }
            if let Some(id) = self.types.find_enum_base(name) {
                return Type::Enum(id);
            }
        }
        t.clone()
    }

    /// **ST-546 (soundness)**: nhìn `t` theo "họ generic + đối số" (`Hop[int]`, `Or[int,str]`)
    /// để so **chặt** trước khi `chuan` hạ `TypeRef` về bản gốc và làm mất đối số. Trả `None`
    /// với kiểu không generic.
    fn generic_family(&self, t: &Type) -> Option<(u8, String, Vec<Type>)> {
        match t {
            Type::Record(id) => self
                .types
                .rec_inst_of(*id)
                .map(|(n, args)| (0, n.clone(), args.clone())),
            Type::Enum(id) => self
                .types
                .enum_inst_of(*id)
                .map(|(n, args)| (1, n.clone(), args.clone())),
            Type::TypeRef { name, args }
                if !args.is_empty()
                    && (self.types.find_rec_base(name).is_some()
                        || self.types.find_enum_base(name).is_some()) =>
            {
                Some((2, name.clone(), args.clone()))
            }
            _ => None,
        }
    }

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
            self.diag(MISMATCH, msg, span);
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
        self.diag(MISMATCH, msg, span);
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
            let msg = format!(
                "{what}: cần `bool`, được `{}` — gợi ý: `not {ten}.is_empty()` (khác rỗng) hoặc `{ten}.is_empty()` (rỗng)",
                self.show(t)
            );
            self.diag(MISMATCH, msg, e.span());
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
    fn trich_dest(&self, dest: &Type) -> Option<(RecId, Vec<Type>)> {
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

    fn coerce_e_g(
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
            self.diag(
                MISMATCH,
                format!(
                    "`{what}`: `None` chỉ gán được cho `T?`, được `{}` (VD-238)",
                    self.types.show(to)
                ),
                e.span(),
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
    fn chan_doan_khoa_neu_chua_co(&mut self, span: Span, msg: String) {
        let da_co = self.diags.iter().any(|d| {
            d.code.short == MISMATCH.short
                && d.span == span
                && d.message.contains("so sánh bằng được theo cấu trúc")
        });
        if !da_co {
            self.diag(MISMATCH, msg, span);
        }
    }

    pub(crate) fn resolve_ann(&mut self, ty: &Type, span: Span) -> Type {
        match ty {
            Type::Int
            | Type::Float
            | Type::Size
            | Type::Duration
            | Type::Percent
            | Type::Str
            | Type::Bool
            | Type::Bytes
            | Type::Path
            | Type::Char
            | Type::Unit
            | Type::Never
            | Type::Error
            | Type::Unknown
            | Type::Record(_)
            | Type::Enum(_) => ty.clone(),
            Type::Opt(inner) => {
                let t = self.resolve_ann(inner, span);
                // **R2 (VD-178)**: `T??` hợp lệ — optional lồng tuỳ ý (`Opt[Opt[T]]`).
                Type::Opt(Box::new(t))
            }
            Type::List(t) => Type::List(Box::new(self.resolve_ann(t, span))),
            Type::Set(t) => {
                let e = self.resolve_ann(t, span);
                if !e.is_error() && !la_kieu_khoa_hop_le(&e, self.types) {
                    self.chan_doan_khoa_neu_chua_co(span, format!(
                        "phần tử `set[...]` phải là kiểu so sánh bằng được theo cấu trúc (không chứa `fn`/`chan`/`task`/`cap`/`dyn`/`stream` ở bất kỳ độ sâu nào), không dùng `{}`",
                        self.show(&e)));
                    return Type::Error;
                }
                Type::Set(Box::new(e))
            }
            Type::Stream(t) => Type::Stream(Box::new(self.resolve_ann(t, span))),
            Type::DynTrait(name) => {
                let exists =
                    name == "Show" || self.types.trait_methods.iter().any(|(t, _, _)| t == name);
                if !exists {
                    self.diag(NO_TYPE, format!("không tìm thấy trait `{name}`"), span);
                }
                Type::DynTrait(name.clone())
            }
            Type::Map(k, v) => {
                let kk = self.resolve_ann(k, span);
                let vv = self.resolve_ann(v, span);
                if !kk.is_error() && !la_kieu_khoa_hop_le(&kk, self.types) {
                    self.chan_doan_khoa_neu_chua_co(span, format!(
                        "khoá `map[...]` phải là kiểu so sánh bằng được theo cấu trúc (không chứa `fn`/`chan`/`task`/`cap`/`dyn`/`stream` ở bất kỳ độ sâu nào), không dùng `{}`",
                        self.show(&kk)));
                    return Type::Error;
                }
                Type::Map(Box::new(kk), Box::new(vv))
            }
            Type::Result(a, b) => Type::Result(
                Box::new(self.resolve_ann(a, span)),
                Box::new(self.resolve_ann(b, span)),
            ),
            Type::Fn(args, ret) => Type::Fn(
                args.iter()
                    .map(|a| self.resolve_ann(a, span))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                Box::new(self.resolve_ann(ret, span)),
            ),
            Type::TypeRef { name, args } => {
                // ST-28: `T` là **tham số kiểu** đang có hiệu lực ⇒ giữ nguyên làm **dấu** để
                // hợp nhất ở call-site; nơi dùng cho thân hàm sẽ được `erase_gen` xoá thành `{error}`.
                if args.is_empty() && self.generic_scope.iter().any(|g| g == name) {
                    return Type::TypeRef {
                        name: name.clone(),
                        args: Vec::new(),
                    };
                }
                self.resolve_named(name, args, span)
            }
        }
    }

    fn resolve_named(&mut self, name: &str, args: &[Type], span: Span) -> Type {
        // **ST-72 (VD-106 (1))**: `cap[Dir|File|Net|Proc|Env|Term]` — kiểu quyền **dựng sẵn**.
        // Đối số **không** resolve như kiểu thường: `Dir/File/…` **không** có nghĩa ngoài `cap`
        // (tránh biến chúng thành kiểu toàn cục).
        if name == "cap" || name == "Cap" {
            return self.resolve_cap(args, span);
        }
        let resolved: Vec<Type> = args.iter().map(|a| self.resolve_ann(a, span)).collect();
        // **VD-222** — Json=EnumId(0)·Error/AnyError/Span tra theo tên (ST-410d: .vish có prelude).
        if args.is_empty() {
            match name {
                "Json" => return Type::Enum(vis_hir::ty::EnumId(0)),
                "Error" | "AnyError" => {
                    return Type::Record(
                        self.types
                            .rec_by_name("Error")
                            .unwrap_or(vis_hir::ty::RecId(0)),
                    );
                }
                "Span" => {
                    return Type::Record(
                        self.types
                            .rec_by_name("Span")
                            .unwrap_or(vis_hir::ty::RecId(2)),
                    );
                }
                _ => {}
            }
        }
        match (name, resolved.len()) {
            ("list", 1) => return Type::List(Box::new(resolved[0].clone())),
            ("set", 1) => {
                if !resolved[0].is_error() && !la_kieu_khoa_hop_le(&resolved[0], self.types) {
                    self.chan_doan_khoa_neu_chua_co(span, format!(
                        "phần tử `set[...]` phải là kiểu so sánh bằng được theo cấu trúc (không chứa `fn`/`chan`/`task`/`cap`/`dyn`/`stream` ở bất kỳ độ sâu nào), không dùng `{}`",
                        self.show(&resolved[0])));
                    return Type::Error;
                }
                return Type::Set(Box::new(resolved[0].clone()));
            }
            ("stream", 1) => return Type::Stream(Box::new(resolved[0].clone())),
            ("map", 2) => {
                if !resolved[0].is_error() && !la_kieu_khoa_hop_le(&resolved[0], self.types) {
                    self.chan_doan_khoa_neu_chua_co(span, format!(
                        "khoá `map[...]` phải là kiểu so sánh bằng được theo cấu trúc (không chứa `fn`/`chan`/`task`/`cap`/`dyn`/`stream` ở bất kỳ độ sâu nào), không dùng `{}`",
                        self.show(&resolved[0])));
                    return Type::Error;
                }
                return Type::Map(Box::new(resolved[0].clone()), Box::new(resolved[1].clone()));
            }
            // **ST-61 (VD-96)**: `Chan[T]` — kênh đệm hữu hạn (kiểu dựng sẵn, như `Task`).
            ("Chan" | "chan", 1) => {
                return Type::TypeRef {
                    name: "Chan".into(),
                    args: vec![resolved[0].clone()],
                }
            }
            // **ST-60 (VD-95 (3))**: `Task[T]` — kiểu dựng sẵn của tác vụ `async`.
            ("Task" | "task", 1) => {
                return Type::TypeRef {
                    name: "Task".into(),
                    args: vec![resolved[0].clone()],
                }
            }
            ("Result" | "result", 2) => {
                return Type::Result(Box::new(resolved[0].clone()), Box::new(resolved[1].clone()))
            }
            ("Option" | "option", 1) => return Type::Opt(Box::new(resolved[0].clone())),
            // ST-11 mã hoá kiểu tuple là `TypeRef{name:"tuple"}` — giữ nguyên (kiểu cấu trúc).
            ("tuple", _) => {
                return Type::TypeRef {
                    name: "tuple".into(),
                    args: resolved,
                }
            }
            (_, 0) => {
                if let Some(t) = Type::builtin(name) {
                    return t;
                }
            }
            _ => {}
        }
        // ST-35: tham số kiểu **đang có hiệu lực** (`T` trong `fn f[T]`) ⇒ giữ ký hiệu.
        if resolved.is_empty() && self.generic_scope.iter().any(|g| g == name) {
            return Type::TypeRef {
                name: name.to_string(),
                args: Vec::new(),
            };
        }
        // **#249-A**: đối số còn ký hiệu generic (`Hop[T]` trong thân/sig generic) ⇒
        // giữ `TypeRef` ký hiệu, không chốt về instantiation ký hiệu trong bảng
        // (instantiation đó chỉ dựng để `self` đọc trường ở tầng hạ). Nếu chốt ở
        // đây, kiểu trả `Hop[T]` thành `Record(Hop[T])` và `thay_gen` tại call-site
        // không thay được nữa.
        if resolved
            .iter()
            .any(|t| matches!(t, Type::TypeRef { args, .. } if args.is_empty()))
        {
            return Type::TypeRef {
                name: name.to_string(),
                args: resolved,
            };
        }
        // ST-35: kiểu **người dùng generic** — instantiation đã dựng trong bảng, hoặc bản gốc.
        if let Some(id) = self.types.find_rec_inst(name, &resolved) {
            return Type::Record(id);
        }
        if let Some(id) = self.types.find_enum_inst(name, &resolved) {
            return Type::Enum(id);
        }
        if resolved.is_empty() {
            if let Some(id) = self.types.find_rec_base(name) {
                return Type::Record(id);
            }
            if let Some(id) = self.types.find_enum_base(name) {
                return Type::Enum(id);
            }
        }
        // VD-48(a): kiểu **ngoài VS0** (`ref`, `set`, `stream`, …) vẫn là `VS0301` (thông điệp nói rõ "chưa hỗ trợ (VD-43)").
        let msg = if name == "void" {
            "kiểu `void` chưa hỗ trợ — dùng `-> ()` hoặc bỏ hẳn `->` khi hàm không trả về"
                .to_string()
        } else if let Some(goi_y) = match name {
            // **ST-642 (VD-703)**: tên kiểu viết hoa kiểu Rust/C# — ViScript dùng chữ thường.
            "String" => Some("str"),
            "Int" | "Integer" => Some("int"),
            "Float" | "Double" => Some("float"),
            "Bool" | "Boolean" => Some("bool"),
            "Char" => Some("char"),
            // **ST-649 (VD-709)**: tên container kiểu Python/Java/C#/JS.
            "dict" | "Dict" | "Map" => Some("map"),
            "List" | "Array" | "array" => Some("list"),
            "Set" => Some("set"),
            _ => None,
        } {
            format!("kiểu `{name}` không tồn tại — ViScript dùng `{goi_y}`")
        } else if vd238::la_kieu_ngoai_vs0(name) {
            format!(
                "kiểu `{name}` chưa hỗ trợ — thuộc vis-std/vòng 2; dùng kiểu khác hoặc bỏ chú thích"
            )
        } else {
            format!(
                "tên không tồn tại: kiểu `{name}` chưa hỗ trợ (VD-43) và không được khai trong tệp"
            )
        };
        self.diag(NO_TYPE_NAME, msg, span);
        Type::Error
    }

    /// `cap[X]`: đúng 1 đối số, `X` ∈ {Dir, File, Net, Proc, Env, Term}; biểu diễn
    /// `TypeRef{"cap", [TypeRef{X}]}` (rẻ: dùng lại `TypeRef`, không thêm biến thể `Type`).
    fn resolve_cap(&mut self, args: &[Type], span: Span) -> Type {
        const KINDS: [&str; 6] = ["Dir", "File", "Net", "Proc", "Env", "Term"];
        if args.len() != 1 {
            self.diag(
                NO_TYPE,
                format!(
                    "`cap` cần đúng 1 tham số (Dir/File/Net/Proc/Env/Term), được {}",
                    args.len()
                ),
                span,
            );
            return Type::Error;
        }
        let kind = match &args[0] {
            Type::TypeRef { name, args } if args.is_empty() => name.clone(),
            _ => {
                self.diag(
                    NO_TYPE,
                    "tham số `cap[...]` phải là một trong Dir/File/Net/Proc/Env/Term".to_string(),
                    span,
                );
                return Type::Error;
            }
        };
        if !KINDS.contains(&kind.as_str()) {
            self.diag(
                NO_TYPE,
                format!(
                    "kiểu quyền `{kind}` không hợp lệ — chỉ Dir/File/Net/Proc/Env/Term (VD-106)"
                ),
                span,
            );
            return Type::Error;
        }
        Type::TypeRef {
            name: "cap".into(),
            args: vec![Type::TypeRef {
                name: kind,
                args: Vec::new(),
            }],
        }
    }

    // ----- duyệt chương trình -----

    /// **VD-265** — chữ ký phương thức `impl` vào `sigs`/`env` (cùng quy tắc hàm cấp tệp:
    /// giữ `TypeRef{"T"}` khi hợp nhất call-site, thân dùng bản đã xoá generic).
    /// Không đẩy vào `item_types` (tên phương thức không phải item cấp tệp).
    pub(crate) fn dang_ky_sig_phuong_thuc(&mut self, f: &HFn, recv: Option<&Type>) {
        let luu = std::mem::take(&mut self.generic_scope);
        self.generic_scope = f.generics.clone();
        let raw_params: Vec<Type> = f
            .params
            .iter()
            .map(|p| {
                // **VD-270**: `self` của `impl Hop[T]` mang kiểu nhận **còn ký hiệu**
                // (`TypeRef{"Hop", [T]}`) để `hop_nhat` buộc được `T` từ đối số thật
                // (`Hop[int]`) rồi thay vào kiểu trả. HParam.ty vẫn `{error}` (VD-262) nên
                // chỉ chèn ở đây — thân phương thức không đổi chẩn đoán.
                if p.is_self && !f.generics.is_empty() {
                    if let Some(t) = recv {
                        return t.clone();
                    }
                }
                self.resolve_ann(&p.ty, p.span)
            })
            .collect();
        let raw_ret = self.resolve_ann(&f.ret, f.span);
        self.generic_scope = luu;
        let params: Vec<Type> = raw_params
            .iter()
            .map(|t| self.chuan(&erase_gen(t, &f.generics)))
            .collect();
        let ret = self.chuan(&erase_gen(&raw_ret, &f.generics));
        let ty = Type::Fn(params.clone().into_boxed_slice(), Box::new(ret.clone()));
        self.set_ty(f.sym, ty);
        if let Some(slot) = self.sigs.get_mut(f.sym as usize) {
            *slot = Some(FnSig {
                name: f.name.clone(),
                is_async: f.is_async,
                params: f
                    .params
                    .iter()
                    .zip(params.iter())
                    .map(|(p, t)| (p.name.clone(), t.clone(), p.default.is_some(), p.named))
                    .collect(),
                ret,
                variadic: f.params.last().map(|p| p.variadic).unwrap_or(false),
                generics: f.generics.clone(),
                raw_params,
                raw_ret,
            });
        }
    }
}

pub(crate) use hop_khoa::la_kieu_khoa_hop_le;
