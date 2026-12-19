// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-811..826** — `kiem_call`/`kiem_args`/`hof_elem_ky_vong`, tách khỏi
//! `goi.rs` để giữ R1-mềm (chỉ di chuyển mã, 0 đổi hành vi).

use vis_hir::hir::HExpr;
use vis_hir::ty::Type;

use super::super::sig::FnSig;
use super::super::{Checker, ARG_COUNT, MISMATCH};
use super::phu::{self, builtin_is_value};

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
            if name == "$derive:cmp" || name == "$derive:hash" {
                for a in args {
                    let _ = self.kiem_expr(a);
                }
                return Type::Int;
            }
            // **ST-1441**: cú pháp `select:` hạ thành hai builtin nội bộ này.
            if name == "$select_wait" {
                return self.kiem_select_wait(args, span);
            }
            if name == "$select_take" {
                return self.kiem_select_take(args, span);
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
                "where"
                    | "each"
                    | "select"
                    | "get"
                    | "sort_by"
                    | "assert"
                    | "assert_eq"
                    | "assert_ne"
                    | "assert_err"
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
            // **ST-844 (ADR-022)**: `async fn` nhận `--tên` như hàm đồng bộ; interp/VM xếp lại
            // theo `FnSig` trước khi tạo `Task`.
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
                    self.diag_mau(
                        ARG_COUNT,
                        "t0258",
                        span,
                        &[(params.len()).to_string(), (total).to_string()],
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
                self.diag_mau(
                    MISMATCH,
                    "t0259",
                    span,
                    std::slice::from_ref(&(self.show(&other)).to_string()),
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
            self.diag_msg(
                ARG_COUNT,
                format!(
                    "hàm `{}` cần {} đối số (tối thiểu {required}), được {total} — chữ ký: `{chu_ky}`",
                    sig.name,
                    sig.params.len()
                ),
                span,
                vis_diag::MsgId::Arity,
                vec![sig.name.clone(), sig.params.len().to_string(), total.to_string()],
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
                        self.diag_mau(
                            ARG_COUNT,
                            "t0260",
                            a.span(),
                            std::slice::from_ref(&(n).to_string()),
                        );
                    }
                    da_gap.push(n);
                    let want = p.1.clone();
                    self.coerce_cuoi(a, &t, &want, "đối số có tên");
                }
                None => self.diag_mau(
                    ARG_COUNT,
                    "t0261",
                    a.span(),
                    &[(sig.name).to_string(), (n).to_string()],
                ),
            }
        }
        arg_tys
    }

    /// **ST-530a (#251)** — kiểu phần tử kỳ vọng cho tham số lambda của HOF
    /// `list`/`stream` (`map`/`filter`/`any`/`all`/`find`/`each`). `None` khi
    /// receiver không phải container, phần tử chưa suy (`{error}`/`Unknown`), hoặc
    /// là tham số kiểu của thân (carve `T` — để runtime/instantiation phân xử).
    pub(crate) fn hof_elem_ky_vong(&self, recv: &Type, name: &str) -> Option<Type> {
        if !matches!(
            name,
            "map"
                | "flat_map"
                | "filter_map"
                | "filter"
                | "take_while"
                | "drop_while"
                | "any"
                | "all"
                | "find"
                | "each"
                | "and_then"
                | "map_err"
                | "try_for_each"
        ) {
            return None;
        }
        let elem = match recv {
            Type::List(e) => (**e).clone(),
            Type::Stream(e) => {
                // **ST-1415**: `try_for_each` trên `stream[Result[T, E]]` nhận `T` cho callback.
                if name == "try_for_each" {
                    if let Type::Result(t, _) = &**e {
                        (**t).clone()
                    } else {
                        (**e).clone()
                    }
                } else {
                    (**e).clone()
                }
            }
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

    /// **ST-815b** — tham số của closure/hàm HOF (`map`, `and_then`, `map_err`,
    /// `filter`, `any`, `all`, `find`, …) phải nhận được phần tử. `muc_tieu_lambda`
    /// chỉ điền khi tham số **chưa chú thích**, nên trước đây `Some(1).and_then((x:
    /// str) => Some(x))` qua tyck và trả `Some(1)` dưới kiểu `str?`.
    ///
    /// Chỉ chạy khi `ky_vong = Some(elem)` (đã carve `Error`/`Unknown`/`T` trần);
    /// bỏ qua tham số generic lồng (`list[T]`) và ca hai kiểu đã `same` để không
    /// sinh chẩn đoán trùng. Dùng `coerce_cuoi_thang` (elem → param) nên giữ đúng
    /// promotion `U → U?`, nới `dyn Trait` và luật literal như lời gọi hàm thường.
    pub(super) fn kiem_hof_param(
        &mut self,
        elem: &Type,
        name: &str,
        args: &[HExpr],
        arg_tys: &[Type],
        _span: vis_syntax::Span,
    ) {
        let Some(Type::Fn(params, _)) = arg_tys.first() else {
            return;
        };
        if params.len() != 1 {
            return;
        }
        let Some(a0) = args.first() else {
            return;
        };
        let p0 = &params[0];
        if elem.is_error_or_unknown() || p0.is_error_or_unknown() {
            return;
        }
        // **ST-840 (nối `ST-815b`)** — chỉ carve khi **cả hai** phía còn tham số kiểu:
        // `T` với `T` (hoặc `list[T]` với `list[T]`) chưa suy được nên hoãn; còn `T` với
        // `str`/`int` cụ thể là lệch thật và phải báo (`FN-1` trong `hof-review-muse.md`).
        let elem_gen = super::super::ty_chua_gen(elem, &self.generic_scope);
        let p0_gen = super::super::ty_chua_gen(p0, &self.generic_scope);
        if (self.la_than(elem) && self.la_than(p0)) || (elem_gen && p0_gen) {
            return;
        }
        if self.same(elem, p0) {
            return;
        }
        let (cg, cr) = (self.expr_co_gen(a0), self.expr_rong_sym(a0));
        let truc = super::super::hop::truc_tiep_mo_rong(a0);
        self.coerce_cuoi_thang(
            elem,
            p0,
            Some(a0),
            a0.span(),
            &format!("tham số `{name}`"),
            cg,
            cr,
            truc,
        );
    }
}
