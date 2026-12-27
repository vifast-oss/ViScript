// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-285 (VD-272)** — nhánh **gọi hàm/closure** của interp: `eval_call`, `eval_args`,
//! `call_value`, `call_closure`/`call_closure_trong`, `call_hfn`/`call_hfn_trong` — tách
//! nguyên văn khỏi `interp/goi.rs` (R0 refactor, 0 đổi hành vi).
//!
//! Mô-đun con của `interp::goi` nên vẫn thấy `Interp`/`Closure`/`Args`/`Abort` và các helper
//! private của cha; API `pub(crate)` giữ nguyên.

use super::*;

impl<'a> Interp<'a> {
    /// **ST-1634 (v0.67.0)**: đường nhanh `is_empty()` không đối số (str/list/map/set), tách
    /// khỏi `eval_call` để tránh phình mã đường nóng `.len()`.
    #[inline(never)]
    fn is_empty_nhanh(&self, recv: &Value) -> Option<bool> {
        match recv {
            Value::Str(s) => Some(s.is_empty()),
            Value::List(xs) => Some(xs.is_empty()),
            Value::Map(m) => Some(m.is_empty()),
            Value::Set(st) => Some(st.is_empty()),
            _ => None,
        }
    }

    /// **ST-1640 (v0.69.0)**: gộp đường nhanh `set.has(k)` và `set.union/intersect/diff`
    /// một đối số vào một helper `#[inline(never)]` để giảm nhánh/mã trong `eval_call`;
    /// đối số không phải `Set` (với 3 phép tập hợp) trả `None` để đường chuẩn giữ trap.
    #[inline(never)]
    fn set_nhanh(&mut self, recv: &Value, name: &str, arg: &HExpr) -> R<Option<Value>> {
        let k = self.eval(arg)?;
        let Value::Set(s) = recv else {
            return Ok(None);
        };
        if name == "has" {
            return Ok(Some(Value::Bool(s.contains(&k))));
        }
        let Value::Set(other) = &k else {
            return Ok(None);
        };
        let out = match name {
            "union" => s.union_voi(other),
            "intersect" => s.loc_giu(other, true),
            _ => s.loc_giu(other, false),
        };
        Ok(Some(Value::Set(std::rc::Rc::new(out))))
    }

    /// **ST-1655 (v0.74.0), ST-1658 (v0.75.0)**: đường nhanh `str.contains`/`starts_with`/
    /// `ends_with` một đối số — eval receiver trước (đã ở `eval_call`), eval `sub` đúng một
    /// lần, trả `Bool`; đối số không phải `str` rơi `builtin::method` với giá trị đã eval để
    /// giữ nguyên thông điệp trap. `starts_with`/`ends_with` trước đây đi R5c `format!` 2 lần
    /// mỗi lời gọi (`"str.starts_with"`), nên fast path này cắt cả hai cấp phát.
    #[inline(never)]
    fn str_contains_nhanh(&mut self, recv: Value, name: &str, arg: &HExpr, span: Span) -> R<Value> {
        let sub = self.eval(arg)?;
        match (&recv, sub) {
            (Value::Str(s), Value::Str(sub)) => Ok(Value::Bool(match name {
                "contains" => s.contains(sub.as_str()),
                "starts_with" => s.starts_with(sub.as_str()),
                _ => s.ends_with(sub.as_str()),
            })),
            (_, sub) => crate::builtin::method(self, recv, name, vec![sub], span),
        }
    }

    /// **ST-1661/ST-1664 (v0.76.0/v0.77.0)**: đường nhanh họ vị từ `str` không đối số
    /// (`is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`,
    /// `is_ascii_whitespace`, `is_alphabetic`, `is_blank`) — bỏ R5c `format!` hai lần +
    /// `Vec` args + dispatch mỗi lời gọi; giữ đúng hợp đồng stdlib (`is_ascii`/`is_blank`
    /// rỗng ⇒ true; `is_ascii_*` còn lại rỗng ⇒ false; `is_alphabetic` theo Unicode).
    #[inline(never)]
    fn str_pred_nhanh(&self, recv: &Value, name: &str) -> Option<bool> {
        let Value::Str(s) = recv else {
            return None;
        };
        let b = match name {
            "is_ascii" => s.is_ascii(),
            "is_ascii_digit" => !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()),
            "is_ascii_alphabetic" => !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic()),
            "is_ascii_alphanumeric" => {
                !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric())
            }
            "is_ascii_whitespace" => !s.is_empty() && s.chars().all(|c| c.is_ascii_whitespace()),
            "is_alphabetic" => !s.is_empty() && s.chars().all(|c| c.is_alphabetic()),
            "is_blank" => s.chars().all(|c| c.is_whitespace()),
            _ => return None,
        };
        Some(b)
    }

    /// **ST-1649 (v0.72.0)**: đường nhanh `set.add(v)`/`set.remove(v)` một đối số — tách
    /// `#[inline(never)]` khỏi `eval_call`; mirror VM (`Rc::make_mut`), giữ tách ô đích
    /// `s = s.add(v)`/`s = s.remove(v)` như đường chuẩn để sửa tại chỗ, không dựng `Vec` args.
    #[inline(never)]
    fn set_add_remove_nhanh(
        &mut self,
        base: &HExpr,
        recv: Value,
        name: &str,
        arg: &HExpr,
        gan: Option<u32>,
    ) -> R<Value> {
        let arg = self.eval(arg)?;
        if let (Some(id), HExpr::Var { sym: Some(bid), .. }) = (gan, base) {
            if *bid == id {
                self.tach_o(id, &recv);
            }
        }
        let Value::Set(mut rc) = recv else {
            unreachable!("chỗ gọi đã kiểm receiver Set");
        };
        if name == "add" {
            std::rc::Rc::make_mut(&mut rc).insert(arg);
        } else {
            std::rc::Rc::make_mut(&mut rc).remove(&arg);
        }
        Ok(Value::Set(rc))
    }

    /// **ST-1628 (v0.65.0)**: đường nhanh `map.get(k)`/`map.has(k)` một đối số, tách khỏi
    /// `eval_call` để tránh phình mã đường nóng `.len()`.
    #[inline(never)]
    fn map_get_has_nhanh(&mut self, recv: &Value, name: &str, arg: &HExpr) -> R<Option<Value>> {
        let k = self.eval(arg)?;
        let Value::Map(kv) = recv else {
            return Ok(None);
        };
        Ok(Some(if name == "get" {
            Value::opt(kv.get(&k).cloned())
        } else {
            Value::Bool(kv.contains_key(&k))
        }))
    }

    pub(crate) fn eval_call(
        &mut self,
        callee: &HExpr,
        args: &[HExpr],
        named: &[(String, HExpr)],
        span: Span,
        push_cau_lenh: Option<u32>,
    ) -> R<Value> {
        // **Sóng 163 (VD-561)** — tiêu thụ cờ "ô đích" ngay đầu lời gọi: lời gọi lồng trong
        // `k`/`v` thấy `None`, nên chỉ lời gọi ngoài cùng của `m = <call>` được tách ô.
        let gan = self.gan_tai_cho.take();
        // **VD-269**: `recv?.m(…)` — base `Option`, đoản mạch `None` (không đánh giá đối số).
        if let HExpr::Field {
            base,
            name,
            optional: true,
            ..
        } = callee
        {
            return self.goi_tuy_chon(base, name, args, named, span);
        }
        // 1) Phương thức: `xs.push(1)`, `s.upper()` — **mọi** `recv` đi cùng một hiện thực
        // `builtin::method`, đúng như opcode `CallMethod` của VM. Ca `recv` không phải
        // list/str/map/chan (vd `str.join` thiếu `use std/str`) vì thế cũng trả **cùng mã +
        // cùng thông điệp** `không có phương thức` ở hai engine (trước đây interp rơi vào
        // đường truy cập trường ⇒ `không có trường`, lệch thông điệp với VM).
        if let HExpr::Field {
            base,
            name,
            optional: false,
            ..
        } = callee
        {
            // **ST-316a**: `xs.push(v)` trên `var` — lấy hẳn giá trị ra khỏi ô để `push` nối
            // **tại chỗ** (không `Rc::make_mut` chép cả list); kết quả được ghi lại bên dưới.
            // **ST-811 (K3)**: chỉ khi lời gọi **đứng độc lập** ở `HStmt::Expr` (`push_cau_lenh`).
            let recv = match (&**base, name.as_str()) {
                (HExpr::Var { sym: Some(id), .. }, "push")
                    if self.mutable.contains(id) && push_cau_lenh == Some(*id) =>
                {
                    self.lay_o(*id, span)?
                }
                _ => self.eval(base)?,
            };
            // **ST-1625 (v0.64.0)**: đường nhanh `recv.len()` không đối số trên giá trị
            // dựng sẵn (str/bytes/list/map/set) — bỏ dispatch `builtin::method` + `Vec` đối số;
            // giữ nguyên ngữ nghĩa `str.len` đếm Unicode scalar, kiểu khác/đối số khác rơi đường cũ.
            if name == "len" && args.is_empty() && named.is_empty() {
                let n = match &recv {
                    // **ST-1631 (v0.66.0)**: ASCII ⇒ số byte = số scalar (không duyệt
                    // `chars()`), ngoài ASCII mới đếm scalar — đồng bộ fast path VM.
                    Value::Str(s) => Some(if s.is_ascii() {
                        s.len()
                    } else {
                        s.chars().count()
                    }),
                    Value::Bytes(bs) => Some(bs.len()),
                    Value::List(xs) => Some(xs.len()),
                    Value::Map(kv) => Some(kv.len()),
                    Value::Set(st) => Some(st.len()),
                    _ => None,
                };
                if let Some(n) = n {
                    return Ok(Value::Int(n as i64));
                }
            }
            // **ST-1637/ST-1640 (v0.68.0/v0.69.0)**: gộp đường nhanh họ phương thức `set`
            // một đối số (has/union/intersect/diff) qua helper `#[inline(never)]`.
            if matches!(&recv, Value::Set(_))
                && args.len() == 1
                && named.is_empty()
                && matches!(name.as_str(), "has" | "union" | "intersect" | "diff")
            {
                if let Some(v) = self.set_nhanh(&recv, name, &args[0])? {
                    return Ok(v);
                }
            }
            // **ST-1661/ST-1664 (v0.76.0/v0.77.0)**: đường nhanh họ vị từ `str` không đối
            // số — trước đây std sugar R5c tốn hai `format!` + `Vec` args + dispatch mỗi
            // lời gọi; helper giữ nguyên ngữ nghĩa stdlib; receiver khác `Str`/args khác
            // rơi đường cũ.
            if args.is_empty()
                && named.is_empty()
                && matches!(
                    name.as_str(),
                    "is_ascii"
                        | "is_ascii_digit"
                        | "is_ascii_alphabetic"
                        | "is_ascii_alphanumeric"
                        | "is_ascii_whitespace"
                        | "is_alphabetic"
                        | "is_blank"
                )
            {
                if let Some(b) = self.str_pred_nhanh(&recv, name) {
                    return Ok(Value::Bool(b));
                }
            }
            // **ST-1655/ST-1658 (v0.74.0/v0.75.0)**: đường nhanh `str.contains`/`starts_with`/
            // `ends_with` một đối số — helper `#[inline(never)]`; đối số sai kiểu rơi
            // `builtin::method` giữ nguyên trap; `starts_with`/`ends_with` tránh R5c `format!`.
            if matches!(&recv, Value::Str(_))
                && args.len() == 1
                && named.is_empty()
                && matches!(name.as_str(), "contains" | "starts_with" | "ends_with")
            {
                return self.str_contains_nhanh(recv, name, &args[0], span);
            }
            // **ST-1649 (v0.72.0)**: đường nhanh `set.add(v)`/`set.remove(v)` một đối số —
            // helper `#[inline(never)]`; tách ô đích trước `Rc::make_mut` như đường chuẩn.
            if matches!(&recv, Value::Set(_))
                && args.len() == 1
                && named.is_empty()
                && matches!(name.as_str(), "add" | "remove")
            {
                return self.set_add_remove_nhanh(base, recv, name, &args[0], gan);
            }
            // **ST-1628 (v0.65.0)**: đường nhanh `map.get(k)`/`map.has(k)` một đối số —
            // helper `#[inline(never)]` để không phình `eval_call` (giữ hiệu năng `.len()`).
            if matches!(&recv, Value::Map(_))
                && args.len() == 1
                && named.is_empty()
                && matches!(name.as_str(), "get" | "has")
            {
                if let Some(v) = self.map_get_has_nhanh(&recv, name, &args[0])? {
                    return Ok(v);
                }
            }
            // **ST-1634 (v0.67.0)**: đường nhanh `recv.is_empty()` không đối số trên giá trị
            // dựng sẵn — mirror fast path VM; helper `#[inline(never)]` để không phình `eval_call`.
            if name == "is_empty" && args.is_empty() && named.is_empty() {
                if let Some(b) = self.is_empty_nhanh(&recv) {
                    return Ok(Value::Bool(b));
                }
            }
            // **VD-258**: `xs.push(v)` với `xs: list[T?]` — nâng `v` plain ở biên phương
            // thức (mirror codegen), tránh list chứa giá trị plain trong ô `T?`.
            let push_depth = if name == "push" {
                let d = match self.expr_ty(base, &recv) {
                    Some(vis_hir::Type::List(el)) if el.is_opt() => opt_depth_ty(&el),
                    _ => 0,
                };
                // **ST-1646 (v0.71.0)**: đường nhanh `list.push(v)` một đối số — sửa trực tiếp
                // `Rc<VisList>` qua `Rc::make_mut` (CoW đúng ngữ nghĩa) thay `builtin::method` +
                // `Rc::unwrap_or_clone` + dựng `Rc`/`Vec` mới; giữ writeback y hệt cho `xs.push(v)`
                // đứng độc lập trên `var`, fallback khi `d > 0` (lift Optional) hoặc khác.
                if d == 0 && args.len() == 1 && named.is_empty() && matches!(&recv, Value::List(_))
                {
                    return self.list_push_nhanh(base, recv, &args[0], push_cau_lenh);
                }
                d
            } else {
                0
            };
            let mut vs = Vec::with_capacity(args.len());
            for a in args {
                let mut vv = self.eval(a)?;
                if push_depth > 0 {
                    vv = crate::lift::lift_opt(vv, push_depth);
                }
                vs.push(vv);
            }
            // **Sóng 163 (VD-561)** — sau khi eval đối số (chúng có thể đọc `m`), tách ô đích
            // nếu receiver chính là biến đó và là map; `map.insert/remove/merge` sửa tại chỗ.
            if let (Some(id), HExpr::Var { sym: Some(bid), .. }) = (gan, &**base) {
                // **ST-532 (VD-626)**: cùng mẫu VD-561 cho `set.add/remove` — tách ô
                // đích trước `Rc::make_mut` để sửa tại chỗ. Alias khác giữ
                // `strong_count > 1` nên vẫn CoW đúng ngữ nghĩa giá trị.
                if *bid == id
                    && matches!(
                        (&recv, name.as_str()),
                        (Value::Map(_), "insert" | "remove" | "merge")
                            | (Value::Set(_), "add" | "remove")
                    )
                {
                    self.tach_o(id, &recv);
                }
            }
            // **ST-811 (sum-float, K3)**: receiver tĩnh `list[float]` ⇒ gọi tên **nội bộ**
            // để list rỗng trả `0.0` (tyck đã định kiểu `float`). Không đổi VBC1: chỉ đổi
            // chuỗi tên phương thức ở call-site.
            let ten_hieu_luc: &str = if name == "sum"
                && matches!(
                    self.expr_ty(base, &recv),
                    Some(vis_hir::Type::List(e)) if *e == vis_hir::Type::Float
                ) {
                "$sum_float"
            } else {
                name.as_str()
            };
            let kq = crate::builtin::method(self, recv, ten_hieu_luc, vs, span)?;
            // ST-15b (mục 1, §7.1 ngữ nghĩa giá trị + CoW): `push` trên **`var`** phải **ghi lại**
            // biến (bản thân list đổi), không chỉ trả list mới. `push` trên `let`/biểu thức tạm
            // vẫn "trả list mới" (không có lvalue để ghi) — ghi rõ trong JOURNAL.
            // **ST-811 (K3)**: chỉ ghi ngược khi câu lệnh độc lập; `let y = xs.push(v)` **không**.
            // Chú ý truyền `ten_hieu_luc` không ảnh hưởng nhánh này: chỉ `"push"` mới ghi.
            if name == "push" && push_cau_lenh.is_some() {
                if let HExpr::Var { sym: Some(id), .. } = &**base {
                    if self.mutable.contains(id) && push_cau_lenh == Some(*id) {
                        self.env.borrow_mut().insert(*id, kq.clone());
                    }
                }
            }
            return Ok(kq);
        }
        // 2) Gọi thẳng hàm khai trong tệp (kể cả đệ quy) — theo `sym`.
        if let HExpr::Var { sym: Some(id), .. } = callee {
            if let Some(f) = self.fns.get(id).copied() {
                let (pos, nm) = self.eval_args(args, named)?;
                // **ST-60 (VD-90)**: gọi `async fn` **không** chạy thân — trả `Task[T]` (cùng một
                // đường với codegen: `$tac_vu` + handle, ở đây handle = `sym`).
                if f.is_async {
                    let args = crate::interp::goi::gop_tham_so(&f.params, pos, nm);
                    let t = self.sched.get_mut().tao(f.sym, args, f.name.clone(), span);
                    return Ok(Value::Task(t));
                }
                return self.call_hfn(f, pos, nm, span);
            }
        }
        // 3) Hàm dựng sẵn.
        if let HExpr::Var {
            name, sym: None, ..
        } = callee
        {
            if builtin_name(name).is_some()
                || name.starts_with("$json:")
                || name.starts_with("$derive:")
                || matches!(name.as_str(), "$select_wait" | "$select_take")
            {
                let (mut pos, nm) = self.eval_args(args, named)?;
                // **ST-783 (VD-241 parity)**: hàm dựng sẵn không có bảng tên tham số — VM đẩy
                // đối số có tên **sau** đối số vị trí (codegen `for (_, a) in named`), còn interp
                // trước đây **vứt** chúng ⇒ `sort_by(xs, f, --desc: true)` ra hai kết quả khác
                // nhau. Đẩy cùng thứ tự để hai máy byte-identical.
                pos.extend(nm.into_iter().map(|(_, v)| v));
                // **Sóng 163 (VD-561)** — dạng `m = map.insert(m, k, v)`: tách ô đích sau khi
                // eval đối số; chỉ ba hàm `map.*` cần sở hữu mới đụng tới.
                if let Some(id) = gan {
                    let dau_la_o = matches!(
                        args.first(),
                        Some(HExpr::Var { sym: Some(bid), .. }) if *bid == id
                    );
                    let so_huu = ["map.insert", "map.remove", "map.merge"]
                        .iter()
                        .any(|f| name.ends_with(f));
                    if dau_la_o && so_huu {
                        if let Some(Value::Map(_)) = pos.first() {
                            self.tach_o(id, &pos[0]);
                        }
                    }
                }
                return crate::builtin::call(self, name, pos, span);
            }
        }
        // 4) Còn lại: giá trị hàm (closure/lambda/builtin value).
        let f = self.eval(callee)?;
        let (pos, nm) = self.eval_args(args, named)?;
        self.call_value(f, pos, nm, span)
    }

    pub(crate) fn eval_args(&mut self, args: &[HExpr], named: &[(String, HExpr)]) -> R<Args> {
        let mut pos = Vec::with_capacity(args.len());
        for a in args {
            pos.push(self.eval(a)?);
        }
        let mut nm = Vec::with_capacity(named.len());
        for (n, a) in named {
            nm.push((n.clone(), self.eval(a)?));
        }
        Ok((pos, nm))
    }

    pub(crate) fn call_value(
        &mut self,
        f: Value,
        pos: Vec<Value>,
        named: Vec<(String, Value)>,
        span: Span,
    ) -> R<Value> {
        match f {
            Value::Fn(c) => {
                // **ST-844c3**: gọi closure trực tiếp bằng `--tên` — đối số đã eval theo thứ
                // tự nguồn, hoán vị theo tham số khai báo (frame/VM đã làm; non-frame trước
                // đây nuốt `named` ⇒ VS0501 arity).
                let pos = if named.is_empty() {
                    pos
                } else {
                    self.xep_named_closure(&c, pos, named, span)?
                };
                self.call_closure(&c, pos, span)
            }
            Value::Builtin(name) => crate::builtin::call(self, name, pos, span),
            Value::Record(r) if r.fields.is_empty() => {
                // `User(name: "An", age: 20)` — khởi tạo bản ghi theo tên kiểu.
                let _ = pos;
                Ok(Value::record_ten(r.name.clone(), named))
            }
            other => {
                let _ = named;
                Err(Abort::Trap(loi_khong_phai_ham(&other, span)))
            }
        }
    }

    /// **ST-844c3**: xếp `pos` + `named` của closure theo tên tham số khai báo.
    pub(crate) fn xep_named_closure(
        &self,
        c: &Closure,
        pos: Vec<Value>,
        named: Vec<(String, Value)>,
        span: Span,
    ) -> R<Vec<Value>> {
        let mut tens = Vec::with_capacity(c.params.len());
        for sym in &c.params {
            tens.push(
                self.symbols
                    .name_of(*sym)
                    .ok_or_else(|| Abort::Trap(Trap::mau(RT, "t0600", span, &[])))?
                    .to_string(),
            );
        }
        if pos.len() > tens.len() {
            return Err(Abort::Trap(loi_arity(&c.name, tens.len(), pos.len(), span)));
        }
        for (n, _) in &named {
            if !tens.iter().any(|t| t == n) {
                return Err(Abort::Trap(Trap::mau(
                    RT,
                    "t0581",
                    span,
                    std::slice::from_ref(&(n).to_string()),
                )));
            }
            if tens.iter().take(pos.len()).any(|t| t == n) {
                return Err(Abort::Trap(Trap::mau(
                    RT,
                    "t0601",
                    span,
                    std::slice::from_ref(&(n).to_string()),
                )));
            }
        }
        let mut out = Vec::with_capacity(tens.len());
        for (i, ten) in tens.iter().enumerate() {
            if let Some(v) = pos.get(i) {
                out.push(v.clone());
            } else if let Some((_, v)) = named.iter().find(|(n, _)| n == ten) {
                out.push(v.clone());
            } else {
                return Err(Abort::Trap(Trap::mau(
                    RT,
                    "t0582",
                    span,
                    std::slice::from_ref(&(ten).to_string()),
                )));
            }
        }
        Ok(out)
    }

    pub(crate) fn call_closure(&mut self, c: &Closure, pos: Vec<Value>, span: Span) -> R<Value> {
        if self.profile_on {
            vis_core::profile::ghi_nhan_goi(&c.name);
        }
        self.depth += 1;
        if self.depth > MAX_CALL_DEPTH {
            self.depth -= 1;
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0602",
                span,
                std::slice::from_ref(&(MAX_CALL_DEPTH).to_string()),
            )));
        }
        self.fn_depth += 1;
        let kq = self.call_closure_trong(c, pos, span);
        self.fn_depth -= 1;
        self.depth -= 1;
        kq
    }

    fn call_closure_trong(&mut self, c: &Closure, pos: Vec<Value>, span: Span) -> R<Value> {
        if pos.len() != c.params.len() {
            return Err(Abort::Trap(loi_arity(
                &c.name,
                c.params.len(),
                pos.len(),
                span,
            )));
        }
        let saved_env = self.env.clone();
        // **ST-319e (#210)**: closure **ngoài cùng** cho biết env module thật — non-frame là env
        // cấp tệp, frame là `globals` (frame gán `it.env`). Closure lồng nhau **không** ghi đè:
        // `saved_env` lúc đó là env của closure ngoài, không phải module.
        if self.closure_dong == 0 {
            self.env_module = saved_env.clone();
        }
        self.closure_dong += 1;
        self.env = c.env.clone();
        let mut old = Vec::with_capacity(c.params.len());
        for (i, p) in c.params.iter().enumerate() {
            old.push((*p, self.env.borrow().get(p).cloned()));
            let depth = c.param_depths.get(i).copied().unwrap_or(0);
            self.env
                .borrow_mut()
                .insert(*p, opt_lift_maybe(pos[i].clone(), depth));
        }
        let r = match &c.body {
            HBody::Expr(e) => self.eval(e),
            HBody::Stmts(st) => self.exec_body(st),
        };
        for (p, v) in old {
            match v {
                Some(v) => {
                    self.env.borrow_mut().insert(p, v);
                }
                None => {
                    self.env.borrow_mut().remove(&p);
                }
            }
        }
        self.env = saved_env;
        self.closure_dong -= 1;
        match r {
            Ok(v) => {
                if c.ret_depth > 0 {
                    Ok(opt_lift_maybe(v, c.ret_depth))
                } else {
                    Ok(v)
                }
            }
            Err(Abort::Ret(v)) => {
                if c.ret_depth > 0 {
                    Ok(opt_lift_maybe(v, c.ret_depth))
                } else {
                    Ok(v)
                }
            }
            // **VD-263**: thân closure dạng **biểu thức** (không phải suite) cũng không cho
            // `break`/`continue` xuyên biên hàm — trap thật thay vì để vòng lặp của người gọi
            // bắt nhầm (VD-259).
            Err(t) => match Self::tach_ctrl(t) {
                Ok(_) => Err(Self::trap_nhay(span)),
                Err(t) => Err(t),
            },
        }
    }

    pub(crate) fn call_hfn(
        &mut self,
        f: &'a HFn,
        pos: Vec<Value>,
        named: Vec<(String, Value)>,
        span: Span,
    ) -> R<Value> {
        if self.profile_on {
            vis_core::profile::ghi_nhan_goi(&f.name);
        }
        self.depth += 1;
        if self.depth > MAX_CALL_DEPTH {
            self.depth -= 1;
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0602",
                span,
                std::slice::from_ref(&(MAX_CALL_DEPTH).to_string()),
            )));
        }
        self.fn_depth += 1;
        let kq = self.call_hfn_trong(f, pos, named, span);
        self.fn_depth -= 1;
        self.depth -= 1;
        kq
    }

    /// **ST-319e (#210)** — hàm tên **luôn** chạy trên env module: closure đang gọi chỉ là
    /// caller, không truyền snapshot của nó sang thân hàm. Ở độ sâu closure `0`, `self.env`
    /// **chính là** env module (non-frame: env cấp tệp; frame: `globals`) nên chỉ đồng bộ
    /// handle; ở độ sâu `> 0`, tạm đổi `env` sang `env_module` và khôi phục trên **mọi** nhánh
    /// thoát (`Ok`, `Abort::Ret`, trap/abort).
    fn call_hfn_trong(
        &mut self,
        f: &'a HFn,
        pos: Vec<Value>,
        named: Vec<(String, Value)>,
        span: Span,
    ) -> R<Value> {
        let saved_env = if self.closure_dong > 0 {
            Some(std::mem::replace(&mut self.env, self.env_module.clone()))
        } else {
            self.env_module = self.env.clone();
            None
        };
        let kq = self.call_hfn_than(f, pos, named, span);
        if let Some(env) = saved_env {
            self.env = env;
        }
        kq
    }

    /// **ST-323d (#214)** — ghi tham số vào env module, ghi giá trị cũ vào `old`.
    ///
    /// Tách riêng để vòng restore được gọi **ngay cả khi** `self.eval(d)?` (default) hoặc
    /// nhánh "thiếu đối số" trả `Err` giữa chừng — trước bản vá các nhánh đó nhảy thẳng qua
    /// vòng restore của [`Self::call_hfn_than`] và để tham số lọt lại env module.
    fn gan_tham_so(
        &mut self,
        f: &'a HFn,
        pos: &[Value],
        named: &[(String, Value)],
        span: Span,
        old: &mut Vec<(u32, Option<Value>)>,
    ) -> R<()> {
        // ST-27: hàm có `...rest` nhận **thêm** đối số vị trí.
        let bien_di = f.params.last().map(|p| p.variadic).unwrap_or(false);
        if !bien_di && pos.len() + named.len() > f.params.len() {
            let got = pos.len() + named.len();
            return Err(Abort::Trap(
                Trap::new(
                    RT,
                    format!(
                        "hàm `{}` nhận {} đối số, được {}",
                        f.name,
                        f.params.len(),
                        got
                    ),
                    span,
                )
                .dich(
                    vis_diag::MsgId::Arity,
                    [
                        f.name.to_string(),
                        f.params.len().to_string(),
                        got.to_string(),
                    ],
                ),
            ));
        }
        for (i, p) in f.params.iter().enumerate() {
            old.push((p.sym, self.env.borrow().get(&p.sym).cloned()));
            // ST-27: `...rest` gom **mọi** đối số vị trí còn lại thành `list[str]`.
            if p.variadic {
                let con: Vec<Value> = pos.iter().skip(i).cloned().collect();
                self.env.borrow_mut().insert(p.sym, Value::list(con));
                continue;
            }
            let v = if let Some(v) = pos.get(i) {
                Some(v.clone())
            } else {
                named
                    .iter()
                    .find(|(n, _)| *n == p.name)
                    .map(|(_, v)| v.clone())
            };
            let v = match v {
                Some(v) => v,
                None => match &p.default {
                    Some(d) => self.eval(d)?,
                    None => {
                        return Err(Abort::Trap(Trap::mau(
                            RT,
                            "t0574",
                            span,
                            &[(p.name).to_string(), (f.name).to_string()],
                        )))
                    }
                },
            };
            // **VD-228b**: tham số annot `T?` — nâng giá trị plain ở biên hàm (giống `let` + `-> T?`).
            let v = match &p.ty {
                Type::Opt(_) => opt_lift_maybe(v, opt_depth_ty(&p.ty)),
                _ => v,
            };
            self.env.borrow_mut().insert(p.sym, v);
            if p.is_var_self {
                self.mutable.insert(p.sym);
            }
        }
        Ok(())
    }

    /// **ST-323d (#214)** — đưa env module về trạng thái trước lời gọi (ô nào cũ thì khôi
    /// phục, ô nào chưa có thì xoá). Gọi ở **mọi** nhánh thoát của `call_hfn_than`.
    fn khoi_phuc_tham_so(&mut self, old: &[(u32, Option<Value>)]) {
        for (p, v) in old {
            match v {
                Some(v) => {
                    self.env.borrow_mut().insert(*p, v.clone());
                }
                None => {
                    self.env.borrow_mut().remove(p);
                }
            }
        }
    }

    /// Thân [`Self::call_hfn_trong`] — chạy trên env **đã chọn** (env module, #210).
    fn call_hfn_than(
        &mut self,
        f: &'a HFn,
        pos: Vec<Value>,
        named: Vec<(String, Value)>,
        span: Span,
    ) -> R<Value> {
        // **ST-1643 (v0.70.0)**: tái dùng `Vec` tạm qua pool thay vì cấp phát `Vec`/`HashSet`
        // mới mỗi lời gọi hàm tên — nóng khi gọi hàm trong vòng lặp.
        let mut old = self.old_pool.pop().unwrap_or_default();
        old.clear();
        // **ST-323d (#214)**: chỉ restore **trước** thân khi setup lỗi (default trap/Ret,
        // thiếu đối số, arity). Nếu setup Ok thì thân hàm cần tham số — restore sau `exec_body`.
        if let Err(e) = self.gan_tham_so(f, &pos, &named, span, &mut old) {
            self.khoi_phuc_tham_so(&old);
            old.clear();
            self.old_pool.push(old);
            return Err(e);
        }
        // **ST-1369**: hàm tên chạy trên env module (VD-210), nên `let`/`var`/pattern cục bộ
        // phải được dọn khi khung kết thúc — nếu không, ô cục bộ giữ `ref[T]` sống mãi và
        // `weak[T]` không chết như VM/frame (parity weak). Giữ `const` lazy memo.
        // **ST-1643 (v0.70.0)**: giữ đúng tập khoá cũ nhưng bằng `Vec` tái dùng (bỏ `HashSet`
        // băm SipHash + cấp phát mỗi lời gọi); env nhỏ nên quét tuyến tính rẻ hơn.
        let mut truoc = self.truoc_pool.pop().unwrap_or_default();
        truoc.clear();
        truoc.extend(self.env.borrow().keys().copied());
        let r = self.exec_body(&f.body);
        {
            let consts = &self.consts;
            self.env
                .borrow_mut()
                .retain(|k, _| truoc.contains(k) || consts.contains_key(k));
        }
        self.khoi_phuc_tham_so(&old);
        old.clear();
        self.old_pool.push(old);
        truoc.clear();
        self.truoc_pool.push(truoc);
        match r {
            Ok(v) => match &f.ret {
                Type::Opt(_) => Ok(opt_lift_maybe(v, opt_depth_ty(&f.ret))),
                _ => Ok(v),
            },
            Err(Abort::Ret(v)) => match &f.ret {
                Type::Opt(_) => Ok(opt_lift_maybe(v, opt_depth_ty(&f.ret))),
                _ => Ok(v),
            },
            Err(t) => Err(t),
        }
    }
    /// **ST-1646 (v0.71.0)**: thân đường nhanh `list.push(v)` một đối số — tách `#[inline(never)]`
    /// khỏi `eval_call` để không phình mã đường nóng; `Rc::make_mut` CoW + writeback y hệt.
    #[inline(never)]
    fn list_push_nhanh(
        &mut self,
        base: &HExpr,
        recv: Value,
        arg: &HExpr,
        push_cau_lenh: Option<u32>,
    ) -> R<Value> {
        let arg = self.eval(arg)?;
        let mut out = recv;
        if let Value::List(rc) = &mut out {
            std::rc::Rc::make_mut(rc).push(arg);
        }
        if push_cau_lenh.is_some() {
            if let HExpr::Var { sym: Some(id), .. } = base {
                if self.mutable.contains(id) && push_cau_lenh == Some(*id) {
                    self.env.borrow_mut().insert(*id, out.clone());
                }
            }
        }
        Ok(out)
    }
}

/// **ST-317b** — thông điệp arity **một nguồn** cho interp + frame evaluator.
pub(crate) fn loi_arity(ten: &str, can: usize, got: usize, span: Span) -> Trap {
    let ten_hien = if ten.is_empty() { "<fn>" } else { ten };
    Trap::new(
        RT,
        format!("hàm `{ten_hien}` cần {can} đối số, được {got}"),
        span,
    )
    .dich(
        vis_diag::MsgId::Arity,
        [ten_hien.to_string(), can.to_string(), got.to_string()],
    )
}

/// **ST-317b** — thông điệp "không phải hàm" **một nguồn** cho interp + frame evaluator.
pub(crate) fn loi_khong_phai_ham(v: &Value, span: Span) -> Trap {
    Trap::mau(
        RT,
        "t0259",
        span,
        std::slice::from_ref(&(v.show()).to_string()),
    )
}

#[cfg(test)]
mod tests_st323d {
    use super::*;

    fn ha(src: &str) -> vis_types::HirOutput {
        let src = format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}");
        let lex = vis_syntax::lex(&src, vis_syntax::Mode::Script);
        let out = vis_syntax::parse(&src, vis_syntax::Mode::Script);
        vis_types::lower(&out.cst, &lex)
    }

    /// `sym` của tham số đầu (`a`) của hàm tên `h` — ô bị rò nếu restore bị bỏ qua.
    fn sym_a(h: &vis_types::HirOutput) -> u32 {
        h.hir
            .items
            .iter()
            .find_map(|it| match it {
                HItem::Fn(f) if f.name == "h" => {
                    f.params.iter().find(|p| p.name == "a").map(|p| p.sym)
                }
                _ => None,
            })
            .expect("hàm h(a, …)")
    }

    fn co_o(it: &Interp<'_>, sym: u32) -> bool {
        it.env.borrow().contains_key(&sym)
    }

    /// **#214 / trap sớm**: default `1 / 0` ⇒ `Abort::Trap` ngay trong vòng gán tham số,
    /// trước vòng restore. Tham số đã ghi (`a=7`) không được lọt lại env module.
    #[test]
    fn st323d_khong_ro_tham_so_khi_trap_default() {
        let h = ha("fn h(a: int, --n: float = 1 / 0) -> float:\n    1.0\n\nfn main() -> float:\n    h(7)\n");
        let a = sym_a(&h);
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        assert!(!co_o(&it, a), "trước chạy: ô tham số chưa có");
        assert!(
            matches!(it.run_program(&[]), Err(Abort::Trap(_))),
            "default `1 / 0` phải trap VS0502"
        );
        assert!(
            !co_o(&it, a),
            "#214: ô `a` của h vẫn còn trong env module sau trap sớm"
        );
    }

    /// **#214 / `Ret` sớm**: `None?` trong default ⇒ `Abort::Ret(None)` thoát hàm tên trước
    /// vòng restore; closure bắt `Ret` và trả `None` như thường, nhưng env module phải sạch.
    #[test]
    fn st323d_khong_ro_tham_so_khi_ret_default() {
        let h = ha("fn boom() -> int?:\n    None\n\nfn h(a: int, --n: int = boom()?) -> int:\n    a\n\nfn main():\n    let f = fn() -> int: h(7)\n    print(f())\n");
        let a = sym_a(&h);
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        assert!(!co_o(&it, a), "trước chạy: ô tham số chưa có");
        assert!(
            it.run_program(&[]).is_ok(),
            "`?` trong default trả sớm `None`, không trap"
        );
        assert_eq!(it.take_stdout(), "None\n");
        assert!(
            !co_o(&it, a),
            "#214: ô `a` của h vẫn còn trong env module sau `Ret` sớm"
        );
    }
    /// **ST-1625 (v0.64.0)**: đường nhanh `recv.len()` (không đối số) phải trả đúng độ dài
    /// cho str Unicode (đếm scalar), bytes, list, map; kiểu khác giữ đường cũ.
    #[test]
    fn st1625_len_nhanh_giu_ngu_nghia() {
        let h = ha("fn main():\n    let s = \"héllo\"\n    print(s.len())\n    let ascii = \"abc\"\n    print(ascii.len())\n    let b: bytes = b\"abc\"\n    print(b.len())\n    let xs = [1, 2, 3]\n    print(xs.len())\n    let m: map[str, int] = {\"a\": 1, \"b\": 2}\n    print(m.len())\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình len");
        assert_eq!(it.take_stdout(), "5\n3\n3\n3\n2\n");
    }
    /// **ST-1628 (v0.65.0)**: đường nhanh `map.get(k)`/`map.has(k)` một đối số giữ đúng
    /// `Some`/`None` và `true`/`false`, kể cả khoá thiếu.
    #[test]
    fn st1628_map_get_has_nhanh() {
        let h = ha("fn main():\n    let m: map[str, int] = {\"a\": 1}\n    print(m.get(\"a\") ?? 0)\n    print(m.get(\"z\") ?? 0)\n    print(m.has(\"a\"))\n    print(m.has(\"z\"))\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình map.get/has");
        assert_eq!(it.take_stdout(), "1\n0\ntrue\nfalse\n");
    }
    /// **ST-1634 (v0.67.0)**: đường nhanh `recv.is_empty()` không đối số giữ đúng kết quả
    /// cho str/list/map/set (rỗng và không rỗng).
    #[test]
    fn st1634_is_empty_nhanh() {
        let h = ha("fn main():\n    let s = \"\"\n    print(s.is_empty())\n    let xs: list[int] = []\n    print(xs.is_empty())\n    let m: map[str, int] = {}\n    print(m.is_empty())\n    let st: set[int] = set{}\n    print(st.is_empty())\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình is_empty");
        assert_eq!(it.take_stdout(), "true\ntrue\ntrue\ntrue\n");
    }
    /// **ST-1637 (v0.68.0)**: đường nhanh `set.has(k)` một đối số giữ đúng `true`/`false`
    /// cho khoá có và không có trong tập.
    #[test]
    fn st1637_set_has_nhanh() {
        let h = ha(
            "fn main():\n    let st = set{1, 2, 3}\n    print(st.has(2))\n    print(st.has(9))\n",
        );
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình set.has");
        assert_eq!(it.take_stdout(), "true\nfalse\n");
    }
    /// **ST-1661 (v0.76.0)**: đường nhanh `str.is_ascii()` trả đúng true/false cho ASCII,
    /// non-ASCII và chuỗi rỗng (`""` ⇒ true).
    #[test]
    fn st1661_str_is_ascii_nhanh() {
        let h = ha(r#"fn main():
    print("abc".is_ascii())
    print("héllo".is_ascii())
    print("".is_ascii())
    print("123 ".is_ascii())
"#);
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình str.is_ascii");
        assert_eq!(it.take_stdout(), "true\nfalse\ntrue\ntrue\n");
    }
    /// **ST-1664 (v0.77.0)**: đường nhanh họ vị từ `str` không đối số — giữ đúng hợp đồng
    /// `is_ascii_*` (rỗng ⇒ false, ASCII/non-ASCII/whitespace), `is_alphabetic` Unicode và
    /// `is_blank` (rỗng ⇒ true, khoảng trắng Unicode).
    #[test]
    fn st1664_str_pred_nhanh() {
        let h = ha(r#"fn main():
    print("12345".is_ascii_digit())
    print("12a".is_ascii_digit())
    print("".is_ascii_digit())
    print("abcXYZ".is_ascii_alphabetic())
    print("đ".is_ascii_alphabetic())
    print("abc123".is_ascii_alphanumeric())
    print("abc-123".is_ascii_alphanumeric())
    print(" \t\n".is_ascii_whitespace())
    print("\u{00A0}".is_ascii_whitespace())
    print("Việt".is_alphabetic())
    print("abc123".is_alphabetic())
    print("".is_alphabetic())
    print("".is_blank())
    print(" \t".is_blank())
    print("a b".is_blank())
    print("\u{00A0}".is_blank())
    print("\u{000B}".is_blank())
"#);
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[])
            .expect("chạy chương trình vị từ str không đối số");
        assert_eq!(
            it.take_stdout(),
            "true\nfalse\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\nfalse\nfalse\ntrue\ntrue\nfalse\ntrue\ntrue\n"
        );
    }
    /// **ST-1658 (v0.75.0)**: đường nhanh `str.starts_with`/`ends_with` trả đúng true/false
    /// kể cả Unicode, chuỗi rỗng và tiền tố/hậu tố dài hơn chuỗi gốc.
    #[test]
    fn st1658_str_starts_ends_nhanh() {
        let h = ha(r#"fn main():
    let s = "héllo"
    print(s.starts_with("hél"))
    print(s.starts_with("llo"))
    print(s.ends_with("llo"))
    print(s.ends_with("hé"))
    print("".starts_with(""))
    print("a".ends_with(""))
"#);
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[])
            .expect("chạy chương trình starts_with/ends_with");
        assert_eq!(it.take_stdout(), "true\nfalse\ntrue\nfalse\ntrue\ntrue\n");
    }
    /// **ST-1655 (v0.74.0)**: đường nhanh `str.contains(sub)` trả đúng true/false kể cả Unicode.
    #[test]
    fn st1655_str_contains_nhanh() {
        let h = ha("fn main():\n    let s = \"héllo\"\n    print(s.contains(\"éll\"))\n    print(s.contains(\"xyz\"))\n    print(\"\".contains(\"\"))\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình str.contains");
        assert_eq!(it.take_stdout(), "true\nfalse\ntrue\n");
    }
    /// **ST-1652 (v0.73.0)**: đường nhanh `std/map.insert`/`std/map.remove` giữ đúng CoW alias,    /// **ST-1649 (v0.72.0)**: đường nhanh `set.add(v)`/`set.remove(v)` giữ đúng CoW alias và
    /// ghi tại chỗ qua `a = a.add(3)`/`a = a.remove(2)`, kể cả trả về set mới khi không gán.
    #[test]
    fn st1649_set_add_remove_nhanh() {
        let h = ha("fn main():\n    var a = set{1, 2}\n    let ban_sao = a\n    a = a.add(3)\n    print(a.len(), ban_sao.len())\n    a = a.remove(2)\n    print(a.len(), a.has(2))\n    let b = a.add(9)\n    print(a.len(), b.len())\n    let c = a.add(8)\n    print(a.len(), c.len())\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[])
            .expect("chạy chương trình set.add/remove");
        assert_eq!(it.take_stdout(), "3 2\n2 false\n2 3\n2 3\n");
    }
    /// **ST-1646 (v0.71.0)**: đường nhanh `list.push(v)` giữ đúng ngữ nghĩa CoW + writeback
    /// `var` độc lập (`xs.push(v)`) và không ghi ngược khi dùng như biểu thức.
    #[test]
    fn st1646_list_push_nhanh() {
        let h = ha("fn main():\n    var xs: list[int] = [1, 2]\n    let y = xs\n    xs.push(3)\n    print(xs.len())\n    print(y.len())\n    let a = [4]\n    let b = a.push(5)\n    print(a.len())\n    print(b.len())\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình list.push");
        assert_eq!(it.take_stdout(), "3\n2\n1\n2\n");
    }
    /// **ST-1643 (v0.70.0)**: pool `Vec` tạm trong `call_hfn_than` không làm rò biến cục bộ
    /// qua nhiều lời gọi (kể cả đệ quy) và giữ đúng tổng kết quả.
    #[test]
    fn st1643_pool_goi_ham_don_bien_cuc_bo() {
        let h = ha("fn f(n: int) -> int:\n    let rieng = n\n    if n <= 0:\n        0\n    else:\n        rieng + f(n - 1)\n\nfn main():\n    var t = 0\n    var i = 0\n    while i < 100:\n        t += f(i % 10)\n        i += 1\n    print(t)\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình gọi hàm");
        assert_eq!(it.take_stdout(), "1650\n");
        assert!(
            !it.env
                .borrow()
                .keys()
                .any(|&k| it.symbols.name_of(k) == Some("rieng")),
            "biến cục bộ `rieng` không được rò trong env sau khi gọi hàm"
        );
    }
    /// **ST-1640 (v0.69.0)**: đường nhanh `set.union/intersect/diff` một đối số giữ đúng
    /// kết quả và thứ tự/độ dài như đường chuẩn; sai kiểu đối số rơi đường cũ giữ trap.
    #[test]
    fn st1640_set_ops_nhanh() {
        let h = ha("fn main():\n    let a = set{1, 2, 3, 4}\n    let b = set{3, 4, 5, 6}\n    print(a.union(b).len())\n    print(a.intersect(b).len())\n    print(a.diff(b).len())\n");
        let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
        it.run_program(&[]).expect("chạy chương trình set ops");
        assert_eq!(it.take_stdout(), "6\n2\n2\n");
    }
}
