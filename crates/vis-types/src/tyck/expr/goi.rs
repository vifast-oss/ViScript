// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-285 (VD-272)** — nhánh **gọi** của `tyck/expr.rs`: `kiem_call`, `kiem_args`,
//! `kiem_method` — tách nguyên văn (R0 refactor, 0 đổi hành vi).
//!
//! Mô-đun con của `tyck::expr` nên dùng chung `diag`/`coerce`/`kiem_expr`/`phu` của cha.
//! `kiem_args`/`kiem_method` giữ `pub(crate)` vì `tyck/tuy_chon.rs` gọi trực tiếp.

use vis_hir::hir::HExpr;
use vis_hir::ty::Type;

use super::super::sig::FnSig;
use super::super::{Checker, ARG_COUNT, MISMATCH, NO_TYPE};
use super::phu::{self, builtin_is_value};
use vis_hir::builtin_method::{BuiltinMethodId, DacThu, RecvKind};

impl<'a> Checker<'a> {
    pub(super) fn kiem_call(
        &mut self,
        callee: &HExpr,
        args: &[HExpr],
        named: &[(String, HExpr)],
        span: vis_syntax::Span,
    ) -> Type {
        // **ST-302 (#8)**: builtin nội bộ của `derives Json` — thân sinh đã đúng kiểu, không
        // cho người dùng viết `$json:`; trả `{error}` để coercion của `Return` chấp nhận.
        if let HExpr::Var { name, .. } = callee {
            if name.starts_with("$json:") {
                return Type::Error;
            }
            // **ST-821**: `in`/`not in` hạ thành `$in` — kiểm 5 kiểu vế phải, trả `bool`.
            if name == "$in" {
                return self.kiem_in(args, span);
            }
        }
        // Hàm dựng sẵn: kiểm **chữ ký** (ST-12b BLOCKER #3) — cả khi `sym = None` lẫn khi `sym`
        // trỏ tới ký hiệu `SymKind::Builtin` (ST-11 khai 8 tên dựng sẵn).
        if let HExpr::Var { name, sym, .. } = callee {
            // ST-26: `std.<module>.<fn>` — kiểm chữ ký theo bảng `vis_hir::stdlib`.
            if let Some(t) = self.kiem_std(name, args, named, span) {
                return t;
            }
            let la_builtin = match sym {
                None => builtin_is_value(name),
                Some(id) => self.symbols.kind_of(*id) == Some(crate::lower::SymKind::Builtin),
            };
            // ST-50: **lệnh shell** dựng bởi bộ hạ cũng kiểm chữ ký (`where`/`each`/`select`/
            // `get`/`sort_by` không nằm trong 8 tên giá trị dựng sẵn nhưng là Call có tên).
            let la_lenh = matches!(
                name.as_str(),
                "where" | "each" | "select" | "get" | "sort_by" | "assert"
            );
            if la_builtin || la_lenh {
                // **ST-783**: đối số có tên vẫn phải được kiểm kiểu (trước đây bị bỏ qua hoàn
                // toàn cho builtin/lenh ⇒ `sort_by(xs, f, --desc: khong_ton_tai)` check xanh).
                for (_, a) in named {
                    let _ = self.kiem_expr(a);
                }
                if let Some(t) = phu::kiem_builtin_sig(self, name, args, span) {
                    return t;
                }
                if let Some(t) = self.kiem_builtin(name, args, span) {
                    return t;
                }
            }
        }
        // 0) Phương thức lõi (ST-13, VD-47) + **VD-269** `recv?.m(…)`.
        if let Some(t) = self.kiem_goi_field(callee, args, named, span) {
            return t;
        }
        // Hàm **khai trong tệp**: dùng chữ ký đầy đủ (có tên + mặc định).
        let sig = match callee {
            HExpr::Var { sym: Some(id), .. } => self.sig_of(*id).cloned(),
            _ => None,
        };
        if let Some(sig) = sig {
            self.kiem_args(&sig, args, named, span);
            // **ST-60 (VD-90)**: gọi `async fn` ⇒ `Task[ret]`; `--tên` chưa hỗ trợ cho async.
            if sig.is_async && !named.is_empty() {
                self.diag(
                    MISMATCH,
                    "gọi `async fn` chỉ nhận đối số **vị trí** (không `--tên`) — nợ R10",
                    span,
                );
            }
            if sig.generics.is_empty() {
                return if sig.is_async {
                    Type::TypeRef {
                        name: "Task".into(),
                        args: vec![sig.ret],
                    }
                } else {
                    sig.ret
                };
            }
            // ST-28: **hợp nhất** kiểu khai báo (còn `T`) với kiểu đối số thật ⇒ suy `T`; mâu thuẫn
            // ⇒ `VS0412`. Kiểu trả sau khi thay `T` ⇒ giữ được kiểm tĩnh ở ngữ cảnh
            // (`let n: int = lay("x")` ⇒ `VS0412`).
            let arg_tys: Vec<Type> = args.iter().map(|a| self.kiem_expr(a)).collect();
            let mut bang: Vec<(String, Type)> = Vec::new();
            for (i, t) in arg_tys.iter().enumerate() {
                if let Some(raw) = sig.raw_params.get(i) {
                    let raw = raw.clone();
                    self.hop_nhat(&raw, t, &sig.generics, &mut bang, &sig.name, args[i].span());
                }
            }
            for (n, a) in named {
                if let Some(idx) = sig.params.iter().position(|p| &p.0 == n) {
                    if let Some(raw) = sig.raw_params.get(idx).cloned() {
                        let t = self.kiem_expr(a);
                        self.hop_nhat(&raw, &t, &sig.generics, &mut bang, &sig.name, a.span());
                    }
                }
            }
            // **ST-808 (đóng #249)**: kiểm mọi ràng buộc trait `[T: A + B]` sau hợp nhất.
            self.kiem_bounds_goi(&sig.generic_bounds, &bang, &sig.name, span);
            // B′: đối số là record literal ẩn danh mà đích đã chốt cụ thể sau khi
            // thay tham số kiểu thì ghi ngược id (instantiation nếu có trong bảng,
            // không thì id gốc cùng tên). Bỏ qua khi trường nào mang {error}.
            for (i, a) in args.iter().enumerate() {
                let Some(raw) = sig.raw_params.get(i) else {
                    continue;
                };
                let want_raw = crate::tyck::thay_gen(raw, &bang);
                let want_chuan = self.chuan(&want_raw);
                let id_opt = match &want_chuan {
                    Type::Record(id) => Some(*id),
                    Type::TypeRef { name, args } if !args.is_empty() => self
                        .types
                        .find_rec_inst(name, args)
                        .or_else(|| self.types.find_rec_base(name)),
                    _ => None,
                };
                if let (
                    Some(id),
                    HExpr::Record {
                        ty: Type::Record(from_id),
                        ..
                    },
                ) = (id_opt, a)
                {
                    let an_danh = self
                        .types
                        .rec(*from_id)
                        .is_some_and(|d| d.name.is_none() && d.anonymous);
                    let co_loi = self
                        .types
                        .rec(*from_id)
                        .is_some_and(|d| d.fields.iter().any(|f| f.ty.is_error()));
                    if an_danh && !co_loi {
                        self.ghi_rec_ghi(a.span(), id);
                    }
                }
            }
            let ret = crate::tyck::thay_gen(&sig.ret_raw(), &bang);
            return if sig.is_async {
                Type::TypeRef {
                    name: "Task".into(),
                    args: vec![ret],
                }
            } else {
                ret
            };
        }
        let ct = self.kiem_expr(callee);
        let arg_tys: Vec<Type> = args.iter().map(|a| self.kiem_expr(a)).collect();
        let named_tys: Vec<(String, Type, vis_syntax::Span)> = named
            .iter()
            .map(|(n, a)| (n.clone(), self.kiem_expr(a), a.span()))
            .collect();
        match ct {
            Type::Fn(params, ret) => {
                let total = arg_tys.len() + named_tys.len();
                if total != params.len() {
                    self.diag(
                        ARG_COUNT,
                        format!("hàm cần {} đối số, được {total}", params.len()),
                        span,
                    );
                }
                for (i, a) in arg_tys.iter().enumerate() {
                    if let Some(p) = params.get(i) {
                        let p = p.clone();
                        self.coerce_cuoi(&args[i], a, &p, "đối số");
                    }
                }
                for (n, t, sp) in &named_tys {
                    let _ = (n, t, sp);
                }
                (*ret).clone()
            }
            Type::Record(id) => {
                // **VD-260**: bản ghi chỉ dựng được bằng **trường có tên** (`U(a: 1)`).
                phu::kiem_goi_ban_ghi(self, id, args, named, span);
                Type::Record(id)
            }
            // **#248 lát A**: callee `Unknown` (chưa suy) giữ `Unknown` để cổng
            // kiểu-cuối bắt ở biên annot; chỉ `{error}` phục hồi mới giữ `{error}`.
            Type::Error => Type::Error,
            Type::Unknown => Type::Unknown,
            other => {
                self.diag(
                    MISMATCH,
                    format!("`{}` không phải hàm", self.show(&other)),
                    span,
                );
                Type::Error
            }
        }
    }

    pub(crate) fn kiem_args(
        &mut self,
        sig: &FnSig,
        args: &[HExpr],
        named: &[(String, HExpr)],
        span: vis_syntax::Span,
    ) -> Vec<Type> {
        let total = args.len() + named.len();
        let required = sig.params.iter().filter(|p| !p.2 && !sig.variadic).count();
        let toi_da = if sig.variadic {
            usize::MAX
        } else {
            sig.params.len()
        };
        if total > toi_da || total < required {
            // **ST-634 (VD-699)**: in chữ ký kỳ vọng để người gọi đối chiếu ngay.
            let ky_vong: Vec<String> = sig
                .params
                .iter()
                .map(|(n, t, mac_dinh, _)| {
                    let mut p = format!("{n}: {}", self.show(t));
                    if *mac_dinh {
                        p.push_str(" = …");
                    }
                    p
                })
                .collect();
            let mut chu_ky = format!("{}(", sig.name);
            chu_ky.push_str(&ky_vong.join(", "));
            if sig.variadic {
                if !ky_vong.is_empty() {
                    chu_ky.push_str(", ");
                }
                chu_ky.push_str("...");
            }
            chu_ky.push_str(") -> ");
            chu_ky.push_str(&self.show(&sig.ret));
            self.diag(
                ARG_COUNT,
                format!(
                    "hàm `{}` cần {} đối số (tối thiểu {required}), được {total} — chữ ký: `{chu_ky}`",
                    sig.name,
                    sig.params.len()
                ),
                span,
            );
        }
        let arg_tys: Vec<Type> = args.iter().map(|a| self.kiem_expr(a)).collect();
        for (i, t) in arg_tys.iter().enumerate() {
            if let Some(p) = sig.params.get(i) {
                // ST-27: ô `...rest` — mọi đối số từ đây trở đi là **phần tử**, không phải list.
                let want = match (&p.1, sig.variadic && i + 1 == sig.params.len()) {
                    (Type::List(elem), true) => (**elem).clone(),
                    _ => p.1.clone(),
                };
                self.coerce_cuoi(&args[i], t, &want, "đối số");
            } else if sig.variadic {
                // ST-27: đối số **thừa** rơi vào `...rest` — kiểm theo **kiểu phần tử** của nó.
                if let Some(p) = sig.params.last() {
                    if let Type::List(elem) = &p.1 {
                        let want = (**elem).clone();
                        self.coerce_cuoi(&args[i], t, &want, "đối số");
                    }
                }
            }
        }
        let mut da_gap: Vec<&str> = Vec::new();
        for (n, a) in named {
            let t = self.kiem_expr(a);
            match sig.params.iter().find(|p| &p.0 == n) {
                // **R5a (VD-178)**: `f(1, b: 5)` — đối số **có tên** khớp tham số theo **tên**.
                Some(p) => {
                    if da_gap.contains(&n.as_str()) {
                        self.diag(ARG_COUNT, format!("đối số tên `{n}` bị lặp"), a.span());
                    }
                    da_gap.push(n);
                    let want = p.1.clone();
                    self.coerce_cuoi(a, &t, &want, "đối số có tên");
                }
                None => self.diag(
                    ARG_COUNT,
                    format!("hàm `{}` không có tham số tên `{n}`", sig.name),
                    a.span(),
                ),
            }
        }
        arg_tys
    }

    /// **ST-530a (#251)** — kiểu phần tử kỳ vọng cho tham số lambda của HOF
    /// `list`/`stream` (`map`/`filter`/`any`/`all`/`find`/`each`). `None` khi
    /// receiver không phải container, phần tử chưa suy (`{error}`/`Unknown`), hoặc
    /// là tham số kiểu của thân (carve `T` — để runtime/instantiation phân xử).
    fn hof_elem_ky_vong(&self, recv: &Type, name: &str) -> Option<Type> {
        if !matches!(
            name,
            "map"
                | "flat_map"
                | "filter_map"
                | "filter"
                | "any"
                | "all"
                | "find"
                | "each"
                | "and_then"
                | "map_err"
        ) {
            return None;
        }
        let elem = match recv {
            Type::List(e) | Type::Stream(e) => (**e).clone(),
            // **ST-814/815**: contextual typing cho `Option`/`Result`.
            Type::Opt(e) if matches!(name, "map" | "and_then" | "filter") => (**e).clone(),
            Type::Result(t, _) if matches!(name, "map" | "and_then") => (**t).clone(),
            Type::Result(_, e) if name == "map_err" => (**e).clone(),
            _ => return None,
        };
        if elem.is_error_or_unknown() || self.la_than(&elem) {
            return None;
        }
        Some(elem)
    }

    /// Phương thức lõi trên `list`/`str`/`map` (ST-13): trả `None` nếu `recv` không phải kiểu có
    /// phương thức (để nhánh bản ghi/enum xử lý). Phương thức lạ ⇒ `VS0403` (tyck chặn trước khi chạy).
    pub(crate) fn kiem_method(
        &mut self,
        recv: &Type,
        name: &str,
        args: &[HExpr],
        span: vis_syntax::Span,
        ten_span: vis_syntax::Span,
    ) -> Option<Type> {
        // **ST-530a (#251)**: đẩy kiểu phần tử kỳ vọng trước khi kiểm đối số để
        // lambda chưa chú thích nhận `elem` thật; truncate sau để cân bằng kể cả
        // khi đối số không phải lambda.
        // **ST-822**: `m[a..b]` hạ thành `.slice(a, b)` nhưng map không cắt lát — giữ chẩn
        // đoán khoá map (`VS0412`) thay vì "không có trường slice" (kể cả map suy luận, khi
        // Lowerer không biết kiểu tĩnh của base).
        if let Type::Map(k, _) = recv {
            if name == "slice" || name == "$slice_incl" {
                self.diag(
                    MISMATCH,
                    format!(
                        "không cắt lát được `map` — khoá map: cần `{}`, được `range`",
                        self.show(k)
                    ),
                    span,
                );
                return Some(Type::Error);
            }
        }
        let ky_vong = self.hof_elem_ky_vong(recv, name);
        let saved_muc_tieu = self.muc_tieu_lambda.len();
        let mut arg_tys: Vec<Type> = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            if i == 0 {
                if let Some(t) = &ky_vong {
                    self.muc_tieu_lambda.push(t.clone());
                }
            }
            arg_tys.push(self.kiem_expr(a));
            if i == 0 {
                self.muc_tieu_lambda.truncate(saved_muc_tieu);
            }
        }
        let elem = |t: &Type| match t {
            Type::List(e) => (**e).clone(),
            _ => Type::Error,
        };
        let out = match recv {
            // **ST-61 (VD-96)**: kênh — phần phương thức ở `kenh.rs` (`send`/`recv`/`close`), tách
            // tệp để giữ R1.
            Type::TypeRef {
                name: k,
                args: c_args,
            } if k == "Chan" && c_args.len() == 1 => {
                return self.kiem_chan_method(c_args, name, &arg_tys, args, span);
            }
            // **ST-410b (ADR-014 Pha 2A)**: phương thức bản ghi dựng sẵn.
            Type::Record(rec_id) => {
                let rec_name = self
                    .types
                    .rec(*rec_id)
                    .and_then(|r| r.name.clone())
                    .unwrap_or_default();
                // **ST-516 (S1)**: cặp cứng trước đây nay tra bảng dùng chung
                // `vis_hir::builtin_method` (hai hàng `Span.to_str`/`Error.show`
                // đều không tham số, trả `str`).
                if vis_hir::builtin_method::tra(rec_name.as_str(), name).is_some() {
                    self.arity(args, 0, name, span);
                    Type::Str
                } else {
                    return None;
                }
            }
            Type::Set(inner) => {
                let e = (**inner).clone();
                // **ST-516 S2-3b**: tra bảng dùng chung (arity hoist một lần).
                let row = vis_hir::builtin_method::tra_id(RecvKind::Set, name)?;
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> = vec![("T".to_string(), e)];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                    _ => Type::Error,
                }
            }
            Type::List(_) => {
                let e = elem(recv);
                // **ST-516 S2-3b**: tra bảng dùng chung; nhánh đặc thù giữ
                // nguyên văn thân cũ (chỉ bỏ dòng arity đã hoist ở đầu arm).
                let row = vis_hir::builtin_method::tra_id(RecvKind::List, name)?;
                // **ST-666 (VD-721)**: `.get(i, mặc_định)` kiểu Python.
                if name == "get" && args.len() == 2 && row.arity == 1 {
                    self.diag(
                        ARG_COUNT,
                        "`get` cần 1 đối số, được 2 — gợi ý: dùng `xs.get(i) ?? mặc_định`"
                            .to_string(),
                        span,
                    );
                    let bang: Vec<(String, Type)> = vec![("T".to_string(), e.clone())];
                    let want = super::super::thay_gen(&row.params[0].sang_type(), &bang);
                    self.arg_ty(&arg_tys, 0, &want, name, args, span);
                    return Some(super::super::thay_gen(&row.ret.sang_type(), &bang));
                }
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> = vec![("T".to_string(), e.clone())];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        let ret = super::super::thay_gen(&row.ret.sang_type(), &bang);
                        // **ST-523a (VD-616)**: `list.to_set()` phải áp **cùng luật khoá hợp lệ**
                        // như literal `set{…}` — chặn `fn`/`chan`/`task`/`cap`/`dyn`/`stream`
                        // lọt qua suy luận `set[T]` (literal đã chặn, còn đường method thì chưa).
                        if row.id == BuiltinMethodId::ListToSet
                            && !e.is_error()
                            && !super::super::hop::la_kieu_khoa_hop_le(&e, self.types)
                        {
                            self.diag(
                                MISMATCH,
                                format!(
                                    "phần tử `set` phải là kiểu so sánh bằng được theo cấu trúc (không chứa `fn`/`chan`/`task`/`cap`/`dyn`/`stream` ở bất kỳ độ sâu nào), không dùng `{}`",
                                    self.show(&e)
                                ),
                                span,
                            );
                            return Some(Type::Set(Box::new(Type::Error)));
                        }
                        ret
                    }
                    _ => match row.id {
                        BuiltinMethodId::ListMap => {
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            // **ST-690 (VD-742)**: `map` cần hàm **1 tham số** — trước đây
                            // hàm 2 tham số qua `check` rồi trap ở `collect()`.
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag(MISMATCH, "`map` cần hàm **1 tham số**", span);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => Type::List(ret),
                                Type::Error => Type::List(Box::new(Type::Error)),
                                other => {
                                    self.diag(
                                        MISMATCH,
                                        format!("`map` cần hàm, được `{}`", self.show(&other)),
                                        span,
                                    );
                                    Type::List(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::ListFlatMap => {
                            // **ST-697 (VD-749)**: `flat_map` cần hàm **1 tham số** trả `list`;
                            // kết quả là `list[U]` (không lồng), khác `map` + `flatten`.
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag(MISMATCH, "`flat_map` cần hàm **1 tham số**", span);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => match *ret {
                                    Type::List(inner) => Type::List(inner),
                                    Type::Error => Type::List(Box::new(Type::Error)),
                                    other => {
                                        self.diag(
                                            MISMATCH,
                                            format!(
                                                "`flat_map` cần hàm trả `list`, được `{}`",
                                                self.show(&other)
                                            ),
                                            span,
                                        );
                                        Type::List(Box::new(Type::Error))
                                    }
                                },
                                Type::Error => Type::List(Box::new(Type::Error)),
                                other => {
                                    self.diag(
                                        MISMATCH,
                                        format!("`flat_map` cần hàm, được `{}`", self.show(&other)),
                                        span,
                                    );
                                    Type::List(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::ListFilterMap => {
                            // **ST-700 (VD-752)**: `filter_map` cần hàm **1 tham số** trả
                            // `Option[U]`; bỏ `None`, giữ payload `Some` ⇒ `list[U]`.
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag(MISMATCH, "`filter_map` cần hàm **1 tham số**", span);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => match *ret {
                                    Type::Opt(inner) => Type::List(inner),
                                    Type::Error => Type::List(Box::new(Type::Error)),
                                    other => {
                                        self.diag(
                                            MISMATCH,
                                            format!(
                                                "`filter_map` cần hàm trả `Option`, được `{}`",
                                                self.show(&other)
                                            ),
                                            span,
                                        );
                                        Type::List(Box::new(Type::Error))
                                    }
                                },
                                Type::Error => Type::List(Box::new(Type::Error)),
                                other => {
                                    self.diag(
                                        MISMATCH,
                                        format!(
                                            "`filter_map` cần hàm, được `{}`",
                                            self.show(&other)
                                        ),
                                        span,
                                    );
                                    Type::List(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::ListFilter => {
                            // ST-13b (mục 6): `filter` phải nhận **hàm 1 tham số** trả `bool`.
                            match arg_tys.first() {
                                Some(Type::Fn(params, ret)) => {
                                    if params.len() != 1 {
                                        self.diag(MISMATCH, "`filter` cần hàm **1 tham số**", span);
                                    }
                                    if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                        self.diag(MISMATCH, "`filter` cần hàm trả `bool`", span);
                                    }
                                }
                                Some(Type::Error) | None => {}
                                Some(other) => {
                                    let o = other.clone();
                                    self.diag(
                                        MISMATCH,
                                        format!("`filter` cần **hàm**, được `{}`", self.show(&o)),
                                        span,
                                    );
                                }
                            }
                            Type::List(Box::new(e))
                        }
                        BuiltinMethodId::ListAny | BuiltinMethodId::ListAll => {
                            if let Some(Type::Fn(params, ret)) = arg_tys.first() {
                                if params.len() != 1 {
                                    self.diag(
                                        MISMATCH,
                                        format!("`{name}` cần hàm **1 tham số**"),
                                        span,
                                    );
                                }
                                if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                    self.diag(
                                        MISMATCH,
                                        format!("`{name}` cần hàm trả `bool`"),
                                        span,
                                    );
                                }
                            }
                            Type::Bool
                        }
                        BuiltinMethodId::ListFind => {
                            if let Some(Type::Fn(params, ret)) = arg_tys.first() {
                                if params.len() != 1 {
                                    self.diag(MISMATCH, "`find` cần hàm **1 tham số**", span);
                                }
                                if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                    self.diag(MISMATCH, "`find` cần hàm trả `bool`", span);
                                }
                            }
                            Type::Opt(Box::new(e))
                        }
                        BuiltinMethodId::ListEach => {
                            // ST-13b (mục 6): `each` phải nhận **hàm 1 tham số**.
                            match arg_tys.first() {
                                Some(Type::Fn(params, _)) => {
                                    if params.len() != 1 {
                                        let n = params.len();
                                        self.diag(
                                            MISMATCH,
                                            format!("`each` cần hàm **1 tham số**, được {n}"),
                                            span,
                                        );
                                    }
                                }
                                Some(Type::Error) | None => {}
                                Some(other) => {
                                    let o = other.clone();
                                    self.diag(
                                        MISMATCH,
                                        format!("`each` cần **hàm**, được `{}`", self.show(&o)),
                                        span,
                                    );
                                }
                            }
                            Type::Unit
                        }
                        BuiltinMethodId::ListSum => {
                            // ST-13b (mục 6): `sum` chỉ trên list **số**.
                            if !matches!(e, Type::Int | Type::Float | Type::Error) {
                                let t = e.clone();
                                self.diag(
                                    MISMATCH,
                                    format!(
                                        "`sum` chỉ dùng cho list số, phần tử là `{}`",
                                        self.show(&t)
                                    ),
                                    span,
                                );
                                return Some(Type::Error);
                            }
                            e
                        }
                        _ => Type::Error,
                    },
                }
            }
            Type::Stream(inner) => {
                let e = (**inner).clone();
                let row = vis_hir::builtin_method::tra_id(RecvKind::Stream, name)?;
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> = vec![("T".to_string(), e.clone())];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                    _ => match row.id {
                        BuiltinMethodId::StreamMap => {
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag(MISMATCH, "`map` cần hàm **1 tham số**", span);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => Type::Stream(ret),
                                Type::Error => Type::Stream(Box::new(Type::Error)),
                                other => {
                                    self.diag(
                                        MISMATCH,
                                        format!("`map` cần hàm, được `{}`", self.show(&other)),
                                        span,
                                    );
                                    Type::Stream(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::StreamFilterMap => {
                            // **ST-701 (VD-753)**: lười như `map`, nhưng hàm trả `Option`;
                            // bỏ `None`, giữ payload `Some` ⇒ `stream[U]`.
                            let f = arg_tys.first().cloned().unwrap_or(Type::Error);
                            if let Type::Fn(params, _) = &f {
                                if params.len() != 1 {
                                    self.diag(MISMATCH, "`filter_map` cần hàm **1 tham số**", span);
                                }
                            }
                            match f {
                                Type::Fn(_, ret) => match *ret {
                                    Type::Opt(inner) => Type::Stream(inner),
                                    Type::Error => Type::Stream(Box::new(Type::Error)),
                                    other => {
                                        self.diag(
                                            MISMATCH,
                                            format!(
                                                "`filter_map` cần hàm trả `Option`, được `{}`",
                                                self.show(&other)
                                            ),
                                            span,
                                        );
                                        Type::Stream(Box::new(Type::Error))
                                    }
                                },
                                Type::Error => Type::Stream(Box::new(Type::Error)),
                                other => {
                                    self.diag(
                                        MISMATCH,
                                        format!(
                                            "`filter_map` cần hàm, được `{}`",
                                            self.show(&other)
                                        ),
                                        span,
                                    );
                                    Type::Stream(Box::new(Type::Error))
                                }
                            }
                        }
                        BuiltinMethodId::StreamFilter => {
                            // ST-412e: `filter` phải nhận hàm 1 tham số trả `bool` (giống list.filter).
                            match arg_tys.first() {
                                Some(Type::Fn(params, ret)) => {
                                    if params.len() != 1 {
                                        self.diag(MISMATCH, "`filter` cần hàm **1 tham số**", span);
                                    }
                                    if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                        self.diag(MISMATCH, "`filter` cần hàm trả `bool`", span);
                                    }
                                }
                                Some(Type::Error) | None => {}
                                Some(other) => {
                                    let o = other.clone();
                                    self.diag(
                                        MISMATCH,
                                        format!("`filter` cần **hàm**, được `{}`", self.show(&o)),
                                        span,
                                    );
                                }
                            }
                            Type::Stream(Box::new(e))
                        }
                        _ => Type::Error,
                    },
                }
            }
            Type::DynTrait(trait_name) => {
                // ST-412c (ADR-014 Pha 3B): gọi method qua TraitSig.
                if trait_name == "Show" && name == "show" {
                    self.arity(args, 0, name, span);
                    return Some(Type::Str);
                }
                // ST-514 lát 1 (VD-597 Q1): clone chữ ký trước vòng lặp (tránh
                // giữ borrow qua `&mut self`), kiểm arity cứng rồi `coerce_e`
                // từng đối số — int-literal→float vẫn được nhận như gọi tĩnh.
                if let Some(sig) = self
                    .types
                    .trait_methods
                    .iter()
                    .find(|(t, m, _)| t == trait_name && m == name)
                    .map(|(_, _, s)| s.clone())
                {
                    self.arity(args, sig.params.len(), name, span);
                    let ret = sig.ret.clone();
                    for (i, a) in args.iter().enumerate() {
                        if let (Some(want), Some(t)) = (sig.params.get(i), arg_tys.get(i)) {
                            let want = want.clone();
                            self.coerce_cuoi(a, t, &want, "đối số");
                        }
                    }
                    return Some(ret);
                }
                if trait_name == "Show" {
                    self.diag(
                        MISMATCH,
                        format!("trait `Show` không có phương thức `{name}`"),
                        span,
                    );
                } else if !self
                    .types
                    .trait_methods
                    .iter()
                    .any(|(t, _, _)| t == trait_name)
                {
                    self.diag(
                        NO_TYPE,
                        format!("không tìm thấy trait `{trait_name}`"),
                        span,
                    );
                } else {
                    self.diag(
                        MISMATCH,
                        format!("`dyn {trait_name}` không có phương thức `{name}`"),
                        span,
                    );
                }
                return Some(Type::Error);
            }
            Type::Str => {
                let row = vis_hir::builtin_method::tra_id(RecvKind::Str, name)?;
                // **ST-669 (VD-723)**: method chuỗi Python có tham số phụ.
                let want = row.arity as usize;
                if args.len() == want + 1 {
                    let goi_y = match name {
                        "replace" if want == 2 => " — gợi ý: dùng `str.replace_n(s, cũ, mới, n)`",
                        "split" if want == 1 => " — gợi ý: dùng `str.splitn(s, sep, n)`",
                        "find" if want == 1 => " — gợi ý: cắt trước bằng `str.slice` rồi `find`",
                        _ => "",
                    };
                    if !goi_y.is_empty() {
                        self.diag(
                            ARG_COUNT,
                            format!("`{name}` cần {want} đối số, được {}{goi_y}", args.len()),
                            span,
                        );
                        for (i, prm) in row.params.iter().enumerate() {
                            let w = super::super::thay_gen(&prm.sang_type(), &[]);
                            self.arg_ty(&arg_tys, i, &w, name, args, span);
                        }
                        return Some(super::super::thay_gen(&row.ret.sang_type(), &[]));
                    }
                }
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> = vec![];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                    _ => Type::Error,
                }
            }
            Type::Map(k, v) => {
                let kk = (**k).clone();
                let vv = (**v).clone();
                let row = vis_hir::builtin_method::tra_id(RecvKind::Map, name)?;
                // **ST-666 (VD-721)**: `.get(k, mặc_định)` kiểu Python.
                if name == "get" && args.len() == 2 && row.arity == 1 {
                    self.diag_goi_y(
                        ARG_COUNT,
                        "`get` cần 1 đối số, được 2 — gợi ý: map dùng `get_or(k, mặc_định)`"
                            .to_string(),
                        span,
                        Some(Box::new(vis_syntax::Suggestion {
                            title: "Thay `get` bằng `get_or`".to_string(),
                            span: ten_span,
                            replacement: "get_or".to_string(),
                        })),
                    );
                    let bang: Vec<(String, Type)> =
                        vec![("K".to_string(), kk.clone()), ("V".to_string(), vv.clone())];
                    let want = super::super::thay_gen(&row.params[0].sang_type(), &bang);
                    self.arg_ty(&arg_tys, 0, &want, name, args, span);
                    return Some(super::super::thay_gen(&row.ret.sang_type(), &bang));
                }
                self.arity(args, row.arity as usize, name, span);
                match row.dac_thu {
                    DacThu::Thuong => {
                        let bang: Vec<(String, Type)> =
                            vec![("K".to_string(), kk), ("V".to_string(), vv)];
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                    _ => Type::Error,
                }
            }
            // **ST-814**: phương thức lõi `Option[T]` — receiver là `Type::Opt`.
            Type::Opt(inner) => {
                let t = (**inner).clone();
                let row = vis_hir::builtin_method::tra_id(RecvKind::Option, name)?;
                self.arity(args, row.arity as usize, name, span);
                let bang: Vec<(String, Type)> = vec![("T".to_string(), t.clone())];
                match row.id {
                    BuiltinMethodId::OptionMap => match arg_tys.first() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag(MISMATCH, "`map` cần hàm **1 tham số**", span);
                            }
                            Type::Opt(ret.clone())
                        }
                        Some(Type::Error) | None => Type::Opt(Box::new(Type::Error)),
                        Some(other) => {
                            let o = other.clone();
                            self.diag(
                                MISMATCH,
                                format!("`map` cần **hàm**, được `{}`", self.show(&o)),
                                span,
                            );
                            Type::Opt(Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::OptionAndThen => match arg_tys.first().cloned() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag(MISMATCH, "`and_then` cần hàm **1 tham số**", span);
                            }
                            match *ret {
                                Type::Opt(_) | Type::Error => *ret,
                                other => {
                                    self.diag(
                                        MISMATCH,
                                        format!(
                                            "`and_then` cần hàm trả `Option`, được `{}`",
                                            self.show(&other)
                                        ),
                                        span,
                                    );
                                    Type::Opt(Box::new(Type::Error))
                                }
                            }
                        }
                        Some(Type::Error) | None => Type::Opt(Box::new(Type::Error)),
                        Some(other) => {
                            self.diag(
                                MISMATCH,
                                format!("`and_then` cần **hàm**, được `{}`", self.show(&other)),
                                span,
                            );
                            Type::Opt(Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::OptionFilter => {
                        if let Some(Type::Fn(params, ret)) = arg_tys.first() {
                            if params.len() != 1 {
                                self.diag(MISMATCH, "`filter` cần hàm **1 tham số**", span);
                            }
                            if !matches!(**ret, Type::Bool | Type::Error | Type::Unknown) {
                                self.diag(MISMATCH, "`filter` cần hàm trả `bool`", span);
                            }
                        }
                        Type::Opt(inner.clone())
                    }
                    BuiltinMethodId::OptionUnwrapOrElse => match arg_tys.first().cloned() {
                        Some(Type::Fn(params, ret)) => {
                            if !params.is_empty() {
                                self.diag(MISMATCH, "`unwrap_or_else` cần hàm **0 tham số**", span);
                            }
                            *ret
                        }
                        Some(Type::Error) | None => t.clone(),
                        Some(other) => {
                            self.diag(
                                MISMATCH,
                                format!(
                                    "`unwrap_or_else` cần **hàm**, được `{}`",
                                    self.show(&other)
                                ),
                                span,
                            );
                            t.clone()
                        }
                    },
                    BuiltinMethodId::OptionOkOr => {
                        let e = arg_tys.first().cloned().unwrap_or(Type::Error);
                        Type::Result(Box::new(t.clone()), Box::new(e))
                    }
                    // `is_some/is_none/unwrap_or/expect` — arity + `params` + `ret` đủ.
                    _ => {
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                }
            }
            // **ST-815**: phương thức lõi `Result[T, E]`.
            Type::Result(tt, te) => {
                let t = (**tt).clone();
                let e = (**te).clone();
                let row = vis_hir::builtin_method::tra_id(RecvKind::Result, name)?;
                self.arity(args, row.arity as usize, name, span);
                let bang: Vec<(String, Type)> =
                    vec![("T".to_string(), t.clone()), ("K".to_string(), e.clone())];
                match row.id {
                    BuiltinMethodId::ResultMap => match arg_tys.first() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag(MISMATCH, "`map` cần hàm **1 tham số**", span);
                            }
                            Type::Result(ret.clone(), Box::new(e.clone()))
                        }
                        Some(Type::Error) | None => {
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                        Some(other) => {
                            let o = other.clone();
                            self.diag(
                                MISMATCH,
                                format!("`map` cần **hàm**, được `{}`", self.show(&o)),
                                span,
                            );
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::ResultMapErr => match arg_tys.first() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag(MISMATCH, "`map_err` cần hàm **1 tham số**", span);
                            }
                            Type::Result(Box::new(t.clone()), ret.clone())
                        }
                        Some(Type::Error) | None => {
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                        Some(other) => {
                            let o = other.clone();
                            self.diag(
                                MISMATCH,
                                format!("`map_err` cần **hàm**, được `{}`", self.show(&o)),
                                span,
                            );
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::ResultAndThen => match arg_tys.first().cloned() {
                        Some(Type::Fn(params, ret)) => {
                            if params.len() != 1 {
                                self.diag(MISMATCH, "`and_then` cần hàm **1 tham số**", span);
                            }
                            match *ret {
                                Type::Result(u, e2) => {
                                    if !self.same(&e2, &e) && !e2.is_error_or_unknown() {
                                        let x = (*e2).clone();
                                        self.diag(
                                            MISMATCH,
                                            format!(
                                                "`and_then` phải trả `Result[_, {}]`, được `Result[_, {}]`",
                                                self.show(&e),
                                                self.show(&x)
                                            ),
                                            span,
                                        );
                                    }
                                    Type::Result(u, Box::new(e.clone()))
                                }
                                Type::Error => {
                                    Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                                }
                                other => {
                                    self.diag(
                                        MISMATCH,
                                        format!(
                                            "`and_then` cần hàm trả `Result`, được `{}`",
                                            self.show(&other)
                                        ),
                                        span,
                                    );
                                    Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                                }
                            }
                        }
                        Some(Type::Error) | None => {
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                        Some(other) => {
                            self.diag(
                                MISMATCH,
                                format!("`and_then` cần **hàm**, được `{}`", self.show(&other)),
                                span,
                            );
                            Type::Result(Box::new(Type::Error), Box::new(Type::Error))
                        }
                    },
                    BuiltinMethodId::ResultUnwrapOrElse => match arg_tys.first().cloned() {
                        Some(Type::Fn(params, ret)) => {
                            if !params.is_empty() {
                                self.diag(MISMATCH, "`unwrap_or_else` cần hàm **0 tham số**", span);
                            }
                            *ret
                        }
                        Some(Type::Error) | None => t.clone(),
                        Some(other) => {
                            self.diag(
                                MISMATCH,
                                format!(
                                    "`unwrap_or_else` cần **hàm**, được `{}`",
                                    self.show(&other)
                                ),
                                span,
                            );
                            t.clone()
                        }
                    },
                    // `context` đổi `E → Error` (anyhow-style, ADR-019 tinh thần).
                    BuiltinMethodId::ResultContext => {
                        if let Some(t0) = arg_tys.first() {
                            self.arg_ty(&arg_tys, 0, &Type::Str, name, args, span);
                            let _ = t0;
                        }
                        Type::Result(
                            Box::new(t.clone()),
                            Box::new(Type::Record(vis_hir::ty::RecId(0))),
                        )
                    }
                    // `is_ok/is_err/ok/err/unwrap_or/expect` — bảng đủ.
                    _ => {
                        for (i, prm) in row.params.iter().enumerate() {
                            let want = super::super::thay_gen(&prm.sang_type(), &bang);
                            self.arg_ty(&arg_tys, i, &want, name, args, span);
                        }
                        super::super::thay_gen(&row.ret.sang_type(), &bang)
                    }
                }
            }
            // **ST-808 (đóng #249)**: gọi phương thức trên tham số kiểu `T` có ràng buộc trait
            // (`fn f[T: Greet](x: T)` hoặc `impl Box[T]` với `type Box[T: Greet]`). `T` không có
            // ràng buộc trả `None` để giữ nguyên hành vi cũ cho generic không ràng buộc.
            Type::TypeRef {
                name: gname,
                args: gargs,
            } if gargs.is_empty() && self.la_than(recv) => {
                let bounds = self.bounds_cua(gname);
                if bounds.is_empty() {
                    return None;
                }
                if name == "show" && bounds.iter().any(|b| self.trait_ke_thua(b, "Show")) {
                    self.arity(args, 0, name, span);
                    return Some(Type::Str);
                }
                if name == "eq" && bounds.iter().any(|b| self.trait_ke_thua(b, "Eq")) {
                    self.arity(args, 1, name, span);
                    if let (Some(a0), Some(t0)) = (args.first(), arg_tys.first()) {
                        self.coerce_cuoi(a0, t0, recv, "đối số");
                    }
                    return Some(Type::Bool);
                }
                if name == "to_json" && bounds.iter().any(|b| self.trait_ke_thua(b, "Json")) {
                    self.arity(args, 0, name, span);
                    return Some(Type::Enum(vis_hir::ty::EnumId(0)));
                }
                let mut khop: Option<vis_hir::TraitMethodSig> = None;
                let mut mo_ho = false;
                for (t, m, sig) in &self.types.trait_methods {
                    if m == name && bounds.iter().any(|b| self.trait_ke_thua(b, t)) {
                        match &khop {
                            Some(truoc) if truoc.origin != sig.origin => {
                                mo_ho = true;
                                break;
                            }
                            None => khop = Some(sig.clone()),
                            _ => {}
                        }
                    }
                }
                if mo_ho {
                    self.diag(
                        super::super::NO_FIELD,
                        format!(
                            "phương thức `{name}` trên `{gname}` mơ hồ giữa nhiều ràng buộc ({})",
                            bounds.join(" + ")
                        ),
                        span,
                    );
                    return Some(Type::Error);
                }
                if let Some(sig) = khop {
                    self.arity(args, sig.params.len(), name, span);
                    let ret = sig.ret.clone();
                    for (i, a) in args.iter().enumerate() {
                        if let (Some(want), Some(t)) = (sig.params.get(i), arg_tys.get(i)) {
                            let want = want.clone();
                            self.coerce_cuoi(a, t, &want, "đối số");
                        }
                    }
                    return Some(ret);
                }
                if bounds.iter().all(|b| self.trait_ton_tai(b)) {
                    self.diag(
                        super::super::NO_FIELD,
                        format!(
                            "tham số kiểu `{gname}` (ràng buộc `{}`) không có phương thức `{name}`",
                            bounds.join(" + ")
                        ),
                        span,
                    );
                }
                return Some(Type::Error);
            }
            _ => return None,
        };
        Some(out)
    }
}
