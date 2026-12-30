// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a (VD-285)** — thi hành câu lệnh (`exec_stmt`), tách khỏi `interp.rs`.
//! Chuyển **nguyên văn**, không đổi ngữ nghĩa.

use super::*;
/// **ST-317a F1** — `e` là chính biến `id` (`HExpr::Var`).
fn cung_bien(e: &HExpr, id: u32) -> bool {
    matches!(e, HExpr::Var { sym: Some(gid), .. } if *gid == id)
}

impl<'a> Interp<'a> {
    /// **ST-317a F1/F2** — `r = r with f: v` (đích và gốc **cùng** biến): ghi tại chỗ `O(1)`.
    ///
    /// VM đã làm việc này tự động: `Instr::With` gọi `tach_dich` trước khi áp nên
    /// `Rc::make_mut` thấy `strong_count == 1`. Interp đánh giá `with` như **biểu thức**
    /// (clone khỏi ô) nên trước F1 luôn chép sâu; ở đây đánh giá gốc + vế phải **trước**
    /// (đúng thứ tự quan sát), rồi **rút ô đích** và áp qua `value_ops::voi` (cùng nguồn với
    /// VM). Alias còn sống ⇒ `strong_count >= 2` ⇒ `make_mut` tự CoW, bản cũ không đổi.
    ///
    /// **F2 (P1 audit `cd7325b6`)**: bookkeeping phải **y hệt** đường `HExpr::With` thường —
    /// `lvalue_get` (kiểm ô, không charge) → `vao_expr` của nút `With` (`steps`, `worker_tick`,
    /// `E_EXPR`) → eval base/trường (mỗi nút tự charge) → `E_ASSIGN` → `lvalue_set`. Trước F2
    /// fast-path bỏ `E_EXPR`/`steps`/`worker_tick` của nút `With`, nên interp rẻ hơn VM 1 đơn vị
    /// mỗi vòng và lệch ngưỡng `--max-budget` (interp 0, VM `VS0510`).
    ///
    /// Fast-path **luôn** xử lý (không fallback) khi đích và gốc cùng biến; mọi nhánh lỗi trả
    /// đúng chuỗi/`span` như `HExpr::With`/`HStmt::Assign` cũ.
    fn gan_with_tai_cho(&mut self, target: &HExpr, id: u32, value: &HExpr, span: Span) -> R<()> {
        let HExpr::With {
            base,
            fields,
            span: wspan,
        } = value
        else {
            unreachable!("chỗ gọi đã khớp `HExpr::With`")
        };
        let wspan = *wspan;
        // (1) `lvalue_get(HExpr::Var)` của đường thường: chỉ kiểm ô, không charge/steps.
        if !self.env.borrow().contains_key(&id) {
            return Err(Abort::Trap(Trap::mau(RT, "t0566", target.span(), &[])));
        }
        // (2) prologue nút `With` — **dùng chung** với `Interp::eval` (F2).
        if let Some(a) = self.vao_expr(value) {
            return Err(a);
        }
        // (3) `HExpr::With`: eval base rồi từng trường (mỗi nút tự `steps`/charge).
        let b = self.eval(base)?;
        let Value::Record(rec) = &b else {
            return Err(Abort::Trap(
                Trap::new(
                    RT,
                    format!("`with` cần bản ghi, được `{}`", b.show()),
                    wspan,
                )
                .dich(vis_diag::MsgId::WithOnNonRecord, [b.show()]),
            ));
        };
        let rec_id = self.rec_id_tinh(base, &b);
        let mut pairs = Vec::with_capacity(fields.len());
        for (n, v) in fields {
            let nv = self.eval(v)?;
            let nv = self.lift_truong_ban_ghi(rec_id, n, nv);
            if !rec.fields.iter().any(|(f, _)| f == n) {
                return Err(Abort::Trap(
                    Trap::new(RT, format!("bản ghi không có trường `{n}`"), wspan)
                        .dich(vis_diag::MsgId::NoField, [n.clone(), rec.name.to_string()]),
                ));
            }
            pairs.push((n.clone(), nv));
        }
        if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, span) {
            return Err(a);
        }
        // (4) Kiểm quyền ghi **trước** khi rút ô (P3a: lỗi không làm mất ô đích).
        self.kiem_ghi_duoc(id, span)?;
        // (5) Rút ô đích: hết refcount từ `env` ⇒ `Rc::make_mut` ghi tại chỗ nếu không alias.
        self.env.borrow_mut().remove(&id);
        let mut moi = b;
        if let Err(e) = vis_runtime::value_ops::voi(&mut moi, pairs, wspan) {
            // Phòng thủ: `voi` không lỗi sau khi đã kiểm Record/đủ trường, nhưng trả ô như cũ.
            self.env.borrow_mut().insert(id, moi);
            return Err(e);
        }
        let moi = match self.sym_ty.get(&id) {
            Some(t) if matches!(t, vis_hir::Type::Opt(_)) => opt_lift_maybe(moi, opt_depth_ty(t)),
            _ => moi,
        };
        // (6) `lvalue_set` của đường thường (quyền ghi đã kiểm, thông điệp một nguồn).
        self.lvalue_set(target, moi, span)
    }

    /// **ST-1293 (VD-950, 0.12-2)** — nối chuỗi **tại chỗ** cho `s = s + t` / `s = s + "x"` /
    /// `s += t` ở engine thông dịch. Trước đây `lvalue_get`/`eval(Var)` sao chép sâu
    /// `Value::Str(String)` mỗi vòng ⇒ O(n²); `bin` dùng lại buffer nhưng buffer đã bị clone.
    /// Ở đây RHS được giới hạn ở **Var đã có trong env (khác đích)** hoặc **Lit** — thuần, không
    /// đọc/ghi `s` — nên có thể nối thẳng vào `String` trong ô env sau khi trừ đủ `steps`/charge
    /// như đường cũ. Mọi trường hợp khác (RHS có call, tự nối `s = s + s`, ô không phải `str`,
    /// `let`, kiểu Optional) trả `false` để đường cũ xử lý nguyên vẹn.
    fn thu_gan_noi_chuoi(
        &mut self,
        target: &HExpr,
        op: AssignOp,
        value: &HExpr,
        span: Span,
    ) -> R<bool> {
        let HExpr::Var { sym: Some(id), .. } = target else {
            return Ok(false);
        };
        let id = *id;
        if !self.mutable.contains(&id)
            || matches!(self.sym_ty.get(&id), Some(vis_hir::Type::Opt(_)))
            || !matches!(self.env.borrow().get(&id), Some(Value::Str(_)))
        {
            return Ok(false);
        }
        let (rhs, bin_span, lhs_opt) = match (op, value) {
            (
                AssignOp::Set,
                HExpr::Bin {
                    op: BinOp::Add,
                    lhs,
                    rhs,
                    span,
                },
            ) if matches!(&**lhs, HExpr::Var { sym: Some(lid), .. } if *lid == id) => {
                (rhs.as_ref(), Some(*span), Some(lhs.as_ref()))
            }
            (AssignOp::Add, rhs) => (rhs, None, None),
            _ => return Ok(false),
        };
        let rhs_thuan = match rhs {
            HExpr::Var { sym: Some(rid), .. } => *rid != id && self.env.borrow().contains_key(rid),
            HExpr::Lit { .. } => true,
            _ => false,
        };
        if !rhs_thuan {
            return Ok(false);
        }
        // Đường cũ: `eval(Bin)` trừ `vao_expr(Bin)` rồi `vao_expr(lhs)` trước khi eval RHS.
        if let Some(lhs) = lhs_opt {
            if let Some(a) = self.vao_expr(value) {
                return Err(a);
            }
            if let Some(a) = self.vao_expr(lhs) {
                return Err(a);
            }
        }
        let rv = self.eval(rhs)?;
        let err_span = bin_span.unwrap_or(span);
        match rv {
            Value::Str(rs) => {
                let tong = {
                    let env = self.env.borrow();
                    let Some(Value::Str(cur)) = env.get(&id) else {
                        return Err(Abort::Trap(Trap::mau(RT, "t0566", target.span(), &[])));
                    };
                    cur.len().saturating_add(rs.len())
                };
                if tong > vis_core::limits::STR_MAX_BYTES {
                    return Err(Abort::Trap(Trap::mau(
                        RT,
                        "t0517",
                        err_span,
                        std::slice::from_ref(&tong.to_string()),
                    )));
                }
                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, span) {
                    return Err(a);
                }
                if let Some(Value::Str(cur)) = self.env.borrow_mut().get_mut(&id) {
                    cur.push_str(&rs);
                } else {
                    return Err(Abort::Trap(Trap::mau(RT, "t0566", target.span(), &[])));
                }
                self.ghi_ngoai(id);
                Ok(true)
            }
            other => {
                let cur = self
                    .env
                    .borrow()
                    .get(&id)
                    .cloned()
                    .ok_or_else(|| Abort::Trap(Trap::mau(RT, "t0566", target.span(), &[])))?;
                let new = crate::builtin::bin(BinOp::Add, cur, other, err_span)?;
                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, span) {
                    return Err(a);
                }
                self.lvalue_set(target, new, span)?;
                Ok(true)
            }
        }
    }

    pub(crate) fn exec_stmt(&mut self, s: &HStmt) -> R<Ctrl> {
        self.steps += 1;
        if let Some(a) = self.worker_tick(s.span()) {
            return Err(a);
        }
        if let Some(a) = self.charge(crate::rt::fee::FeeKind::Stmt, s.span()) {
            return Err(a);
        }
        match s {
            HStmt::Let {
                pat,
                ty,
                init,
                else_,
                span,
            } => {
                let v = self.eval(init)?;
                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, *span) {
                    return Err(a);
                }
                // **VD-226 §TEST (A0-proxy)**: tự nâng `T → T?` ở vế phải `let` khi chú thích
                // là `T?` — đồng nhất với codegen (codegen.rs) và spec §4.4 ("tự nâng ở ba vị trí:
                // gán let x: int? = …, trả về → int? …, đối số"). `Some(_)`/`None` giữ nguyên,
                // `Result` giữ nguyên; khác đi thì bọc `Value::some`.
                // **VD-241 §3 (A0, 2026-11-19)** — tự nâng `T → T? → …` tới đủ lớp của annot
                // (một lớp/biên chuyển đổi; không bọc thêm giá trị đã Option/Result).
                let v = if ty_là_opt(ty.as_ref()) {
                    let target = ty.as_ref().map(opt_depth_ty).unwrap_or(0);
                    opt_lift_maybe(v, target)
                } else {
                    v
                };
                // **R3b (VD-178)**: `let x = r else:` — bóc `Ok`/`Some`; ngược lại chạy khối `else`.
                // **VD-260**: pattern **không phải** tên trần (`Some(a)`, `Ok(v)`, …) khớp trên
                // **kiểu đầy đủ** của giá trị; chỉ tên trần mới bóc một lớp như R3b.
                // **VD-263** — cùng luật với frame VM/codegen:
                // - tên trần: `Ok`/`Some` khớp (bind payload), còn lại là nhánh lỗi;
                // - pattern bác được: khớp toàn bộ giá trị; thất bại thì hoàn nguyên binding
                //   một phần trước khi chạy `else`;
                // - binder `else e`: tên trần/`Ok(...)` ⇒ payload `Err`; pattern khác ⇒ `()`.
                if let Some(e) = else_ {
                    let matched = if matches!(pat, HPat::Bind { .. }) {
                        match &v {
                            Value::Enum(e)
                                if ((e.enum_name == "Result" && e.variant == "Ok")
                                    || (e.enum_name == "Option" && e.variant == "Some"))
                                    && e.args.len() == 1 =>
                            {
                                let payload = e.args.get(0).expect("độ dài 1").clone();
                                self.bind_pat(pat, &payload);
                                true
                            }
                            _ => false,
                        }
                    } else {
                        let snap = self.env.borrow().clone();
                        if self.bind_pat_bool(pat, &v) {
                            true
                        } else {
                            *self.env.borrow_mut() = snap;
                            false
                        }
                    };
                    if !matched {
                        if let Some(sym) = e.bind_sym {
                            let binder = crate::value::let_else_binder(pat, &v);
                            self.env.borrow_mut().insert(sym, binder);
                        }
                        return self.exec_block(&e.body);
                    }
                } else {
                    self.bind_pat(pat, &v);
                }
                Ok(Ctrl::Normal)
            }
            HStmt::Var {
                sym,
                init,
                ty,
                span,
                ..
            } => {
                let v = self.eval(init)?;
                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, *span) {
                    return Err(a);
                }
                // **VD-241 §3+ (A0, 2026-11-19)** — biên **khai `var`** có annot Optional nâng
                // giá trị như `let` (mirror codegen `HStmt::Var`): `var x: int?? = Some(7)` ⇒ `x`
                // bằng `Some(Some(7))`. `None` trần giữ nguyên (bước 1 — `lift_opt`).
                let v = if ty_là_opt(ty.as_ref()) {
                    let target_d = ty.as_ref().map(opt_depth_ty).unwrap_or(0);
                    opt_lift_maybe(v, target_d)
                } else {
                    v
                };
                self.env.borrow_mut().insert(*sym, v);
                self.mutable.insert(*sym);
                Ok(Ctrl::Normal)
            }
            HStmt::Assign {
                target,
                op,
                value,
                span,
            } => {
                // **ST-1293** — cổng rẻ trước fast-path nối chuỗi tại chỗ: chỉ đích kiểu `str`
                // và hình dạng nguồn `s = s + t/"x"` hoặc `s += t/"x"` mới vào helper; gán
                // thường (`i = i + 1`, map/list, …) không tốn thêm lookup env.
                if let HExpr::Var { sym: Some(id), .. } = target {
                    // Kiểm **hình dạng cú pháp** trước (không tra env/sym_ty): gán thường
                    // `i = i + 1`, `a = a.add(i)`, `x = … % …` thoát ngay tại đây.
                    let hinh = match (op, value) {
                        (
                            AssignOp::Set,
                            HExpr::Bin {
                                op: BinOp::Add,
                                lhs,
                                rhs,
                                ..
                            },
                        ) => {
                            matches!(&**lhs, HExpr::Var { sym: Some(lid), .. } if *lid == *id)
                                && match &**rhs {
                                    HExpr::Var { sym: Some(rid), .. } => rid != id,
                                    HExpr::Lit { lit, .. } => lit.kind == LitKind::Str,
                                    _ => false,
                                }
                        }
                        (AssignOp::Add, HExpr::Var { sym: Some(rid), .. }) => rid != id,
                        (AssignOp::Add, HExpr::Lit { lit, .. }) => lit.kind == LitKind::Str,
                        _ => false,
                    };
                    if hinh
                        && self.str_syms.get(*id as usize).copied().unwrap_or(false)
                        && self.thu_gan_noi_chuoi(target, *op, value, *span)?
                    {
                        return Ok(Ctrl::Normal);
                    }
                }
                // **ST-56b (VD-97)**: gán **trường/phần tử** của biến `var` — **cùng** ngữ nghĩa
                // codegen (xem `gan_truong`/`gan_chi_so`): thứ tự đánh giá **giống** codegen
                // (nạp ô → chỉ số → giá trị) và kết quả **ghi lại ô** (giá trị, không aliasing).
                // Chỉ `=`; gán ghép trên trường/phần tử đã bị tyck chặn trước.
                if matches!(op, AssignOp::Set) {
                    // **ST-317a F1**: `r = r with f: v` — tách ô đích trước khi áp để `Record`
                    // ghi tại chỗ `O(1)` (cùng cơ chế handoff với VM `Instr::With`).
                    if let HExpr::Var { sym: Some(id), .. } = target {
                        if let HExpr::With { base, .. } = value {
                            if cung_bien(base, *id) {
                                self.gan_with_tai_cho(target, *id, value, *span)?;
                                return Ok(Ctrl::Normal);
                            }
                        }
                    }
                    match target {
                        HExpr::Field { base, name, .. } => {
                            if let HExpr::Var { sym: Some(id), .. } = &**base {
                                let cu = self.doc_o(*id, target.span())?;
                                let dep = self.assign_depth(target, &cu); // ST-248: đích trường Opt
                                let rhs = crate::lift::lift_opt(self.eval(value)?, dep);
                                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, *span)
                                {
                                    return Err(a);
                                }
                                // **ST-316a**: tách ô khỏi `Rc` để ghi tại chỗ O(1).
                                let mut moi = cu;
                                let da_tach = self.tach_o(*id, &moi);
                                if let Err(e) = gan_truong(&mut moi, name, rhs, *span) {
                                    self.tra_o(*id, &moi, da_tach);
                                    return Err(e);
                                }
                                self.ghi_o(*id, moi, *span)?;
                                return Ok(Ctrl::Normal);
                            }
                        }
                        HExpr::Index { base, index, .. } => {
                            if let HExpr::Var { sym: Some(id), .. } = &**base {
                                // **ST-1616 (v0.61.0)**: đường nhanh `list[T]`/`map[K,V]` — ghi
                                // trực tiếp vào ô env sau khi eval index/RHS (không clone `cu`,
                                // không `tach_o`/ghi lại ô); fallback đường cũ cho kiểu khác.
                                let dep_opt = match self.sym_ty.get(id) {
                                    Some(vis_hir::Type::List(el)) => Some(opt_depth_ty(el)),
                                    Some(vis_hir::Type::Map(_, v)) => Some(opt_depth_ty(v)),
                                    _ => None,
                                };
                                if let Some(dep) = dep_opt {
                                    if !self.env.borrow().contains_key(id) {
                                        return Err(Abort::Trap(Trap::mau(
                                            RT,
                                            "t0566",
                                            target.span(),
                                            &[],
                                        )));
                                    }
                                    let i = self.eval(index)?;
                                    let rhs = crate::lift::lift_opt(self.eval(value)?, dep);
                                    if let Some(a) =
                                        self.charge(crate::rt::fee::FeeKind::Assign, *span)
                                    {
                                        return Err(a);
                                    }
                                    {
                                        let mut env = self.env.borrow_mut();
                                        let Some(slot) = env.get_mut(id) else {
                                            return Err(Abort::Trap(Trap::mau(
                                                RT,
                                                "t0566",
                                                target.span(),
                                                &[],
                                            )));
                                        };
                                        gan_chi_so(slot, i, rhs, *span)?;
                                    }
                                    self.kiem_ghi_duoc(*id, *span)?;
                                    self.ghi_ngoai(*id);
                                    return Ok(Ctrl::Normal);
                                }
                                let cu = self.doc_o(*id, target.span())?;
                                // **ST-1586 (v0.51.0)**: đường nhanh đích `xs[i]` khi `xs` có kiểu
                                // `list[T]`/`map[K,V]` đã biết — bỏ `infer_ty` đệ quy mỗi vòng.
                                let dep = self.assign_depth(target, &cu); // ST-248: đích phần tử Opt
                                let i = self.eval(index)?;
                                let rhs = crate::lift::lift_opt(self.eval(value)?, dep);
                                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, *span)
                                {
                                    return Err(a);
                                }
                                // **ST-316a**: tách ô khỏi `Rc` để ghi tại chỗ O(1).
                                let mut moi = cu;
                                let da_tach = self.tach_o(*id, &moi);
                                if let Err(e) = gan_chi_so(&mut moi, i, rhs, *span) {
                                    self.tra_o(*id, &moi, da_tach);
                                    return Err(e);
                                }
                                self.ghi_o(*id, moi, *span)?;
                                return Ok(Ctrl::Normal);
                            }
                            // **ST-60b**: `p.xs[0] = v` (một tầng trường, gốc `var`) — đọc trường,
                            // gán phần tử, rồi **ghi lại trường** rồi ghi lại biến: đúng chuỗi
                            // `p = p with xs: (p.xs[i] = v)` mà codegen phát (`Field`/`Set`/`With`).
                            if let HExpr::Field {
                                base: goc, name, ..
                            } = &**base
                            {
                                if let HExpr::Var { sym: Some(id), .. } = &**goc {
                                    let cu = self.doc_o(*id, target.span())?;
                                    let dep = self.assign_depth(target, &cu); // ST-248: `x.f[i]`
                                    let truong = self.field_of(cu, name, *span)?;
                                    let i = self.eval(index)?;
                                    let rhs = crate::lift::lift_opt(self.eval(value)?, dep);
                                    let mut truong = truong;
                                    gan_chi_so(&mut truong, i, rhs, *span)?;
                                    let cu2 = self.doc_o(*id, target.span())?;
                                    let mut moi = cu2;
                                    gan_truong(&mut moi, name, truong, *span)?;
                                    if let Some(a) =
                                        self.charge(crate::rt::fee::FeeKind::Assign, *span)
                                    {
                                        return Err(a);
                                    }
                                    self.ghi_o(*id, moi, *span)?;
                                    return Ok(Ctrl::Normal);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                // **ST-1622 (v0.63.0)**: đường nhanh gán ghép `x += rhs` trên biến `var`
                // đơn — giữ đúng thứ tự tồn tại ô → eval RHS → cộng (tràn/rơi kiểu về
                // `builtin::bin`) → charge → kiểm quyền ghi → ghi ô, bỏ `lvalue_get`/`lvalue_set`.
                if matches!(op, AssignOp::Add) {
                    if let HExpr::Var { sym: Some(id), .. } = target {
                        let cu = self.env.borrow().get(id).cloned().ok_or_else(|| {
                            Abort::Trap(Trap::mau(RT, "t0566", target.span(), &[]))
                        })?;
                        let rv = self.eval(value)?;
                        let new = match (&cu, &rv) {
                            (Value::Int(a), Value::Int(b)) => {
                                if let Some(v) = a.checked_add(*b) {
                                    Value::Int(v)
                                } else {
                                    crate::builtin::bin(BinOp::Add, cu, rv, *span)?
                                }
                            }
                            _ => crate::builtin::bin(BinOp::Add, cu, rv, *span)?,
                        };
                        if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, *span) {
                            return Err(a);
                        }
                        self.kiem_ghi_duoc(*id, *span)?;
                        self.env.borrow_mut().insert(*id, new);
                        self.ghi_ngoai(*id);
                        return Ok(Ctrl::Normal);
                    }
                }
                // **VD-268**: đích **đường** (`a.b.f`, `xs[0].f`, `a.bs[i].f`, …) hoặc gán ghép
                // trên **lá** trường/phần tử. Ba hình dạng một tầng ở trên giữ nguyên đường cũ.
                if !matches!(target, HExpr::Var { .. }) {
                    if let Some(id) = gan_long::goc_var(target) {
                        self.gan_long(id, target, *op, value, *span)?;
                        return Ok(Ctrl::Normal);
                    }
                }
                // **ST-1592 (v0.53.0)**: đường nhanh gán lại biến `var` đơn (`x = expr` với
                // `x` không phải Optional, RHS không phải call) — bỏ clone `lvalue_get` và tra
                // `mutable`/`sym_ty` lặp lại; giữ nguyên thứ tự kiểm tồn tại → eval RHS → charge
                // → kiểm quyền ghi (trong `lvalue_set`) bằng cách gọi `kiem_ghi_duoc` tại chỗ.
                if matches!(op, AssignOp::Set) {
                    if let HExpr::Var { sym: Some(id), .. } = target {
                        if !matches!(self.sym_ty.get(id), Some(vis_hir::Type::Opt(_)))
                            && !matches!(value, HExpr::Call { .. })
                        {
                            if !self.env.borrow().contains_key(id) {
                                return Err(Abort::Trap(Trap::mau(
                                    RT,
                                    "t0566",
                                    target.span(),
                                    &[],
                                )));
                            }
                            // **ST-1595 (v0.54.0)**: `x = x + rhs` — giữ đúng thứ tự
                            // `vao_expr(Bin)` → `vao_expr(lhs Var)` → nạp ô → eval RHS → cộng
                            // (tràn/rơi kiểu về `builtin::bin`), bỏ một lần tra env/clone ô.
                            if let HExpr::Bin {
                                op: BinOp::Add,
                                lhs,
                                rhs,
                                span: bin_span,
                            } = value
                            {
                                if matches!(&**lhs, HExpr::Var { sym: Some(lid), .. } if *lid == *id)
                                {
                                    if let Some(a) = self.vao_expr(value) {
                                        return Err(a);
                                    }
                                    if let Some(a) = self.vao_expr(lhs) {
                                        return Err(a);
                                    }
                                    let cu =
                                        self.env.borrow().get(id).cloned().ok_or_else(|| {
                                            Abort::Trap(Trap::mau(RT, "t0566", target.span(), &[]))
                                        })?;
                                    let rv = self.eval(rhs)?;
                                    let moi = match (&cu, &rv) {
                                        (Value::Int(a), Value::Int(b)) => {
                                            if let Some(v) = a.checked_add(*b) {
                                                Value::Int(v)
                                            } else {
                                                crate::builtin::bin(BinOp::Add, cu, rv, *bin_span)?
                                            }
                                        }
                                        _ => crate::builtin::bin(BinOp::Add, cu, rv, *bin_span)?,
                                    };
                                    if let Some(a) =
                                        self.charge(crate::rt::fee::FeeKind::Assign, *span)
                                    {
                                        return Err(a);
                                    }
                                    self.kiem_ghi_duoc(*id, *span)?;
                                    self.env.borrow_mut().insert(*id, moi);
                                    self.ghi_ngoai(*id);
                                    return Ok(Ctrl::Normal);
                                }
                            }
                            let rhs = self.eval(value)?;
                            if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, *span) {
                                return Err(a);
                            }
                            self.kiem_ghi_duoc(*id, *span)?;
                            self.env.borrow_mut().insert(*id, rhs);
                            self.ghi_ngoai(*id);
                            return Ok(Ctrl::Normal);
                        }
                    }
                }
                // **Sóng 163 (VD-561)** — nếu RHS là **lời gọi trực tiếp** và đích là biến,
                // báo cho `eval_call` biết ô đích để nó tách ô sau khi eval `k`/`v` (chỉ
                // `map.insert/remove/merge` dùng). Lời gọi lồng thấy cờ `None` (đã `take`).
                let dat_co = matches!(
                    (op, target, value),
                    (
                        AssignOp::Set,
                        HExpr::Var { sym: Some(_), .. },
                        HExpr::Call { .. }
                    )
                );
                if let (true, HExpr::Var { sym: Some(id), .. }) = (dat_co, target) {
                    self.gan_tai_cho = Some(*id);
                }
                // **Sóng 163 (VD-561)** — đường nhanh không được giữ thêm handle `cur`: chỉ
                // kiểm ô **tồn tại** (cùng trap như `lvalue_get`), nếu không `Rc::make_mut`
                // vẫn thấy `strong_count ≥ 2` và chép map.
                let cur = if dat_co {
                    match target {
                        HExpr::Var { sym: Some(id), .. } => {
                            if !self.env.borrow().contains_key(id) {
                                return Err(Abort::Trap(Trap::mau(RT, "t0566", *span, &[])));
                            }
                            Value::Unit
                        }
                        _ => self.lvalue_get(target)?,
                    }
                } else {
                    self.lvalue_get(target)?
                };
                let rhs = self.eval(value);
                if dat_co {
                    self.gan_tai_cho = None;
                }
                let rhs = rhs?;
                // **VD-241 §3+ (A0, 2026-11-19)** — biên **gán lại `=`** nâng một lớp khi đích là
                // biến `var` có annot Optional (`x = Some(7)` với `x: int??` ⇒ `x` bằng
                // `Some(Some(7))`). Đích `let` không gán được (tyck chặn trước). `None` trần giữ
                // nguyên (bước 1). **Chưa** nâng ở đích trường/chỉ số (`x.f = …`, `x[i] = …`) —
                // xem báo cáo.
                let rhs = match op {
                    AssignOp::Set => match target {
                        HExpr::Var { sym: Some(id), .. } => {
                            // **VD-260**: kiểu đích là kiểu **suy ra** của biến (annot hoặc từ
                            // initializer) — `var x = Some(5); x = 7` ⇒ `Some(7)` như VM.
                            let want = self
                                .sym_ty
                                .get(id)
                                .filter(|t| matches!(t, vis_hir::Type::Opt(_)))
                                .cloned();
                            match want {
                                Some(t) => opt_lift_maybe(rhs, opt_depth_ty(&t)),
                                None => rhs,
                            }
                        }
                        _ => rhs,
                    },
                    _ => rhs,
                };
                let new = match op {
                    AssignOp::Set => rhs,
                    _ => {
                        let bop = match op {
                            AssignOp::Add => BinOp::Add,
                            AssignOp::Sub => BinOp::Sub,
                            AssignOp::Mul => BinOp::Mul,
                            AssignOp::Div => BinOp::Div,
                            // **R7 (VD-178)**: `//=` — chia lấy phần nguyên.
                            AssignOp::FloorDiv => BinOp::FloorDiv,
                            _ => BinOp::Rem,
                        };
                        crate::builtin::bin(bop, cur, rhs, *span)?
                    }
                };
                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Assign, *span) {
                    return Err(a);
                }
                self.lvalue_set(target, new, *span)?;
                Ok(Ctrl::Normal)
            }
            HStmt::Expr(e) => {
                // **ST-811 (K3)**: chỉ câu lệnh **độc lập** `xs.push(v)` mới ghi ngược `xs`;
                // cờ tiêu thụ ở nút gốc của `eval` nên `let y = xs.push(v)`/`print(xs.push(v))`
                // (call lồng) không bị đổi ngầm.
                if let HExpr::Call { callee, .. } = e {
                    if let HExpr::Field {
                        base,
                        name,
                        optional: false,
                        ..
                    } = &**callee
                    {
                        if name == "push" {
                            if let HExpr::Var { sym: Some(id), .. } = &**base {
                                self.push_cau_lenh = Some(*id);
                            }
                        }
                    }
                }
                let v = self.eval(e)?;
                self.last = Some(v);
                Ok(Ctrl::Normal)
            }
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                // VD-47: `if` **có** `else` cho giá trị của nhánh đã chạy; **không** `else` ⇒ `()`.
                let has_else = matches!(else_, Some(b) if !b.is_empty());
                let (min, max) = core_types::goi::do_if(
                    then,
                    elifs,
                    else_.as_deref(),
                    &self.sym_ty,
                    self.types,
                    &self.fn_rets,
                    &self.mret,
                );
                let mut ctrl = Ctrl::Normal;
                let mut ran = false;
                if self.eval_cond(cond)? {
                    ctrl = self.exec_block(then)?;
                    ran = true;
                }
                if !ran {
                    for (c, body) in elifs {
                        if self.eval_cond(c)? {
                            ctrl = self.exec_block(body)?;
                            ran = true;
                            break;
                        }
                    }
                }
                if !ran {
                    if let Some(b) = else_ {
                        if !b.is_empty() {
                            ctrl = self.exec_block(b)?;
                        }
                    }
                }
                if !has_else {
                    self.last = None;
                } else if let Some(v) = self.last.take() {
                    self.last = Some(core_types::goi::boc_nhanh(v, min, max));
                }
                Ok(ctrl)
            }
            HStmt::For {
                pat,
                iter,
                body,
                label,
                ..
            } => {
                let it = self.eval(iter)?;
                let items = self.iter_items(it, iter.span())?;
                self.loop_depth += 1;
                let ctrl = self.exec_for(pat, items, body, label.as_deref(), s.span());
                self.loop_depth -= 1;
                self.last = None;
                ctrl
            }
            HStmt::While {
                cond, body, label, ..
            } => {
                let mut guard = 0usize;
                let nhan = label.as_deref();
                let mut ctrl = Ok(Ctrl::Normal);
                self.loop_depth += 1;
                // **ST-226 (R18b)**: `while let` dùng chung bộ máy `eval_cond` với `if let`.
                loop {
                    if let Some(a) = self.charge(crate::rt::fee::FeeKind::Loop, s.span()) {
                        self.loop_depth -= 1;
                        return Err(a);
                    }
                    if !self.eval_cond(cond)? {
                        break;
                    }
                    guard += 1;
                    if guard > crate::rt::fee::MAX_LOOP_ITERATIONS as usize {
                        self.loop_depth -= 1;
                        return Err(Abort::Trap(Trap::mau(RT, "t0608", s.span(), &[])));
                    }
                    match self.exec_block(body) {
                        Ok(Ctrl::Break) => break,
                        Ok(Ctrl::BreakLabel(l)) if nhan == Some(l.as_str()) => break,
                        Ok(Ctrl::Normal) | Ok(Ctrl::Continue) => {}
                        Ok(Ctrl::ContinueLabel(l)) if nhan == Some(l.as_str()) => {}
                        Ok(c @ (Ctrl::BreakLabel(_) | Ctrl::ContinueLabel(_))) => {
                            ctrl = Ok(c);
                            break;
                        }
                        Err(e) => {
                            ctrl = Err(e);
                            break;
                        }
                    }
                }
                self.loop_depth -= 1;
                self.last = None;
                ctrl
            }
            HStmt::Loop { body, label, .. } => {
                let nhan = label.as_deref();
                self.loop_depth += 1;
                for _ in 0..crate::rt::fee::MAX_LOOP_ITERATIONS as usize {
                    if let Some(a) = self.charge(crate::rt::fee::FeeKind::Loop, s.span()) {
                        self.loop_depth -= 1;
                        return Err(a);
                    }
                    match self.exec_block(body) {
                        Ok(Ctrl::Break) => {
                            self.loop_depth -= 1;
                            self.last = None;
                            return Ok(Ctrl::Normal);
                        }
                        Ok(Ctrl::BreakLabel(l)) if nhan == Some(l.as_str()) => {
                            self.loop_depth -= 1;
                            self.last = None;
                            return Ok(Ctrl::Normal);
                        }
                        Ok(Ctrl::Normal) | Ok(Ctrl::Continue) => {}
                        Ok(Ctrl::ContinueLabel(l)) if nhan == Some(l.as_str()) => {}
                        Ok(c) => {
                            self.loop_depth -= 1;
                            self.last = None;
                            return Ok(c);
                        }
                        Err(e) => {
                            self.loop_depth -= 1;
                            return Err(e);
                        }
                    }
                }
                self.loop_depth -= 1;
                Err(Abort::Trap(Trap::mau(RT, "t0609", s.span(), &[])))
            }
            // **ST-844b (ADR-022 §3)**: `scope:` join con khi ra bình thường; huỷ anh em khi
            // `return`/`break`/`continue`/trap xuyên khối. Giá trị khối giữ qua `self.last`.
            HStmt::Scope { body, span, .. } => {
                self.sched.borrow_mut().scope_enter();
                let luu = self.last.take();
                let r = self.exec_block(body);
                let gia_tri = self.last.take();
                match r {
                    Ok(Ctrl::Normal) => {
                        crate::rt::scope_exit(self, *span)?;
                        self.last = gia_tri;
                        Ok(Ctrl::Normal)
                    }
                    Ok(c) => {
                        crate::rt::scope_abort_one(self, *span);
                        self.last = gia_tri;
                        Ok(c)
                    }
                    Err(e) => {
                        crate::rt::scope_abort_one(self, *span);
                        self.last = luu;
                        Err(e)
                    }
                }
            }
            HStmt::Return { value, .. } => {
                let v = match value {
                    Some(e) => self.eval(e)?,
                    None => Value::Unit,
                };
                Err(Abort::Ret(v))
            }
            HStmt::Break { label, .. } => {
                if self.loop_depth == 0 {
                    return Err(Abort::Trap(Trap::mau(RT, "t0583", s.span(), &[])));
                }
                Ok(match label {
                    None => Ctrl::Break,
                    Some(l) => Ctrl::BreakLabel(l.clone()),
                })
            }
            HStmt::Continue { label, .. } => {
                if self.loop_depth == 0 {
                    return Err(Abort::Trap(Trap::mau(RT, "t0584", s.span(), &[])));
                }
                Ok(match label {
                    None => Ctrl::Continue,
                    Some(l) => Ctrl::ContinueLabel(l.clone()),
                })
            }
            HStmt::Match { subject, arms, .. } => {
                let (min, max) = core_types::goi::do_match(
                    arms,
                    &self.sym_ty,
                    self.types,
                    &self.fn_rets,
                    &self.mret,
                );
                let subj = self.eval(subject)?;
                let Some((arm, binds)) = self.pick_arm(arms, &subj)? else {
                    return Err(Abort::Trap(Trap::mau(RT, "t0586", s.span(), &[])));
                };
                for (sym, v) in binds {
                    self.env.borrow_mut().insert(sym, v);
                }
                let r = self.exec_block(&arm.body)?;
                if let Some(v) = self.last.take() {
                    self.last = Some(core_types::goi::boc_nhanh(v, min, max));
                }
                Ok(r)
            }
            HStmt::Block { body, .. } => self.exec_block(body),
            // **0.13-1c**: đăng ký closure 0 tham số chụp snapshot env; chạy LIFO khi rời khối.
            HStmt::Defer { expr, span } => {
                let env = Rc::new(RefCell::new(self.env.borrow().clone()));
                vis_core::value::gc::track_env(&env);
                let c = Closure {
                    name: String::new(),
                    params: Vec::new(),
                    param_depths: Vec::new(),
                    body: HBody::Expr(Box::new(expr.clone())),
                    env,
                    ret_depth: 0,
                    frame_body: std::cell::OnceCell::new(),
                };
                let v = Value::Fn(Rc::new(c));
                if let Some(top) = self.defer_scopes.last_mut() {
                    top.push((v, *span));
                } else {
                    return Err(Abort::Trap(Trap::mau(RT, "t0578", *span, &[])));
                }
                Ok(Ctrl::Normal)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit_int(text: &str) -> HExpr {
        HExpr::Lit {
            lit: vis_hir::hir::Lit {
                kind: LitKind::Int,
                text: text.to_string(),
            },
            ty: vis_hir::Type::Int,
            span: Span::new(0, 0),
        }
    }

    fn var(id: u32) -> HExpr {
        HExpr::Var {
            name: format!("x{id}"),
            sym: Some(id),
            span: Span::new(0, 0),
        }
    }

    /// **ST-1622 (v0.63.0)**: đường nhanh `x += rhs` trên biến `var` đơn — int, chuỗi,
    /// thiếu ô (`t0566`) và `let` bất biến (`t0029`) phải giữ đúng ngữ nghĩa/không đổi ô.
    #[test]
    fn cong_gan_bien_don_dung_ngu_nghia() {
        let (hir, sym, ty) = (Hir::default(), Symbols::default(), TypeTable::default());
        let mut it = Interp::new(&hir, &sym, &ty);
        let sp = Span::new(0, 0);
        it.env.borrow_mut().insert(7, Value::Int(41));
        it.mutable.insert(7);
        let stmt = HStmt::Assign {
            target: var(7),
            op: AssignOp::Add,
            value: lit_int("1"),
            span: sp,
        };
        it.exec_stmt(&stmt).expect("int += chạy");
        assert!(matches!(it.env.borrow().get(&7), Some(Value::Int(42))));

        it.env.borrow_mut().insert(8, Value::Str("a".into()));
        it.mutable.insert(8);
        let ten = var(9);
        it.env.borrow_mut().insert(9, Value::Str("b".into()));
        let stmt_s = HStmt::Assign {
            target: var(8),
            op: AssignOp::Add,
            value: ten,
            span: sp,
        };
        it.exec_stmt(&stmt_s).expect("str += chạy");
        assert_eq!(it.env.borrow().get(&8).expect("ô 8").show(), "ab");

        let thieu = HStmt::Assign {
            target: var(99),
            op: AssignOp::Add,
            value: lit_int("1"),
            span: sp,
        };
        assert!(it.exec_stmt(&thieu).is_err(), "thiếu ô phải trap t0566");

        it.mutable.remove(&7);
        let batbien = HStmt::Assign {
            target: var(7),
            op: AssignOp::Add,
            value: lit_int("1"),
            span: sp,
        };
        assert!(it.exec_stmt(&batbien).is_err(), "let không được ghi");
        assert!(matches!(it.env.borrow().get(&7), Some(Value::Int(42))));
    }
}
