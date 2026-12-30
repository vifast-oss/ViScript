// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A4** — kiểm thân/câu lệnh (`than_value`, `kiem_stmt`, `kiem_than_bo`)
//! của `tyck`, tách khỏi `tyck/mod.rs` (**chỉ di chuyển mã**, giữ `pub(crate)`).

use super::*;

impl<'a> Checker<'a> {
    /// Kiểu **giá trị** của một thân: kiểu biểu thức **cuối**, không có thì `()` (§5.1).
    pub(crate) fn than_value(&mut self, body: &[HStmt]) -> Type {
        self.kiem_than_ngu_canh(body, true)
    }

    /// Kiểm một câu lệnh; trả "kiểu giá trị" (chỉ `HStmt::Expr` có giá trị).
    pub(crate) fn kiem_stmt(&mut self, s: &HStmt) -> Type {
        match s {
            HStmt::Let {
                pat,
                ty,
                init,
                else_,
                ..
            } => {
                // ST-412c: khi đích là list[dyn Trait], kiểm từng phần tử với trait.
                let got = if let (Some(ann), vis_hir::hir::HExpr::List { items, .. }) =
                    (ty.as_ref(), init)
                {
                    let ann_r = self.resolve_ann(ann, init.span());
                    if let Type::List(inner) = &ann_r {
                        if let Type::DynTrait(tr) = inner.as_ref() {
                            let mut bad = false;
                            for it in items {
                                let t = self.kiem_expr(it);
                                if !self.thoa_dyn_trait(&t, tr) {
                                    self.diag_mau(
                                        MISMATCH,
                                        "t0024",
                                        it.span(),
                                        &[(self.show(&t)).to_string(), (tr).to_string()],
                                    );
                                    bad = true;
                                }
                            }
                            if bad {
                                Type::Error
                            } else {
                                ann_r
                            }
                        } else {
                            self.kiem_expr(init)
                        }
                    } else {
                        self.kiem_expr(init)
                    }
                } else {
                    self.kiem_expr(init)
                };
                // **R3b (VD-178)**: `let x = r else:` — bóc `Result[T, E]`/`T?` cho ràng buộc;
                // khối `else` nhận lỗi (`E`) hoặc không có ràng buộc (`T?`).
                // **VD-263**: binder của `else e` xác định theo *pattern*, không theo kiểu vế phải:
                // `Ok(x)`/tên trần trên `Result` ⇒ payload `Err` (E); `Err(e)`/`Some(x)`/`None`/
                // pattern khác ⇒ `()`; `let x = o` trên Option ⇒ `()`. Interp + VM dùng cùng luật
                // (`HPat::else_binds_err`) nên không còn giá trị sai kiểu/không bind.
                let (declared, loi) = match else_ {
                    Some(_) => match &got {
                        Type::Result(t, e) => {
                            let binder = if pat.else_binds_err() {
                                (**e).clone()
                            } else {
                                Type::Unit
                            };
                            ((**t).clone(), binder)
                        }
                        Type::Opt(t) => ((**t).clone(), Type::Unit),
                        Type::Error => (Type::Error, Type::Error),
                        Type::Unknown => (Type::Unknown, Type::Unknown),
                        other => {
                            let o = other.clone();
                            self.diag_mau(
                                MISMATCH,
                                "t0025",
                                init.span(),
                                std::slice::from_ref(&(self.show(&o)).to_string()),
                            );
                            (Type::Error, Type::Error)
                        }
                    },
                    None => (got.clone(), Type::Unit),
                };
                let declared = match ty {
                    Some(ann) => {
                        let raw = self.resolve_ann(ann, init.span());
                        // **ST-591 (VD-659)**: annot chứa generic (`Hop[T]`) chuẩn hoá như
                        // tham số (không `la_than`) để không rơi VS0403 khi đọc trường.
                        let ann = if self.la_than(&raw) {
                            raw
                        } else {
                            self.chuan(&raw)
                        };
                        self.coerce_cuoi(init, &declared, &ann, "khai báo `let`");
                        ann
                    }
                    None => declared,
                };
                // **VD-260**: pattern bác được (`Some`, `Ok`, literal, …) phải khớp theo **kiểu đầy
                // đủ** của giá trị (`T?`/`Result`), không phải kiểu đã bóc của `let … else`.
                // `let x = r else:` (tên trần) vẫn nhận kiểu đã bóc theo R3b.
                let pat_subj = if matches!(
                    pat,
                    vis_hir::hir::HPat::Bind { .. } | vis_hir::hir::HPat::Wild { .. }
                ) {
                    declared.clone()
                } else if else_.is_some() {
                    got.clone()
                } else {
                    declared.clone()
                };
                // **VD-259**: or-pattern trong `let` — kiểm theo use-set của thân hàm.
                let uses = self.fn_uses.clone();
                self.kiem_or_bind(pat, &pat_subj, &uses);
                // **VD-260**: `let` không có `else` chỉ nhận pattern **phủ hết**.
                if else_.is_none() {
                    self.kiem_let_phu_het(pat, &pat_subj);
                }
                // **VD-263**: ảnh chụp **trước** khi bind pattern — khối `else` phải được kiểm
                // bằng môi trường trước binding; tên pattern không sống trong `else`.
                // Chỉ chụp khi thật có `else` (không làm chậm mọi `let` thường).
                let truoc = else_.as_ref().map(|_| self.luu_env());
                let co_init = self.expr_co_gen(init);
                let rong_init = self.expr_rong_sym(init);
                // **ST-517 #245 R1 (p9)**: `let v = match/if …` — cờ arm-local đã
                // restore env, chuyển sang provenance của chính `v` để lần annot sau
                // (`let w: int = v`) còn thấy dấu bẩn.
                let arm_ban = std::mem::take(&mut self.arm_pat_ban);
                let pat_init = self.expr_pat_err(init)
                    || (matches!(
                        init,
                        vis_hir::hir::HExpr::If { .. } | vis_hir::hir::HExpr::Match { .. }
                    ) && arm_ban)
                    || (else_.is_some()
                        && ty.is_none()
                        && pat_subj.is_error_or_unknown()
                        && matches!(got, Type::Result(..) | Type::Opt(..)));
                self.bind_pat(pat, &pat_subj);
                self.dat_co_pat(pat, co_init);
                self.dat_rong_pat(pat, rong_init);
                self.dat_pat_err_pat(pat, pat_init);
                if let Some(e) = else_ {
                    if let Some(truoc) = truoc {
                        self.tra_env(truoc);
                    }
                    // Tên lỗi của `else` chỉ sống trong khối `else`.
                    if let Some(sym) = e.bind_sym {
                        let pat_e = loi.is_error_or_unknown()
                            && matches!(got, Type::Result(..) | Type::Opt(..));
                        self.set_ty(sym, loi);
                        self.set_gen(sym, co_init);
                        self.set_pat_err(sym, pat_e);
                    }
                    let _ = self.kiem_than_ngu_canh(&e.body, false);
                    // **VD-263**: khối `else` phải phân kỳ trên **mọi** nhánh; nếu rơi xuống cuối
                    // thì pattern không có giá trị và hai engine từng lệch nhau (`VS0501` ↔ `()`).
                    if !flow::than_luon_thoat(&e.body) {
                        self.diag_mau(ELSE_KHONG_THOAT, "t0026", e.span, &[]);
                    }
                    // Trả binding của nhánh khớp để các câu sau không báo `VS0301` oan khi
                    // chính khối `else` đã bị từ chối.
                    self.bind_pat(pat, &pat_subj);
                    self.dat_co_pat(pat, co_init);
                    self.dat_rong_pat(pat, rong_init);
                    self.dat_pat_err_pat(pat, pat_init);
                }
                Type::Unit
            }
            HStmt::Var {
                name,
                span,
                sym,
                ty,
                init,
                ..
            } => {
                let got = self.kiem_expr(init);
                let declared = match ty {
                    Some(ann) => {
                        let raw = self.resolve_ann(ann, init.span());
                        let ann = if self.la_than(&raw) {
                            raw
                        } else {
                            self.chuan(&raw)
                        };
                        self.coerce_cuoi(init, &got, &ann, "khai báo `var`");
                        ann
                    }
                    None => got,
                };
                let _ = name;
                let co_init = self.expr_co_gen(init);
                let rong_init = self.expr_rong_sym(init);
                // **ST-517 #245 R1 (p9)**: như nhánh `let` — `var v = match/if …` giữ
                // provenance bẩn cho các lần gán/annot sau.
                let arm_ban = std::mem::take(&mut self.arm_pat_ban);
                let pat_init = self.expr_pat_err(init)
                    || (matches!(
                        init,
                        vis_hir::hir::HExpr::If { .. } | vis_hir::hir::HExpr::Match { .. }
                    ) && arm_ban);
                self.set_ty(*sym, declared);
                self.set_gen(*sym, co_init);
                self.set_rong(*sym, rong_init);
                self.set_pat_err(*sym, pat_init);
                self.set_mutable(*sym);
                let _ = span;
                Type::Unit
            }
            HStmt::Assign {
                target,
                op,
                value,
                span,
            } => {
                // **#224(P) B9**: cập nhật cờ provenance theo giá trị gán mới — tính
                // TRƯỚC khi ghi (capture-before-write) và đặt trước nhánh bỏ qua
                // thân method (nếu không nằm ở đây thì idempotent hai lượt vẫn đúng
                // vì helper thuần đọc; đặt trước để lượt method cũng ghi).
                if matches!(*op, vis_hir::hir::AssignOp::Set) {
                    if let HExpr::Var { sym: Some(id), .. } = target {
                        let co = self.expr_co_gen(value);
                        let rong = self.expr_rong_sym(value);
                        let pat = self.expr_pat_err(value);
                        self.set_gen(*id, co);
                        self.set_rong(*id, rong);
                        self.set_pat_err(*id, pat);
                    }
                }
                // **VD-262 + ST-806**: thân phương thức — `kiem_impl` đã kiểm gốc bất biến/tạm/`?.`;
                // dùng `kiem_dich_trong_pt` để không báo trùng bất biến nhưng vẫn kiểm đủ kiểu
                // trường/chỉ số và ép kiểu vế phải (`=`/`+=`…).
                let wanted = if self.bo_qua_gan_pt {
                    self.kiem_dich_trong_pt(target)
                } else {
                    self.kiem_dich(target, *op)
                };
                let got = self.kiem_expr(value);
                let _ = span;
                match op {
                    vis_hir::hir::AssignOp::Set => {
                        self.coerce_cuoi(value, &got, &wanted, "gán");
                    }
                    _ => {
                        // `+=` … ⇒ kiểm như `target + value` rồi ép về kiểu đích.
                        let op2 = match op {
                            vis_hir::hir::AssignOp::Add => vis_hir::hir::BinOp::Add,
                            vis_hir::hir::AssignOp::Sub => vis_hir::hir::BinOp::Sub,
                            vis_hir::hir::AssignOp::Mul => vis_hir::hir::BinOp::Mul,
                            vis_hir::hir::AssignOp::Div => vis_hir::hir::BinOp::Div,
                            // **R7-fix (VD-178)**: `//=` kiểm như `//` (trước đây rơi vào `%`).
                            vis_hir::hir::AssignOp::FloorDiv => vis_hir::hir::BinOp::FloorDiv,
                            _ => vis_hir::hir::BinOp::Rem,
                        };
                        let v_lit = vd238::is_int_lit(value);
                        if let Some(res) = num::so_hoc(op2, &wanted, &got, false, v_lit) {
                            self.coerce(&res, &wanted, value.span(), "gán ghép");
                        } else if op2 == vis_hir::hir::BinOp::FloorDiv {
                            // **R7-fix (VD-178)**: `//=` chỉ có cho `int` — kiểu khác ⇒ `VS0414`.
                            self.diag_mau(
                                TOAN_TU,
                                "t0027",
                                value.span(),
                                &[
                                    (self.show(&wanted)).to_string(),
                                    (self.show(&got)).to_string(),
                                ],
                            );
                        } else {
                            self.coerce_e(value, &got, &wanted, "gán ghép");
                        }
                    }
                }
                Type::Unit
            }
            HStmt::Expr(e) => {
                let t = self.kiem_expr(e);
                self.kiem_canh_bao_must_use(e, &t);
                t
            }
            // **0.13-1c**: `defer expr` kiểm kiểu như câu lệnh thường, bỏ giá trị.
            // Cấm `return`/`break`/`continue`/`?` bên trong biểu thức (kể cả trong nhánh
            // `if`/`match` của biểu thức defer; lambda lồng là hàm riêng nên hợp lệ).
            HStmt::Defer { expr, span } => {
                let _t = self.kiem_expr(expr);
                if let Some(sp) = defer_co_dieu_khien_cam(expr) {
                    self.diags.push(vis_syntax::Diagnostic {
                        code: MISMATCH,
                        message: "`return`/`break`/`continue`/`?` không được dùng trong biểu thức `defer`"
                            .to_string(),
                        span: sp,
                        line: 0,
                        col: 0,
                        suggestion: None,
                        msg_id: None,
                        args: Vec::new(),
                    });
                }
                let _ = span;
                Type::Unit
            }
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                span,
            } => {
                // VD-47: `if` ở vị trí câu lệnh **vẫn cho giá trị** (`if x: 1 else: 2` là `int`);
                // không có `else` ⇒ `()`. **VD-259**: ngữ cảnh giá trị do `flow.rs` quyết định.
                self.kiem_if_stmt(cond, then, elifs, else_.as_deref(), *span)
            }
            HStmt::For {
                pat,
                iter,
                body,
                label,
                ..
            } => {
                let it = self.kiem_expr(iter);
                let elem = self.elem_of_iter(&it, iter.span());
                // **VD-260**: binding của `for` chỉ sống trong vòng; pattern bác được ⇒ từ chối.
                let snap = self.luu_env();
                // **VD-259**: or-pattern trong `for` — use-set là thân vòng lặp.
                let uses = pat::than_uses(body);
                self.kiem_or_bind(pat, &elem, &uses);
                self.kiem_for_phu_het(pat, &elem);
                let co_iter = self.expr_co_gen(iter);
                let rong_iter = self.expr_rong_sym(iter);
                let pat_iter = self.expr_pat_err(iter);
                self.bind_pat(pat, &elem);
                self.dat_co_pat(pat, co_iter);
                self.dat_rong_pat(pat, rong_iter);
                self.dat_pat_err_pat(pat, pat_iter);
                // ST-13b (mục 3): thân vòng lặp **bỏ** giá trị cuối, không ép `unit`.
                self.loop_depth += 1;
                self.loop_labels.push(label.clone());
                self.kiem_than_bo(body);
                self.loop_labels.pop();
                self.loop_depth -= 1;
                self.tra_env(snap);
                Type::Unit
            }
            HStmt::While {
                cond, body, label, ..
            } => {
                // **ST-226 (R18b)**: `while let` dùng chung `kiem_cond` với `if let`.
                let snap = self.luu_env();
                self.loop_depth += 1;
                self.loop_labels.push(label.clone());
                self.kiem_cond(cond, body);
                self.kiem_than_bo(body);
                self.loop_labels.pop();
                self.loop_depth -= 1;
                self.tra_env(snap);
                Type::Unit
            }
            HStmt::Loop { body, label, .. } => {
                self.loop_depth += 1;
                self.loop_labels.push(label.clone());
                self.kiem_than_bo(body);
                self.loop_labels.pop();
                self.loop_depth -= 1;
                Type::Unit
            }
            HStmt::Scope { body, .. } => {
                // ST-13b (mục 3): `scope` **cho giá trị khối** — thống nhất với interp.
                // **VD-259**: câu cuối chỉ ở vị trí cần giá trị khi chính `scope` đang ở đó.
                let value = self.in_value;
                self.kiem_than_ngu_canh(body, value)
            }
            HStmt::Return { value, span } => {
                let want = self.cur_ret.clone().unwrap_or(Type::Error);
                match value {
                    Some(e) => {
                        let t = self.kiem_expr(e);
                        // **VD-238** (giữ) + **VD-241 §7**: `None` trả về hợp lệ khi kiểu đích **ngoài cùng** là `Option`.
                        if vd238::la_none_bare(e) && !vd238::la_none_dich_opt(&want) {
                            self.diag_mau(
                                MISMATCH,
                                "t0004",
                                *span,
                                std::slice::from_ref(&(self.types.show(&want)).to_string()),
                            );
                        } else if !want.is_error() {
                            let dest_raw = self.cur_ret_raw.clone();
                            self.coerce_e_dest_cuoi(
                                e,
                                &t,
                                &want,
                                dest_raw.as_ref(),
                                "`return`",
                                None,
                                None,
                            );
                        }
                    }
                    None => {
                        if !want.is_error() && want != Type::Unit {
                            self.coerce(&Type::Unit, &want, *span, "`return`");
                        }
                    }
                }
                // ST-13b (mục 1): `return` **phân kỳ** — kiểu `never`, nhận mọi kiểu trả về.
                Type::Never
            }
            HStmt::Break { label, span } | HStmt::Continue { label, span } => {
                // **VD-259**: chỉ trong vòng lặp cùng hàm + ở vị trí câu lệnh (`flow.rs`).
                self.kiem_nhay(matches!(s, HStmt::Break { .. }), label.as_deref(), *span)
            }
            HStmt::Match {
                subject,
                arms,
                span,
            } => {
                let subj = self.kiem_expr(subject);
                let co_subj = self.expr_co_gen(subject);
                let rong_subj = self.expr_rong_sym(subject);
                let pat_subj = self.expr_pat_err(subject);
                let value = self.in_value;
                let mut acc: Option<Type> = None;
                let mut arm_pat_ban = false;
                for arm in arms {
                    // **VD-260**: binding của mỗi nhánh `match` chỉ sống trong nhánh đó.
                    let snap = self.luu_env();
                    let uses = pat::arm_uses(arm.guard.as_ref(), &arm.body);
                    self.kiem_or_bind(&arm.pat, &subj, &uses); // ST-239 / VD-259
                    self.bind_pat(&arm.pat, &subj);
                    self.dat_co_pat(&arm.pat, co_subj);
                    self.dat_rong_pat(&arm.pat, rong_subj);
                    self.dat_pat_err_pat(&arm.pat, pat_subj);
                    if let Some(g) = &arm.guard {
                        let gt = self.kiem_expr(g);
                        self.coerce(&gt, &Type::Bool, g.span(), "guard `if`");
                    }
                    // **VD-259**: thân nhánh chỉ ở vị trí cần giá trị khi `match` đang ở đó.
                    let t = self.kiem_than_ngu_canh(&arm.body, value);
                    arm_pat_ban |= self.cuoi_pat_err | std::mem::take(&mut self.arm_pat_ban);
                    self.tra_env(snap);
                    match &mut acc {
                        None => acc = Some(t),
                        Some(a) => self.unify_branch(a, &t, arm.span),
                    }
                }
                self.xet_het(&subj, Some(subject), arms, *span);
                self.arm_pat_ban = arm_pat_ban;
                // VD-47: `match` ở vị trí câu lệnh vẫn cho giá trị (hợp nhất các arm).
                acc.unwrap_or(Type::Unit)
            }
            HStmt::Block { body, .. } => {
                // VD-47: khối con ở đuôi **cho giá trị** của nó.
                // **VD-259**: chỉ khi chính khối đang ở vị trí cần giá trị.
                let value = self.in_value;
                self.kiem_than_ngu_canh(body, value)
            }
        }
    }

    /// Kiểm thân khối **bỏ giá trị cuối** (vòng lặp — ST-13b mục 3).
    pub(crate) fn kiem_than_bo(&mut self, body: &[HStmt]) {
        let _ = self.kiem_than_ngu_canh(body, false);
    }
}

/// **0.13-1c**: tìm `return`/`break`/`continue`/`?` trong biểu thức `defer` (không đi vào
/// thân `lambda` lồng — đó là hàm riêng). Trả span đầu tiên vi phạm.
fn defer_co_dieu_khien_cam(e: &vis_hir::hir::HExpr) -> Option<Span> {
    use vis_hir::hir::{HCond, HExpr, HStmt};
    fn than(ss: &[HStmt]) -> Option<Span> {
        ss.iter().find_map(stmt)
    }
    fn cond(c: &HCond) -> Option<Span> {
        match c {
            HCond::Expr(e) => expr(e),
            HCond::Let { value, .. } => expr(value),
        }
    }
    fn stmt(s: &HStmt) -> Option<Span> {
        match s {
            HStmt::Return { span, .. }
            | HStmt::Break { span, .. }
            | HStmt::Continue { span, .. } => Some(*span),
            HStmt::Let { init, else_, .. } => {
                expr(init).or_else(|| else_.as_ref().and_then(|e| than(&e.body)))
            }
            HStmt::Var { init, .. } => expr(init),
            HStmt::Assign { target, value, .. } => expr(target).or_else(|| expr(value)),
            HStmt::Expr(e) | HStmt::Defer { expr: e, .. } => expr(e),
            HStmt::If {
                cond: c,
                then,
                elifs,
                else_,
                ..
            } => cond(c)
                .or_else(|| than(then))
                .or_else(|| elifs.iter().find_map(|(c, b)| cond(c).or_else(|| than(b))))
                .or_else(|| else_.as_deref().and_then(than)),
            HStmt::For { iter, body, .. } => expr(iter).or_else(|| than(body)),
            HStmt::While { cond: c, body, .. } => cond(c).or_else(|| than(body)),
            HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
                than(body)
            }
            HStmt::Match { subject, arms, .. } => expr(subject).or_else(|| {
                arms.iter()
                    .find_map(|a| a.guard.as_ref().and_then(expr).or_else(|| than(&a.body)))
            }),
        }
    }
    fn expr(e: &HExpr) -> Option<Span> {
        match e {
            HExpr::Try { span, .. } => Some(*span),
            HExpr::Lit { .. }
            | HExpr::Var { .. }
            | HExpr::CmdBlock { .. }
            | HExpr::Error { .. } => None,
            HExpr::Bin { lhs, rhs, .. } => expr(lhs).or_else(|| expr(rhs)),
            HExpr::Un { expr: x, .. }
            | HExpr::Field { base: x, .. }
            | HExpr::Ref { expr: x, .. }
            | HExpr::Await { expr: x, .. }
            | HExpr::Opt { value: Some(x), .. }
            | HExpr::ChanNew { cap: x, .. } => expr(x),
            HExpr::Opt { value: None, .. } => None,
            HExpr::Call {
                callee,
                args,
                named,
                ..
            }
            | HExpr::Spawn {
                callee,
                args,
                named,
                ..
            } => expr(callee)
                .or_else(|| args.iter().find_map(expr))
                .or_else(|| named.iter().find_map(|(_, a)| expr(a))),
            HExpr::Index { base, index, .. } => expr(base).or_else(|| expr(index)),
            HExpr::List { items, .. }
            | HExpr::Set { items, .. }
            | HExpr::Tuple { items, .. }
            | HExpr::EnumLit { args: items, .. } => items.iter().find_map(expr),
            HExpr::Map { entries, .. } => entries
                .iter()
                .find_map(|(k, v)| expr(k).or_else(|| expr(v))),
            HExpr::Record { fields, .. } => fields.iter().find_map(|(_, v)| expr(v)),
            HExpr::With { base, fields, .. } => {
                expr(base).or_else(|| fields.iter().find_map(|(_, v)| expr(v)))
            }
            HExpr::If {
                cond: c,
                then,
                elifs,
                else_,
                ..
            } => cond(c)
                .or_else(|| than(then))
                .or_else(|| elifs.iter().find_map(|(c, b)| cond(c).or_else(|| than(b))))
                .or_else(|| than(else_)),
            HExpr::Match { subject, arms, .. } => expr(subject).or_else(|| {
                arms.iter()
                    .find_map(|a| a.guard.as_ref().and_then(expr).or_else(|| than(&a.body)))
            }),
            // Lambda là hàm riêng — `return`/`?` bên trong thuộc lambda đó, không phải defer.
            HExpr::Lambda { .. } => None,
            HExpr::Interp { parts, .. } => parts.iter().find_map(|p| match p {
                vis_hir::hir::InterpPart::Str(_) => None,
                vis_hir::hir::InterpPart::Expr(x)
                | vis_hir::hir::InterpPart::ExprSpec { expr: x, .. } => expr(x),
            }),
        }
    }
    expr(e)
}
