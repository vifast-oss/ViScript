// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-817** — hoàn tất lời gọi + pipe `|>` đa đối số, tách khỏi `expr.rs` (R1-mềm).

use super::*;

impl<'a> Lowerer<'a> {
    /// **ST-817** — hoàn tất một lời gọi sau khi đã có `(callee, args, named)` cuối cùng:
    /// kiểm tên module std trần, HOF lệnh, dispatch tĩnh, sugar `std.*`, newtype trong suốt,
    /// và enum literal. Tách khỏi nhánh `NodeKind::Call` để pipe `|>` chèn đối số rồi dùng
    /// **đúng** pipeline cũ (không tự dựng `Call` tay, mất std/static/enum).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hoan_tat_goi(
        &mut self,
        callee: HExpr,
        args: Vec<HExpr>,
        named: Vec<(String, HExpr)>,
        expect: Option<&Type>,
        type_args: Option<&Node>,
        span: Span,
    ) -> HExpr {
        // **ST-592 (VD-660, nợ UX)**: tên **module std** bị gọi như hàm
        // (`path("a/b")`) trước đây lọt `check` rồi trap `VS0501` lúc chạy. Báo sớm
        // `VS0301`; tiền tố `path.join(…)` là `Field` nên không đụng.
        if let HExpr::Var {
            name,
            sym: None,
            span: sp_c,
        } = &callee
        {
            if !self.opts.che_do_lenh
                && self.ns_target(name).is_none()
                && self.opts.std_mods.iter().any(|m| m == name)
            {
                self.diag(
                    &NAME_CODES[0],
                    format!("tên module `std/{name}` không phải hàm — gọi `{name}.<tên>(...)`"),
                    *sp_c,
                );
                return HExpr::Error { span };
            }
            // **ST-888**: callee `http.get` đã được hạ thành `Var{std.http.get}` ở tầng Field
            // ⇒ giữ nguyên hợp đồng `std.*` chỉ nhận đối số vị trí (`VS0401`), không bỏ im lặng.
            if name.starts_with("std/") {
                if let Some((ten, a)) = named.first() {
                    let span_a = a.span();
                    self.diag(
                        &vis_diag::TYPE_CODES[0],
                        format!(
                            "`{name}` không nhận tham số **tên** `--{ten}` — hàm thư viện chỉ có đối số vị trí"
                        ),
                        span_a,
                    );
                    return HExpr::Error { span };
                }
            }
        }
        // **ST-800**: HOF lệnh (`sort_by`/`where`/…) ở chế độ biểu thức thiếu đối số ⇒
        // `VS0401` sớm thay vì lọt `check` rồi trap `VS0501` (xem `goi.rs`).
        if let Some(e) = self.hof_lenh_bieu_thuc(&callee, args.len(), span) {
            return e;
        }
        // ST-26: `str.split(…)`, `list.sort(…)` — **tên đầy đủ** `std.<module>.<fn>` khi tệp đã
        // `use std/<module>`; gọi vào tên đã biết nhưng hoãn ⇒ `VS0301` "chưa hỗ trợ (VS1b)".
        // **ST-302 (#8)**: `Type.from_json(j)` — gọi **tĩnh** phương thức sinh trên
        // tên kiểu (không có receiver). Hạ thẳng `Call(Var(sym))` như hàm thường.
        if let HExpr::Field {
            base,
            name: f,
            optional: false,
            ..
        } = &callee
        {
            if let HExpr::Var { name: m, .. } = &**base {
                let mut sym_tim: Option<u32> = None;
                // **ST-871**: `Type.from_json[T](j)` — ép tường minh instantiation generic.
                if let Some(g) = type_args {
                    let tys: Vec<Type> = g
                        .children()
                        .filter(|n| n.kind == NodeKind::Type)
                        .map(|t| self.resolve_arg_type(t))
                        .collect();
                    if !tys.is_empty() {
                        let co_ky_hieu = tys.iter().any(|t| {
                            matches!(t, Type::TypeRef { args, .. } if args.is_empty())
                                || t.is_error_or_unknown()
                        });
                        if !co_ky_hieu {
                            if let Some((_, base)) =
                                self.rec_names.iter().find(|(n, _)| n == m).cloned()
                            {
                                if let Some(inst) = self.inst_rec(m, base, tys.clone()) {
                                    let ty = Type::Record(inst);
                                    sym_tim = self
                                        .impls
                                        .iter()
                                        .find(|(t, n, _)| n == f && *t == ty)
                                        .map(|(_, _, s)| *s);
                                }
                            } else if let Some((_, base)) =
                                self.enum_names.iter().find(|(n, _)| n == m).cloned()
                            {
                                if let Some(inst) = self.inst_enum(m, base, tys.clone()) {
                                    let ty = Type::Enum(inst);
                                    sym_tim = self
                                        .impls
                                        .iter()
                                        .find(|(t, n, _)| n == f && *t == ty)
                                        .map(|(_, _, s)| *s);
                                }
                            }
                        }
                    }
                }
                if sym_tim.is_none() {
                    let cands: Vec<(u32, Type)> = self
                        .impls
                        .iter()
                        .filter(|(t, n, _)| {
                            n == f && self.ten_kieu(t).as_deref() == Some(m.as_str())
                        })
                        .map(|(t, _, s)| (*s, t.clone()))
                        .collect();
                    if cands.len() == 1 {
                        sym_tim = Some(cands[0].0);
                    } else if cands.len() > 1 {
                        if let Some(exp) = expect {
                            let loc: Vec<u32> = cands
                                .iter()
                                .filter(|(_, t)| type_khop_du_doan(t, exp))
                                .map(|(s, _)| *s)
                                .collect();
                            if loc.len() == 1 {
                                sym_tim = Some(loc[0]);
                            }
                        }
                        if sym_tim.is_none() {
                            sym_tim = Some(cands[0].0);
                        }
                    }
                }
                if let Some(sym) = sym_tim {
                    return HExpr::Call {
                        callee: Box::new(HExpr::Var {
                            name: format!("{m}.{f}"),
                            sym: Some(sym),
                            span,
                        }),
                        args,
                        named,
                        span,
                    };
                }
            }
        }
        // ST-29: **dispatch tĩnh** — `x.m(…)` với `x` kiểu tĩnh record/enum và `m` không
        // phải phương thức nội tại ⇒ hạ thẳng `Call(impl_fn)` (chèn `self/dt` đầu).
        if let Some(e) = self.dispatch_tinh(&callee, &args, span) {
            return e;
        }
        // ST-26: chuyển `str.split(…)` sang tên đầy đủ `std.str.split` (nếu tệp đã `use`).
        if let HExpr::Field {
            base,
            name: f,
            optional: false,
            ..
        } = &callee
        {
            if let HExpr::Var { name: m, .. } = &**base {
                // **VD-223 (điểm 2, amendment VD-224)**: gọi `str.join(…)` luôn rơi về
                // module std khi tài liệu đã `use std/str` — vị trí module là ý định;
                // user bind chỉ ảnh hưởng tới **dùng trần** tên (`str(…)`) — gọi trùng
                // `str(…)` sẽ là `VS0412` nếu `str` là biến (đã có thông điệp riêng).
                // Tên bị che ở vị trí module được báo **lúc khai báo** bằng `VS0211`.
                if self.opts.std_mods.iter().any(|x| x == m) {
                    return self.std_call_named(m.clone(), f.clone(), args, named, span);
                }
                // **ST-327d (#24)**: tiền tố là module std đã biết nhưng tệp **không**
                // `use std/<m>` ⇒ báo `VS0301` tĩnh (cùng đường `check`/`run`) thay vì
                // âm thầm hạ tên trần rồi trap `VS0501` lúc chạy. Tên đã bind (sym Some)
                // là biến/user module thường ⇒ giữ nguyên, không báo oan.
                if let HExpr::Var {
                    name: m,
                    sym: None,
                    span: span_m,
                } = &**base
                {
                    // Chế độ lệnh (`.vish`) tự phân giải builtin như `time.now()` —
                    // không áp luật `use std/<m>` ở đây (ST-327d).
                    // **ST-409e (`ADR-014` #143)**: dưới `Strict`, `lower_var_use` đã báo
                    // đúng thông điệp "module `std.<m>` chưa được `use`" ⇒ ở đây **im** để
                    // không phát trùng hai `VS0301` cho cùng một lần dùng tên.
                    if self.opts.kiem_tra_use_std
                        && !self.opts.che_do_lenh
                        && self.opts.names != crate::NamePolicy::Strict
                        && vis_hir::stdlib::module_ho_tro(m)
                    {
                        self.diag(
                            &NAME_CODES[0],
                            format!("không thấy tên `{m}`: module `std/{m}` chưa được `use`"),
                            *span_m,
                        );
                    }
                }
            }
        }
        // **R12a (VD-178)**: `Email("a@b")` — newtype **trong suốt** ⇒ hạ thẳng đối số.
        if let HExpr::Var { name, .. } = &callee {
            if self.la_newtype_name(name) && args.len() == 1 && named.is_empty() {
                let mut a = args.into_iter().next().unwrap();
                // **ST-514 lát 2**: newtype trong suốt dưới expect Float
                // (vd `let x: float = F(1)`) phải lưu Float thật như biên trực tiếp.
                let muon = expect == Some(&Type::Float);
                if muon {
                    if let HExpr::Lit { lit, ty, .. } = &mut a {
                        if lit.kind == LitKind::Int {
                            if let Some(s2) = chuoi::so_nguyen_thap_phan(&lit.text) {
                                lit.kind = LitKind::Float;
                                lit.text = s2;
                                *ty = Type::Float;
                            }
                        }
                    }
                }
                return a;
            }
        }
        self.maybe_enum_lit(callee, args, named, expect, span)
    }

    /// **ST-817** — `lhs |> f(args)` / `lhs |> f(a, _, b)`: hạ `f` rồi chèn `lhs` vào đối số
    /// đầu (hoặc đúng placeholder `_`), cuối cùng chạy **cùng** pipeline hoàn tất lời gọi.
    pub(super) fn lower_pipe_call(
        &mut self,
        lhs: &Node,
        call: &Node,
        expect: Option<&Type>,
        span: Span,
    ) -> HExpr {
        if call.kind == NodeKind::GenericCall {
            self.diag(
                &vis_diag::TYPE_CODES[0],
                "`|>` chưa hỗ trợ lời gọi generic (`f[T](…)`) — gọi thẳng rồi pipe",
                span,
            );
            return HExpr::Error { span };
        }
        let Some(callee_node) = call.children().next() else {
            return HExpr::Error { span };
        };
        let callee = self.lower_callee(callee_node);
        let kq = call
            .child(NodeKind::Args)
            .map(|a| self.lower_args_chen_lhs(a, &callee, expect, lhs, span));
        let (args, named) = match kq {
            Some(Some(v)) => v,
            Some(None) => return HExpr::Error { span },
            None => {
                let want = self.expect_call_args(&callee, expect).0.into_iter().next();
                (vec![self.lower_expr_as(lhs, want)], Vec::new())
            }
        };
        self.hoan_tat_goi(callee, args, named, expect, None, span)
    }
}

/// **ST-871** — kiểu đích của impl tĩnh có xuất hiện trong kiểu mong đợi không (chọn
/// `Type.from_json` đúng instantiation khi có nhiều bản concrete).
fn type_khop_du_doan(dich: &Type, mong: &Type) -> bool {
    if dich == mong {
        return true;
    }
    match mong {
        Type::Opt(t) | Type::List(t) | Type::Set(t) | Type::Stream(t) => type_khop_du_doan(dich, t),
        Type::Map(a, b) | Type::Result(a, b) => {
            type_khop_du_doan(dich, a) || type_khop_du_doan(dich, b)
        }
        _ => false,
    }
}
