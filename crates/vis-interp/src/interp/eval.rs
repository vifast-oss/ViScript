// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a (VD-285)** — đánh giá biểu thức (`eval_cond`/`eval`), tách khỏi `interp.rs`.
//! Chuyển **nguyên văn**, không đổi ngữ nghĩa.

use super::*;
use crate::builtin::Host;
impl<'a> Interp<'a> {
    /// **ST-314a (hậu-kiểm 2026-11-26)** — giá trị một `const` cấp tệp, **lazy + memo**:
    /// đánh giá phụ thuộc trước, chèn vào `env`, và bắt **chu trình** (`const A = B`, `const B = A`)
    /// bằng `const_dang` thay vì để interp chạy vào trạng thái không tất định.
    pub(crate) fn gia_tri_const(&mut self, sym: u32, span: Span) -> R<Value> {
        if let Some(v) = self.env.borrow().get(&sym).cloned() {
            return Ok(v);
        }
        if !self.const_dang.insert(sym) {
            let ten = self.symbols.name_of(sym).unwrap_or("<const>").to_string();
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0596",
                span,
                std::slice::from_ref(&(ten).to_string()),
            )));
        }
        let Some(h) = self.consts.get(&sym).copied() else {
            self.const_dang.remove(&sym);
            return Err(Abort::Trap(Trap::mau(RT, "t0597", span, &[])));
        };
        let kq = self.eval(&h.value);
        self.const_dang.remove(&sym);
        // **ST-812**: cùng biên nâng `Option` 1 lớp như `let` (tyck đã cho qua bằng luật
        // dùng chung); giá trị **memo** là bản đã lift nên dùng lại không bọc thêm.
        let v = match kq {
            Ok(v) if h.ty.is_opt() => opt_lift_maybe(v, opt_depth_ty(&h.ty)),
            other => other?,
        };
        self.env.borrow_mut().insert(sym, v.clone());
        Ok(v)
    }

    pub(crate) fn eval_cond(&mut self, c: &HCond) -> R<bool> {
        match c {
            HCond::Expr(e) => {
                let v = self.eval(e)?;
                v.truthy(e.span())
            }
            HCond::Let { pat, value, .. } => {
                let v = self.eval(value)?;
                // **VD-241 §3 (A0, 2026-11-19)** — `if let Some(x) = o:`/`if let Ok(x) = r:` khớp
                // theo cấu trúc giá trị thật; KHÔNG bọc ngầm giá trị trần. Giá trị không khớp
                // pattern ⇒ không vào nhánh (và không bọc/bóc phụ).
                let snapshot = self.env.borrow().clone();
                if !self.bind_pat_bool(pat, &v) {
                    *self.env.borrow_mut() = snapshot;
                    return Ok(false);
                }
                Ok(true)
            }
        }
    }

    // ---------------------------------------------------------------------
    // Biểu thức
    // ---------------------------------------------------------------------

    /// **ST-317a F2** — bookkeeping đầu **mỗi nút biểu thức** (`steps`, `worker_tick`,
    /// `E_EXPR` trừ call/spawn/await). Tách ra để fast-path `r = r with …` (trong `stmt.rs`)
    /// dùng **đúng cùng** prologue với [`Self::eval`] — trước F2 fast-path bỏ qua prologue nên
    /// interp rẻ hơn VM 1 đơn vị mỗi vòng (P1 audit `cd7325b6`).
    pub(crate) fn vao_expr(&mut self, e: &HExpr) -> Option<Abort> {
        self.steps += 1;
        // **ST-1580 (v0.49.0)**: `worker_tick` chỉ làm việc mỗi 1.024 bước; kiểm bit ở đây
        // để tránh gọi wrapper mỗi nút biểu thức (giữ đúng mốc bước và trap huỷ).
        if self.steps & 1023 == 0 {
            if let Some(a) = self.worker_tick(e.span()) {
                return Some(a);
            }
        }
        // ST-276: E_EXPR cho nút nguồn; call/spawn/await có sự kiện riêng.
        if !matches!(
            e,
            HExpr::Call { .. } | HExpr::Spawn { .. } | HExpr::Await { .. }
        ) {
            return self.charge(crate::rt::fee::FeeKind::Expr, e.span());
        }
        None
    }

    pub(crate) fn eval(&mut self, e: &HExpr) -> R<Value> {
        // **ST-811 (K3)**: cờ `push` chỉ dành cho **nút gốc** của `HStmt::Expr`; `take` ở đây
        // khiến mọi `eval` lồng (đối số, nhánh `if`, phần tử list…) thấy `None`.
        let push_cau_lenh = self.push_cau_lenh.take();
        if let Some(a) = self.vao_expr(e) {
            return Err(a);
        }
        match e {
            HExpr::Lit { lit, span, .. } => {
                lit_value(lit).map_err(|m| Abort::Trap(Trap::new(RT, m, *span)))
            }
            HExpr::Var { name, sym, span } => match sym {
                Some(id) => {
                    if let Some(v) = self.env.borrow().get(id).cloned() {
                        return Ok(v);
                    }
                    // **ST-314a**: `const` chưa nạp ⇒ nạp lazy (xử lý tham chiếu phía trước).
                    if self.consts.contains_key(id) {
                        return self.gia_tri_const(*id, *span);
                    }
                    if let Some(f) = self.fns.get(id) {
                        let env = self.env_module.clone();
                        vis_core::value::gc::track_env(&env);
                        return Ok(Value::Fn(Rc::new(Closure {
                            name: f.name.clone(),
                            params: f.params.iter().map(|p| p.sym).collect(),
                            param_depths: f.params.iter().map(|p| opt_depth_ty(&p.ty)).collect(),
                            body: HBody::Stmts(f.body.clone()),
                            // **ST-319e (#210)**: giá trị hàm tên mang **env module**, không phải
                            // env caller — `let h = tang` trong closure rồi `h()` vẫn đọc/ghi
                            // global cấp tệp.
                            env,
                            ret_depth: opt_depth_ty(&f.ret),
                            frame_body: std::cell::OnceCell::new(),
                        })));
                    }
                    // `enum`/`type` khai trong tệp: thẻ kiểu để `E.A` / `User(...)` chạy được.
                    if let Some((n, is_enum)) = self.tags.get(id).cloned() {
                        return Ok(if is_enum {
                            Value::enum_val(n, Name::new(""), Vec::new())
                        } else {
                            Value::record(n, Vec::new())
                        });
                    }
                    // `print`/`len`/`str`/`Ok`/... **có** `sym` (ST-11 khai 8 tên dựng sẵn) ⇒ tra tên.
                    if self.symbols.kind_of(*id) == Some(vis_hir::SymKind::Builtin) {
                        let n = self.symbols.name_of(*id).unwrap_or_default();
                        // **R2a (VD-178)**: `None` là **biến thể** của `Option`, không phải hàm.
                        if n == "None" {
                            return Ok(Value::none());
                        }
                        if let Some(b) = builtin_name(n) {
                            return Ok(Value::Builtin(b));
                        }
                    }
                    Err(Abort::Trap(
                        Trap::new(RT, format!("tên `{name}` chưa có giá trị lúc chạy"), *span)
                            .dich(vis_diag::MsgId::NameNotExist, [name.clone()]),
                    ))
                }
                None => match builtin_name(name) {
                    // **R2a (VD-178)**: `None` là **biến thể** của `Option`, không phải hàm.
                    Some("None") => Ok(Value::none()),
                    Some(b) => Ok(Value::Builtin(b)),
                    None => Err(Abort::Trap(
                        Trap::new(RT, format!("tên `{name}` chưa hỗ trợ ở VS0"), *span)
                            .dich(vis_diag::MsgId::UnsupportedBuiltin, [name.to_string()]),
                    )),
                },
            },
            HExpr::Bin { op, lhs, rhs, span } => match op {
                BinOp::Coalesce => {
                    let l = self.eval(lhs)?;
                    if l.is_some() {
                        Ok(l.into_some().expect("vừa kiểm is_some"))
                    } else if l.is_none() {
                        self.eval(rhs)
                    } else {
                        // Không phải `Option` — `??` chỉ trên `T?`; giữ nguyên hành vi cũ (giá trị thô).
                        Ok(l)
                    }
                }
                BinOp::And => {
                    let l = self.eval(lhs)?;
                    if l.truthy(lhs.span())? {
                        let r = self.eval(rhs)?;
                        Ok(Value::Bool(r.truthy(rhs.span())?))
                    } else {
                        Ok(Value::Bool(false))
                    }
                }
                BinOp::Or => {
                    let l = self.eval(lhs)?;
                    if l.truthy(lhs.span())? {
                        Ok(Value::Bool(true))
                    } else {
                        let r = self.eval(rhs)?;
                        Ok(Value::Bool(r.truthy(rhs.span())?))
                    }
                }
                BinOp::Pipe => {
                    let l = self.eval(lhs)?;
                    let f = self.eval(rhs)?;
                    self.call_value(f, vec![l], Vec::new(), *span)
                }
                _ => {
                    let l = self.eval(lhs)?;
                    let r = self.eval(rhs)?;
                    // **ST-1589 (v0.52.0)**: đường nhanh `int op int` cho `+`/`-`/`*` (tràn/rơi
                    // kiểu về `builtin::bin` giữ nguyên trap); tránh gọi `arith` kiểm percent/size.
                    if let (Value::Int(a), Value::Int(b)) = (&l, &r) {
                        match op {
                            BinOp::Add => {
                                if let Some(v) = a.checked_add(*b) {
                                    return Ok(Value::Int(v));
                                }
                            }
                            BinOp::Sub => {
                                if let Some(v) = a.checked_sub(*b) {
                                    return Ok(Value::Int(v));
                                }
                            }
                            BinOp::Mul => {
                                if let Some(v) = a.checked_mul(*b) {
                                    return Ok(Value::Int(v));
                                }
                            }
                            // **ST-1610 (v0.59.0)**: đường nhanh so sánh `int op int`
                            // (vòng `while i < N`, điều kiện nóng); giữ nguyên ngữ nghĩa Bool.
                            BinOp::Eq => return Ok(Value::Bool(a == b)),
                            BinOp::Ne => return Ok(Value::Bool(a != b)),
                            BinOp::Lt => return Ok(Value::Bool(a < b)),
                            BinOp::Le => return Ok(Value::Bool(a <= b)),
                            BinOp::Gt => return Ok(Value::Bool(a > b)),
                            BinOp::Ge => return Ok(Value::Bool(a >= b)),
                            // **ST-1610 (v0.59.0)**: `%` với số bị chia ≥ 0, số chia > 0
                            // khớp `rem_euclid` (dư cùng dấu số chia); âm/0 rơi về `bin` giữ trap.
                            BinOp::Rem if *a >= 0 && *b > 0 => {
                                if let Some(r) = a.checked_rem(*b) {
                                    return Ok(Value::Int(r));
                                }
                            }
                            _ => {}
                        }
                    }
                    crate::builtin::bin(*op, l, r, *span)
                }
            },
            HExpr::Un { op, expr, span } => {
                let v = self.eval(expr)?;
                crate::builtin::un(*op, v, *span)
            }
            HExpr::Call {
                callee,
                args,
                named,
                span,
            } => {
                // ST-276: call charge trước đối số (f(g(1)) ⇒ E_CALL(f), E_CALL(g), E_EXPR(1)).
                let host = match &**callee {
                    HExpr::Field { .. } => true, // method trên giá trị = host
                    HExpr::Var { name, sym, .. } => {
                        sym.and_then(|id| self.fns.get(&id)).is_none()
                            && builtin_name(name).is_some()
                    }
                    _ => false,
                };
                let kind = if host {
                    crate::rt::fee::FeeKind::Builtin
                } else {
                    crate::rt::fee::FeeKind::Call
                };
                if let Some(a) = self.charge(kind, *span) {
                    return Err(a);
                }
                self.eval_call(callee, args, named, *span, push_cau_lenh)
            }
            HExpr::Field {
                base,
                name,
                optional,
                span,
                ..
            } => self.eval_field(base, name, *optional, *span),
            HExpr::Index { base, index, span } => {
                let b = self.eval(base)?;
                let i = self.eval(index)?;
                // **ST-1580 (v0.49.0)**: đường nhanh `list[int]`/`bytes[int]`/`map[k]` trong biên
                // (không qua `runtime::value_ops::chi_so`); sai kiểu/âm/ngoài biên rơi về đường chuẩn
                // để giữ nguyên mã/thông điệp trap.
                match (&b, &i) {
                    (Value::List(xs), Value::Int(n)) if *n >= 0 => {
                        if let Some(v) = xs.get(*n as usize) {
                            return Ok(v.clone());
                        }
                    }
                    (Value::Bytes(bs), Value::Int(n)) if *n >= 0 => {
                        if let Some(v) = bs.get(*n as usize) {
                            return Ok(Value::Int(*v as i64));
                        }
                    }
                    (Value::Map(kv), k) => {
                        if let Some(v) = kv.get(k) {
                            return Ok(v.clone());
                        }
                    }
                    _ => {}
                }
                self.index_of(b, i, *span)
            }
            HExpr::List { items, .. } => {
                let mut vs = Vec::with_capacity(items.len());
                for it in items {
                    vs.push(self.eval(it)?);
                }
                Ok(Value::list(vs))
            }
            HExpr::Set { items, .. } => {
                let mut vs = Vec::with_capacity(items.len());
                for it in items {
                    vs.push(self.eval(it)?);
                }
                Ok(Value::set(vs))
            }
            HExpr::Map { entries, .. } => {
                // **ST-239 (VD-242 §3.4, ca 170)**: runtime last-wins — mỗi khoá một entry,
                // giữ giá trị cuối và vị trí chèn đầu. Khoá trùng **tĩnh** đã bị checker chặn.
                // **ST-315b**: gộp last-wins **một nguồn** ở `VisMap::from_pairs` (bỏ quét O(N²)).
                let mut kv: Vec<(Value, Value)> = Vec::with_capacity(entries.len());
                for (k, v) in entries {
                    kv.push((self.eval(k)?, self.eval(v)?));
                }
                Ok(Value::map(kv))
            }
            HExpr::Record { fields, ty, span } => {
                let (name, rec_id) = self.ten_va_id_bang(*span, ty);
                let mut out = Vec::with_capacity(fields.len());
                for (n, v) in fields {
                    let vv = self.eval(v)?;
                    // **VD-258**: trường `T?` nhận plain — nâng ở biên dựng bản ghi.
                    out.push((n.clone(), self.lift_truong_ban_ghi(rec_id, n, vv)));
                    let _ = span;
                }
                Ok(Value::record(name, out))
            }
            HExpr::EnumLit {
                enum_id,
                path,
                variant,
                args,
                ty,
                span,
                ..
            } => {
                let mut vs = Vec::with_capacity(args.len());
                for (i, a) in args.iter().enumerate() {
                    let vv = self.eval(a)?;
                    // **VD-258**: đối số biến thể `T?` nhận plain — nâng ở biên dựng enum.
                    vs.push(self.lift_doi_so_bien_the(*enum_id, variant, i, vv));
                }
                // **VD-267**: `EnumLit` nóng — nhớ tên theo **vị trí nguồn** (span), xác minh
                // nội dung rồi chỉ clone `Name`; không tra bảng tên mỗi vòng. Giữ **đúng**
                // fallback cũ: tên kiểu rỗng/không có ⇒ `type_name` rồi `path.first()`.
                if let vis_hir::Type::Enum(id) = ty {
                    if let Some(e) = self.types.enum_def(*id) {
                        if !e.name.is_empty() {
                            let ten_rt = self.ten_noi_bo.enum_(id.0, &e.name);
                            let key = (span.file, span.start, span.end);
                            let hit = self.enum_tags.borrow().get(&key).cloned();
                            if let Some((n, v)) = hit {
                                // Hai `EnumLit` khác nhau lỡ trùng span ⇒ xác minh nội dung.
                                if n.as_str() == ten_rt && v.as_str() == variant.as_str() {
                                    return Ok(Value::enum_val(n, v, vs));
                                }
                            }
                            let ten = Name::new(&ten_rt);
                            let bien_the = Name::new(variant);
                            self.enum_tags
                                .borrow_mut()
                                .insert(key, (ten.clone(), bien_the.clone()));
                            return Ok(Value::enum_val(ten, bien_the, vs));
                        }
                    }
                }
                let name = self.type_name(ty);
                let name = if name.is_empty() {
                    Name::new(path.first().map(String::as_str).unwrap_or(""))
                } else {
                    Name::new(&name)
                };
                let _ = span;
                Ok(Value::enum_val(name, Name::new(variant), vs))
            }
            HExpr::Opt { value, .. } => match value {
                None => Ok(Value::none()),
                Some(v) => {
                    let inner = self.eval(v)?;
                    Ok(Value::some(inner))
                }
            },
            HExpr::Try { expr, .. } if self.fn_depth == 0 => {
                // ST-13b (mục 8): `?` ngoài hàm là lỗi (§4.4) — trước đây bị nuốt thành `return`.
                Err(Abort::Trap(Trap::mau(RT, "t0598", e.span(), &[])))
            }
            // **R8 (VD-178)**: `xs[i]?` — chỉ số **có kiểm tra** ⇒ `T?` (không panic).
            HExpr::Try { expr, .. } if matches!(&**expr, HExpr::Index { .. }) => {
                let HExpr::Index { base, index, .. } = &**expr else {
                    unreachable!()
                };
                let b = self.eval(base)?;
                let i = self.eval(index)?;
                Ok(match (&b, &i) {
                    (Value::List(xs), Value::Int(n)) if *n >= 0 => {
                        Value::opt(xs.get(*n as usize).cloned())
                    }
                    (Value::Bytes(bs), Value::Int(n)) if *n >= 0 => {
                        Value::opt(bs.get(*n as usize).map(|x| Value::Int(*x as i64)))
                    }
                    (Value::Map(kv), k) => Value::opt(kv.get(k).cloned()),
                    _ => Value::none(),
                })
            }
            HExpr::Try { expr, .. } => match self.eval(expr)? {
                // **VD-204 (1)**: `Option`/`Result` thật — `?` bóc `Some(v)`/`Ok(v)`, đẩy `None`/`Err(e)`
                // về làm giá trị trả sớm; `?` trên kiểu khác ⇒ lỗi như cũ.
                Value::Enum(e)
                    if e.enum_name == "Option" && e.variant == "Some" && e.args.len() == 1 =>
                {
                    Ok(e.args.get(0).expect("Some luôn có một đối số").clone())
                }
                Value::Enum(e) if e.enum_name == "Option" && e.variant == "None" => {
                    Err(Abort::Ret(Value::Enum(e)))
                }
                Value::Enum(e)
                    if e.enum_name == "Result" && e.variant == "Ok" && e.args.len() == 1 =>
                {
                    Ok(e.args.get(0).expect("Ok luôn có một đối số").clone())
                }
                Value::Enum(e)
                    if e.enum_name == "Result" && e.variant == "Err" && e.args.len() == 1 =>
                {
                    Err(Abort::Ret(Value::Enum(e)))
                }
                other => Err(Abort::Trap(Trap::mau(
                    RT,
                    "t0585",
                    e.span(),
                    std::slice::from_ref(&(other.show()).to_string()),
                ))),
            },
            HExpr::With { base, fields, span } => {
                let b = self.eval(base)?;
                // **VD-263**: ưu tiên `RecId` instantiation từ kiểu tĩnh của gốc (annot).
                let rec_id_tinh = self.rec_id_tinh(base, &b);
                match b {
                    Value::Record(rc) => {
                        let (name, mut cur) = Value::Record(rc)
                            .into_record()
                            .expect("vừa khớp Value::Record");
                        // **VD-258**: `with` nâng trường `T?` như biên dựng bản ghi.
                        let rec_id = rec_id_tinh
                            .or_else(|| self.ten_noi_bo.rec_id(&name).map(vis_hir::RecId))
                            .or_else(|| self.types.rec_by_name(&name));
                        for (n, v) in fields {
                            let nv = self.eval(v)?;
                            let nv = self.lift_truong_ban_ghi(rec_id, n, nv);
                            match cur.iter_mut().find(|(f, _)| f == n) {
                                Some(slot) => slot.1 = nv,
                                None => {
                                    return Err(Abort::Trap(
                                        Trap::new(
                                            RT,
                                            format!("bản ghi không có trường `{n}`"),
                                            *span,
                                        )
                                        .dich(vis_diag::MsgId::NoField, [n.clone(), name.clone()]),
                                    ))
                                }
                            }
                        }
                        Ok(Value::record(name, cur))
                    }
                    other => Err(Abort::Trap(
                        Trap::new(
                            RT,
                            format!("`with` cần bản ghi, được `{}`", other.show()),
                            *span,
                        )
                        .dich(vis_diag::MsgId::WithOnNonRecord, [other.show()]),
                    )),
                }
            }
            HExpr::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => self.eval_if(cond, then, elifs, else_),
            HExpr::Match {
                subject,
                arms,
                span,
                ..
            } => self.eval_match(subject, arms, *span),
            HExpr::Lambda {
                params, body, ret, ..
            } => {
                let env = Rc::new(std::cell::RefCell::new(self.env.borrow().clone()));
                vis_core::value::gc::track_env(&env);
                Ok(Value::Fn(Rc::new(Closure {
                    name: String::new(),
                    params: params.iter().map(|p| p.sym).collect(),
                    param_depths: params.iter().map(|p| opt_depth_ty(&p.ty)).collect(),
                    body: body.clone(),
                    ret_depth: opt_depth_ty(ret),
                    // ST-15b (mục 2): **chụp snapshot** môi trường tại điểm tạo closure — interp dùng
                    // một env phẳng và khôi phục tham số khi hàm trả về, nên nếu giữ `Rc` chung thì
                    // closure thoát khỏi hàm sẽ mất biến đã bắt. Chọn snapshot (ghi JOURNAL): biến
                    // `var` cập nhật **sau** khi tạo closure thì closure vẫn thấy giá trị lúc tạo.
                    env,
                    frame_body: std::cell::OnceCell::new(),
                })))
            }
            HExpr::Tuple { items, .. } => {
                // **VD-258**: `()` là `unit` duy nhất — empty tuple không được là `Value::list([])`
                // (trước đây `()` in `[]`, khác `return` trần in `()`).
                if items.is_empty() {
                    return Ok(Value::Unit);
                }
                let mut vs = Vec::with_capacity(items.len());
                for it in items {
                    vs.push(self.eval(it)?);
                }
                Ok(Value::list(vs))
            }
            // **ST-61 (VD-96)**: `chan[T](n)` ⇒ `$kenh(n)` (một hiện thực ở `builtin`, dùng chung
            // cho cả interp lẫn VM).
            HExpr::ChanNew { cap, span, .. } => {
                let c = self.eval(cap)?;
                crate::builtin::call(self, "$kenh", vec![c], *span)
            }
            // **ST-1369 (ADR-035 hướng A)**: `ref(expr)` tạo ô nhớ heap thật qua `$ref_new`
            // (cùng một hiện thực với VM/frame; bỏ hẳn identity cũ ST-56).
            HExpr::Ref { expr, span } => {
                let v = self.eval(expr)?;
                crate::builtin::call(self, "$ref_new", vec![v], *span)
            }
            // **ST-60 (VD-90)**: `await t` chạy tác vụ **tới hoàn tất** (hoặc trả cache).
            HExpr::Await { expr, span } => {
                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Await, *span) {
                    return Err(a);
                }
                let v = self.eval(expr)?;
                match v {
                    Value::Task(t) => crate::rt::await_task(self, &t, *span),
                    _ => Err(Abort::Trap(Trap::mau(RT, "t0529", *span, &[]))),
                }
            }
            // **ST-60**: `spawn f(args)` = tạo tác vụ + đưa vào hàng đợi FIFO.
            HExpr::Spawn {
                callee,
                args,
                named,
                span,
            } => {
                // **ST-276**: $spawn nội bộ chỉ mang E_SPAWN, không cộng E_BUILTIN.
                if let Some(a) = self.charge(crate::rt::fee::FeeKind::Spawn, *span) {
                    return Err(a);
                }
                // **ST-845b (ADR-023 §5)**: `spawn obj.m(args)` — receiver + method động.
                if let HExpr::Field {
                    base,
                    name,
                    optional: false,
                    ..
                } = &**callee
                {
                    if !named.is_empty() {
                        return Err(Abort::Trap(Trap::mau(RT, "t0580", *span, &[])));
                    }
                    let recv = self.eval(base)?;
                    let mut pos = Vec::with_capacity(args.len());
                    for a in args {
                        pos.push(self.eval(a)?);
                    }
                    return self.spawn_dyn_method(recv, name, pos, *span);
                }
                let f_opt = match &**callee {
                    HExpr::Var { sym: Some(id), .. } => self.fns.get(id).copied(),
                    _ => None,
                };
                // **ST-844c (ADR-022 §4)**: callee không phải hàm cấp tệp ⇒ closure/giá trị hàm.
                let Some(f) = f_opt else {
                    // **ST-844c2**: đối số `--tên` cho closure/lambda inline — xếp theo tham số
                    // khai báo (cùng luật hàm thường) trước khi tạo task.
                    let perm = if named.is_empty() {
                        None
                    } else {
                        let ps: Option<Vec<vis_hir::HParam>> = match &**callee {
                            HExpr::Lambda { params, .. } => Some(params.clone()),
                            HExpr::Var { sym: Some(id), .. } => self.lam_params.get(id).cloned(),
                            _ => None,
                        };
                        let Some(ps) = ps else {
                            return Err(Abort::Trap(Trap::mau(RT, "t0576", *span, &[])));
                        };
                        Some(
                            vis_hir::lambda_params::xep_nguon(&ps, args, named)
                                .map_err(|msg| Abort::Trap(Trap::new(RT, msg, *span)))?,
                        )
                    };
                    let callee_v = self.eval(callee)?;
                    // **ST-844c3**: đánh giá theo thứ tự nguồn rồi hoán vị theo tham số.
                    let mut src = Vec::with_capacity(args.len() + named.len());
                    for a in args {
                        src.push(self.eval(a)?);
                    }
                    for (_, a) in named {
                        src.push(self.eval(a)?);
                    }
                    let mut all = Vec::with_capacity(args.len() + 1);
                    all.push(callee_v);
                    match &perm {
                        Some(perm) => {
                            for idx in perm {
                                all.push(src[*idx].clone());
                            }
                        }
                        None => all.extend(src),
                    }
                    return crate::builtin::call(self, "$spawnfn", all, *span);
                };
                let mut pos = Vec::with_capacity(args.len());
                for a in args {
                    pos.push(self.eval(a)?);
                }
                let mut nm = Vec::with_capacity(named.len());
                for (n, a) in named {
                    nm.push((n.clone(), self.eval(a)?));
                }
                let pos = crate::interp::goi::gop_tham_so(&f.params, pos, nm);
                // P1/P2: `Off` giữ nguyên đường cũ; `Local` chạy caller; `Parallel` đẩy pool.
                let mode = self.sched.borrow().exec.mode;
                match mode {
                    crate::rt::exec::WorkerMode::Off => {
                        let t = self
                            .sched
                            .get_mut()
                            .spawn(f.sym, pos, f.name.clone(), *span);
                        Ok(Value::Task(t))
                    }
                    crate::rt::exec::WorkerMode::Local => {
                        crate::rt::exec::spawn_local(self, f.sym, pos, f.name.clone(), *span)
                    }
                    crate::rt::exec::WorkerMode::Parallel(_) => {
                        crate::rt::exec::spawn_parallel(self, f.sym, pos, f.name.clone(), *span)
                    }
                }
            }
            // ST-14: chuỗi nội suy — đánh giá từng mảnh rồi ghép (không parse lại lúc chạy).
            HExpr::Interp { parts, .. } => {
                // **ST-1607 (v0.58.0)**: cấp phát sẵn theo literal + ước lượng mỗi nút nội suy
                // (6 byte) để giảm realloc trong chuỗi nội suy nóng; ngữ nghĩa giữ nguyên.
                let mut out = String::with_capacity(
                    parts
                        .iter()
                        .map(|p| match p {
                            vis_hir::InterpPart::Str(t) => t.len() + 1,
                            _ => 6,
                        })
                        .sum(),
                );
                for p in parts {
                    match p {
                        vis_hir::InterpPart::Str(t) => out.push_str(t),
                        vis_hir::InterpPart::Expr(e) => {
                            let v = self.eval(e)?;
                            v.show_into(&mut out);
                        }
                        // **R6c (VD-178)**: `{expr:spec}` — định dạng lúc chạy.
                        vis_hir::InterpPart::ExprSpec { expr, spec } => {
                            let v = self.eval(expr)?;
                            out.push_str(&dinh_dang(&v, spec, expr.span())?);
                        }
                    }
                }
                Ok(Value::Str(out))
            }
            HExpr::CmdBlock { span, .. } => Err(Abort::Trap(Trap::mau(RT, "t0577", *span, &[]))),
            HExpr::Error { span } => Err(Abort::Trap(Trap::mau(RT, "t0599", *span, &[]))),
        }
    }
}
