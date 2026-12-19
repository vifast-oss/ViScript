// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A1** — hợp nhất generic, so khớp, dyn-upcast, `same`, `chuan`.

use crate::tyck::*;

impl<'a> Checker<'a> {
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
                            let shown_da = self.types.show(da);
                            let shown_that = self.types.show(that);
                            self.diag_mau(
                                MISMATCH,
                                "t0317",
                                span,
                                &[(ten).to_string(), (name).to_string(), shown_da, shown_that],
                            );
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
                // **ST-1369**: `ref[T]`/`weak[T]` trong chữ ký generic — buộc `T` theo vị trí.
                if (name == "ref" || name == "Ref" || name == "weak" || name == "Weak")
                    && args.len() == 1
                {
                    let cung_ho = |n: &str| {
                        (name.eq_ignore_ascii_case("ref") && n.eq_ignore_ascii_case("ref"))
                            || (name.eq_ignore_ascii_case("weak") && n.eq_ignore_ascii_case("weak"))
                    };
                    return match that {
                        Type::TypeRef { name: n2, args: a2 } if cung_ho(n2) && a2.len() == 1 => {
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

    pub(super) fn hop_nhat_loi(&mut self, mau: &Type, that: &Type, ten: &str, span: Span) -> bool {
        let (mau_s, that_s) = (self.types.show(mau), self.types.show(that));
        let msg = format!("`{ten}`: cần `{mau_s}`, được `{that_s}`");
        self.diag_msg(
            MISMATCH,
            msg,
            span,
            vis_diag::MsgId::TypeMismatch,
            vec![String::new(), mau_s, that_s],
        );
        false
    }

    pub(crate) fn co_show(&self, ty: &Type) -> bool {
        // ST-412c: gần như mọi giá trị Viscript có `show()`; từ chối hàm/kiểu chưa phân giải.
        !matches!(ty, Type::Fn(_, _) | Type::TypeRef { .. })
    }

    pub(super) fn co_impl_trait(&self, ty: &Type, tr: &str) -> bool {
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
        // **ST-808 (đóng #249)**: tham số kiểu `T` có ràng buộc `T: Trait` (hoặc `T: Sub` kế thừa
        // `Base`) thoả `dyn Trait`/`dyn Base` ngay trong thân hàm/method generic.
        if let Type::TypeRef { name, args } = from {
            if args.is_empty() && self.gens_than.iter().any(|g| g == name) {
                return self.than_co_bound(name, tr);
            }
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
            return self.trait_ke_thua(b, tr);
        }
        if tr == "Show" {
            return self.co_show(from);
        }
        if tr == "Ord" {
            return self.co_ord(from);
        }
        if tr == "Hash" {
            return self.co_hash(from);
        }
        if tr == "Default" {
            return self.co_default(from);
        }
        self.co_impl_trait(from, tr)
    }

    /// **ST-808**: trait `tr` có tồn tại trong chương trình (dựng sẵn `Show`/`Eq`/`Json` hoặc
    /// khai báo `trait`) không.
    pub(crate) fn trait_ton_tai(&self, tr: &str) -> bool {
        matches!(tr, "Show" | "Eq" | "Json" | "Default" | "Ord" | "Hash")
            || self.declared_traits.contains(tr)
            || self.types.trait_methods.iter().any(|(t, _, _)| t == tr)
    }

    /// **ST-808**: kiểm mọi tên trait khai báo trong `[T: A + B]` đều tồn tại, thiếu ⇒ `VS0303`.
    pub(crate) fn kiem_khai_bounds(&mut self, bounds: &[(String, Vec<String>)], span: Span) {
        for (param, traits) in bounds {
            for tr in traits {
                if !self.trait_ton_tai(tr) {
                    self.diag_mau(
                        NO_TYPE_NAME,
                        "t0262",
                        span,
                        &[(param).to_string(), (tr).to_string()],
                    );
                }
            }
        }
    }

    /// **ST-808**: `sub` có là `sup` hoặc kế thừa (trực tiếp/bắc cầu) từ `sup` không.
    pub(crate) fn trait_ke_thua(&self, sub: &str, sup: &str) -> bool {
        if sub == sup {
            return true;
        }
        if self
            .types
            .trait_methods
            .iter()
            .any(|(t, _, sig)| t == sub && sig.origin == sup)
        {
            return true;
        }
        let mut stack: Vec<&str> = vec![sub];
        let mut seen: Vec<&str> = Vec::new();
        while let Some(cur) = stack.pop() {
            if seen.contains(&cur) {
                continue;
            }
            seen.push(cur);
            if let Some(supers) = self.trait_supers.get(cur) {
                for s in supers {
                    if s == sup {
                        return true;
                    }
                    stack.push(s.as_str());
                }
            }
        }
        false
    }

    /// **ST-808**: danh sách ràng buộc trait khai báo trực tiếp cho tham số kiểu `gname` trong thân.
    pub(crate) fn bounds_cua(&self, gname: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (p, trs) in &self.bounds_than {
            if p == gname {
                for tr in trs {
                    if !out.contains(tr) {
                        out.push(tr.clone());
                    }
                }
            }
        }
        out
    }

    /// **ST-808**: tham số kiểu `gname` trong thân đang kiểm có thoả trait `tr` (kể cả qua siêu-trait) không.
    pub(crate) fn than_co_bound(&self, gname: &str, tr: &str) -> bool {
        self.bounds_than
            .iter()
            .filter(|(p, _)| p == gname)
            .flat_map(|(_, trs)| trs.iter())
            .any(|b| self.trait_ke_thua(b, tr))
    }

    /// **ST-808**: ghép ràng buộc kế thừa từ kiểu nhận của `impl Box[T]:` (ánh xạ theo vị trí
    /// tham số kiểu của `type Box[T: Greet]`) với ràng buộc riêng của phương thức.
    pub(crate) fn bounds_cho_impl(
        &self,
        recv: Option<&Type>,
        own: &[(String, Vec<String>)],
    ) -> Vec<(String, Vec<String>)> {
        let mut out = own.to_vec();
        let Some(Type::TypeRef { name, args }) = recv else {
            return out;
        };
        let Some((params, tbounds)) = self.type_bounds.get(name) else {
            return out;
        };
        for (i, arg) in args.iter().enumerate() {
            let Type::TypeRef {
                name: aname,
                args: aargs,
            } = arg
            else {
                continue;
            };
            if !aargs.is_empty() {
                continue;
            }
            let Some(pname) = params.get(i) else {
                continue;
            };
            for (bp, btrs) in tbounds {
                if bp == pname {
                    out.push((aname.clone(), btrs.clone()));
                }
            }
        }
        out
    }

    /// **ST-808**: kiểm `ty` có hỗ trợ `Eq` (nguyên thuỷ cấu trúc, container đệ quy, hoặc
    /// `derives Eq` / `impl Eq`) không. `float` không có `Eq` toàn phần (khớp `derives Eq`).
    fn co_eq(&self, ty: &Type) -> bool {
        if self.co_impl_trait(ty, "Eq") {
            return true;
        }
        match ty {
            Type::Error
            | Type::Unknown
            | Type::Never
            | Type::Int
            | Type::Str
            | Type::Bool
            | Type::Char
            | Type::Bytes
            | Type::Path
            | Type::Instant
            | Type::DateTime
            | Type::TimeZone
            | Type::ZonedDateTime
            | Type::PlainDate
            | Type::PlainTime
            | Type::PlainDateTime
            | Type::Size
            | Type::Duration
            | Type::Percent
            | Type::Unit => true,
            Type::List(a) | Type::Set(a) | Type::Opt(a) => self.co_eq(a),
            Type::Map(k, v) | Type::Result(k, v) => self.co_eq(k) && self.co_eq(v),
            Type::TypeRef { name, args } if name == "tuple" => args.iter().all(|a| self.co_eq(a)),
            _ => false,
        }
    }

    /// **ST-1388**: kiểu `ty` có `Ord`/`Hash` (so/băm toàn phần, không float/fn) không.
    pub(crate) fn co_ord(&self, ty: &Type) -> bool {
        if self.co_impl_trait(ty, "Ord") {
            return true;
        }
        self.co_so_sanh_sau(ty, &mut Vec::new())
    }

    pub(crate) fn co_hash(&self, ty: &Type) -> bool {
        if self.co_impl_trait(ty, "Hash") {
            return true;
        }
        self.co_so_sanh_sau(ty, &mut Vec::new())
    }

    fn co_so_sanh_sau(&self, ty: &Type, da: &mut Vec<(u8, u32)>) -> bool {
        match ty {
            Type::Error
            | Type::Unknown
            | Type::Never
            | Type::Int
            | Type::Str
            | Type::Bool
            | Type::Char
            | Type::Bytes
            | Type::Path
            | Type::Instant
            | Type::DateTime
            | Type::TimeZone
            | Type::ZonedDateTime
            | Type::PlainDate
            | Type::PlainTime
            | Type::PlainDateTime
            | Type::Size
            | Type::Duration
            | Type::Percent
            | Type::Unit => true,
            Type::Float | Type::Fn(..) | Type::DynTrait(_) => false,
            Type::List(a) | Type::Set(a) | Type::Opt(a) | Type::Stream(a) => {
                self.co_so_sanh_sau(a, da)
            }
            Type::Map(a, b) | Type::Result(a, b) => {
                self.co_so_sanh_sau(a, da) && self.co_so_sanh_sau(b, da)
            }
            Type::TypeRef { name, args } => match name.as_str() {
                "cap" | "Chan" | "Task" | "ref" | "weak" | "stream" | "AtomicInt"
                | "AtomicBool" | "Mutex" => false,
                "tuple" => args.iter().all(|a| self.co_so_sanh_sau(a, da)),
                _ if args.is_empty() => true,
                _ => args.iter().all(|a| self.co_so_sanh_sau(a, da)),
            },
            Type::Record(id) => {
                if !da.contains(&(0, id.0)) {
                    da.push((0, id.0));
                    let ok = self
                        .types
                        .rec(*id)
                        .map(|r| r.fields.iter().all(|f| self.co_so_sanh_sau(&f.ty, da)))
                        .unwrap_or(true);
                    da.pop();
                    ok
                } else {
                    true
                }
            }
            Type::Enum(id) => {
                if !da.contains(&(1, id.0)) {
                    da.push((1, id.0));
                    let ok = self
                        .types
                        .enum_def(*id)
                        .map(|e| {
                            e.variants
                                .iter()
                                .all(|v| v.fields.iter().all(|f| self.co_so_sanh_sau(&f.ty, da)))
                        })
                        .unwrap_or(true);
                    da.pop();
                    ok
                } else {
                    true
                }
            }
        }
    }

    fn co_default(&self, ty: &Type) -> bool {
        if self.co_impl_trait(ty, "Default") {
            return true;
        }
        self.co_default_sau(ty, &mut Vec::new())
    }

    fn co_default_sau(&self, ty: &Type, da: &mut Vec<(u8, u32)>) -> bool {
        match ty {
            Type::Error | Type::Unknown | Type::Never => true,
            Type::Fn(..) | Type::DynTrait(_) => false,
            Type::List(_) | Type::Set(_) | Type::Map(..) | Type::Opt(_) => true,
            Type::Result(a, b) => self.co_default_sau(a, da) || self.co_default_sau(b, da),
            Type::TypeRef { name, args } => match name.as_str() {
                "cap" | "Chan" | "Task" | "ref" | "weak" | "stream" | "AtomicInt"
                | "AtomicBool" | "Mutex" => false,
                "tuple" => args.iter().all(|a| self.co_default_sau(a, da)),
                _ if args.is_empty() => true,
                _ => false,
            },
            Type::Record(id) => {
                if da.contains(&(0, id.0)) {
                    return false;
                }
                da.push((0, id.0));
                let ok = self
                    .types
                    .rec(*id)
                    .map(|r| r.fields.iter().all(|f| self.co_default_sau(&f.ty, da)))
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
                    .types
                    .enum_def(*id)
                    .map(|e| {
                        e.variants
                            .iter()
                            .any(|v| v.fields.iter().all(|f| self.co_default_sau(&f.ty, da)))
                    })
                    .unwrap_or(false);
                da.pop();
                ok
            }
            _ => true,
        }
    }

    /// **ST-808**: kiểm kiểu `ty` có thoả ràng buộc trait `tr` không.
    pub(crate) fn thoa_bound(&self, ty: &Type, tr: &str) -> bool {
        if matches!(ty, Type::Error | Type::Unknown | Type::Never) {
            return true;
        }
        // Trait không tồn tại đã báo `VS0303` ở khai báo — không phát thêm `VS0412` dây chuyền.
        if !self.trait_ton_tai(tr) {
            return true;
        }
        if let Type::TypeRef { name, args } = ty {
            if args.is_empty() && self.gens_than.iter().any(|g| g == name) {
                return self.than_co_bound(name, tr);
            }
        }
        if tr == "Show" {
            if self.co_show(ty) {
                return true;
            }
            if let Type::TypeRef { name, args } = ty {
                return !args.is_empty()
                    && (name == "tuple"
                        || self.types.find_rec_base(name).is_some()
                        || self.types.find_enum_base(name).is_some());
            }
            return false;
        }
        if tr == "Eq" {
            return self.co_eq(ty);
        }
        if tr == "Ord" {
            return self.co_ord(ty);
        }
        if tr == "Hash" {
            return self.co_hash(ty);
        }
        if tr == "Default" {
            return self.co_default(ty);
        }
        if let Type::TypeRef { name, args } = ty {
            if !args.is_empty()
                && (self.types.find_rec_base(name).is_some()
                    || self.types.find_enum_base(name).is_some())
            {
                if self.impl_traits.contains(&(name.clone(), tr.to_string())) {
                    return true;
                }
                if let Some(id) = self.types.find_rec_inst(name, args) {
                    return self.thoa_dyn_trait(&Type::Record(id), tr);
                }
                if let Some(id) = self.types.find_enum_inst(name, args) {
                    return self.thoa_dyn_trait(&Type::Enum(id), tr);
                }
                if let Some(id) = self.types.find_rec_base(name) {
                    return self.thoa_dyn_trait(&Type::Record(id), tr);
                }
                if let Some(id) = self.types.find_enum_base(name) {
                    return self.thoa_dyn_trait(&Type::Enum(id), tr);
                }
            }
        }
        self.thoa_dyn_trait(ty, tr)
    }

    /// **ST-808**: kiểm mọi ràng buộc trait của hàm/method/kiểu tại điểm gọi với bảng `bang`.
    pub(crate) fn kiem_bounds_goi(
        &mut self,
        bounds: &[(String, Vec<String>)],
        bang: &[(String, Type)],
        ten: &str,
        span: Span,
    ) {
        for (param, traits) in bounds {
            let Some((_, ty)) = bang.iter().find(|(n, _)| n == param) else {
                continue;
            };
            for tr in traits {
                if !self.thoa_bound(ty, tr) {
                    let ty_s = self.show(ty);
                    self.diag_msg(
                        MISMATCH,
                        format!("`{ten}`: kiểu `{ty_s}` cho `{param}` không cài đặt trait `{tr}`"),
                        span,
                        vis_diag::MsgId::TraitBoundMissing,
                        vec![ty_s, param.clone(), tr.clone()],
                    );
                }
            }
        }
    }

    /// **ST-808**: kiểm ràng buộc của `type`/`enum` generic tại điểm khởi tạo `Ten[args...]`.
    pub(crate) fn kiem_bounds_kieu(&mut self, ten: &str, args: &[Type], span: Span) {
        let Some((params, bounds)) = self.type_bounds.get(ten).cloned() else {
            return;
        };
        if params.len() != args.len() {
            return;
        }
        let bang: Vec<(String, Type)> = params.into_iter().zip(args.iter().cloned()).collect();
        self.kiem_bounds_goi(&bounds, &bang, ten, span);
    }

    /// **ST-516 (#238)**: chiều `dyn → dyn` tổ tiên đệ quy qua container.
    /// **ST-517 (#250)**: lá đích `dyn` nhận mọi nguồn `thoa_dyn_trait` (concrete
    /// cài trait, `dyn` tổ tiên, `Show`) nên concrete→`dyn` trong Opt/map/Result/
    /// tuple/lồng hai lớp cũng qua; `da_nang` chặn nâng quá một lớp `Opt` mỗi ô
    /// (bài học `int → int??`, VD-241). Hàm thuần (không phát chẩn đoán) để
    /// `coerce` chỉ phát đúng một `VS0412` ở tầng ngoài khi không khớp.
    pub(super) fn dyn_upcast_ok(&self, from: &Type, to: &Type) -> bool {
        self.dyn_upcast_ok_n(from, to, false)
    }

    pub(super) fn dyn_upcast_ok_n(&self, from: &Type, to: &Type, da_nang: bool) -> bool {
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
    /// **ST-815** — kiểu trả của closure `unwrap_or_else` có khớp `T` theo **luật ép của
    /// ngôn ngữ** không: `same`, promotion **một lớp** `U → U?`, hoặc nới cụ thể → `dyn Trait`.
    /// (`Error`/`Unknown` do `same` đã coi là tương thích.)
    pub(crate) fn ret_khop(&self, ret: &Type, t: &Type) -> bool {
        if self.same(ret, t) {
            return true;
        }
        if matches!(t, Type::Opt(_)) && self.same(&Type::Opt(Box::new(ret.clone())), t) {
            return true;
        }
        if let Type::DynTrait(tr) = t {
            return self.thoa_dyn_trait(ret, tr);
        }
        false
    }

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
    pub(super) fn same_enum(&self, x: EnumId, y: EnumId) -> bool {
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

    pub(super) fn same_record(&self, x: RecId, y: RecId) -> bool {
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
    pub(super) fn generic_family(&self, t: &Type) -> Option<(u8, String, Vec<Type>)> {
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
}
