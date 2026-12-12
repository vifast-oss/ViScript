// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-61**: phụ trợ nhỏ của `tyck/expr.rs` — tách ra để `expr.rs` giữ **R1** ≤ 1.500 dòng.
//! Đây là các hàm **thuần** (không trạng thái), chuyển nguyên văn từ `expr.rs`.

use vis_hir::hir::{HCond, HExpr, HStmt};
use vis_hir::ty::Type;

/// **ST-239 (VD-242 Q4a + §3.4)**: dạng chuẩn của **khoá map literal xác định được tĩnh**.
/// Chỉ nhận literal — mọi biểu thức khác trả `None` và để runtime last-wins xử lý. Tuyệt đối
/// **không gọi mã người dùng** ở checker. Số `int`/`float` cùng giá trị (VD-17: `1 == 1.0`)
/// dùng chung một dạng để bắt cả cặp trùng `1` / `1.0`.
pub(super) fn static_key(e: &vis_hir::hir::HExpr) -> Option<String> {
    let vis_hir::hir::HExpr::Lit { lit, .. } = e else {
        return None;
    };
    use vis_hir::hir::LitKind;
    let key = match lit.kind {
        LitKind::Int => match lit.text.parse::<i64>() {
            Ok(n) => format!("n:{n}"),
            Err(_) => format!("int:{}", lit.text),
        },
        LitKind::Float => match lit.text.parse::<f64>() {
            Ok(f)
                if f.is_finite()
                    && f.fract() == 0.0
                    && f >= i64::MIN as f64
                    && f <= i64::MAX as f64 =>
            {
                format!("n:{}", f as i64)
            }
            Ok(f) => format!("n:{f:?}"),
            Err(_) => format!("float:{}", lit.text),
        },
        kind => format!("{kind:?}:{}", lit.text),
    };
    Some(key)
}

/// `percent` và `float` so sánh được **theo tỉ lệ** (§3.1/§3.6) — đặc cách duy nhất.
pub(super) fn is_percent_float(a: &Type, b: &Type) -> bool {
    matches!(
        (a, b),
        (Type::Percent, Type::Float) | (Type::Float, Type::Percent)
    )
}

/// 8 tên dựng sẵn (VD-44 #3) + lệnh chế độ shell — dùng khi `sym = None`.
pub(super) fn builtin_is_value(name: &str) -> bool {
    matches!(
        name,
        "print"
            | "len"
            | "str"
            // **ST-380a**: ép kiểu lõi — đi chung `SIGS` để interp/VM cùng nhận diện.
            | "int"
            | "float"
            | "Ok"
            | "Err"
            | "Some"
            | "None"
            | "ref"
            | "panic"
            | "sort_by"
            | "get"
            | "select"
            | "select_recv"
            | "select_recv_timeout"
            | "select_send"
            | "select_send_timeout"
            | "stream"
    )
}

/// Kiểu của 8 tên giá trị dựng sẵn (không phải hàm) — `None`/`Some`… không có kiểu riêng ở đây.
pub(super) fn builtin_value_ty(name: &str) -> Type {
    match name {
        "None" => Type::Opt(Box::new(Type::Unknown)),
        _ => Type::Error,
    }
}

/// **R6c (VD-178)**: kiểm `{expr:spec}` — kiểu biểu thức + spec (`.N`, N ≤ 17).
pub(super) fn kiem_expr_spec(
    c: &mut super::super::Checker,
    expr: &vis_hir::hir::HExpr,
    spec: &str,
) {
    let t = c.kiem_expr(expr);
    if !matches!(t, Type::Int | Type::Float | Type::Str | Type::Error) {
        c.diag(
            super::super::MISMATCH,
            format!(
                "`{{…:{spec}}}` chỉ định dạng được `int`/`float`/`str`, được `{}`",
                c.show(&t)
            ),
            expr.span(),
        );
    }
    if !spec_hop_le(spec) {
        c.diag(
            super::super::MISMATCH,
            format!("format spec `{spec}` chưa hỗ trợ — dùng `.N` (N chữ số thập phân)"),
            expr.span(),
        );
    }
}

/// Spec hợp lệ — `.N` với `N` 0..=17 (chữ số thập phân).
fn spec_hop_le(spec: &str) -> bool {
    let Some(n) = spec.strip_prefix('.') else {
        return false;
    };
    !n.is_empty()
        && n.len() <= 2
        && n.chars().all(|c| c.is_ascii_digit())
        && n.parse::<u8>().map(|v| v <= 17).unwrap_or(false)
}

/// **R6c (VD-178)**: kiểm **từng** mảnh của chuỗi nội suy (ST-14 + `{expr:spec}`).
pub(super) fn kiem_interp(c: &mut super::super::Checker, parts: &[vis_hir::hir::InterpPart]) {
    for p in parts {
        match p {
            vis_hir::hir::InterpPart::Expr(e) => {
                c.kiem_expr(e);
            }
            vis_hir::hir::InterpPart::ExprSpec { expr, spec } => kiem_expr_spec(c, expr, spec),
            vis_hir::hir::InterpPart::Str(_) => {}
        }
    }
}

/// **R8 (VD-178)**: `xs[i]?` — chỉ số **có kiểm tra** ⇒ `T?` (không cần hàm trả `T?`).
pub(super) fn kiem_index_opt(
    c: &mut super::super::Checker,
    base: &vis_hir::hir::HExpr,
    index: &vis_hir::hir::HExpr,
    span: vis_syntax::Span,
) -> Type {
    let bt = c.kiem_expr(base);
    // **R8-fix (VD-178)**: chỉ số phải đúng kiểu — `int` cho `list`/`bytes`, `K` cho `map[K, V]`.
    let it = c.kiem_expr(index);
    let khoa = match &bt {
        Type::Map(k, _) => (**k).clone(),
        _ => Type::Int,
    };
    c.coerce_e(index, &it, &khoa, "chỉ số");
    let elem = match &bt {
        Type::List(e) => (**e).clone(),
        Type::Bytes => Type::Int,
        Type::Map(_, v) => (**v).clone(),
        Type::Error => Type::Error,
        other => {
            let o = other.clone();
            c.diag(
                super::super::MISMATCH,
                format!("`xs[i]?` cần `list`/`map`/`bytes`, được `{}`", c.show(&o)),
                span,
            );
            Type::Error
        }
    };
    Type::Opt(Box::new(elem))
}

/// **R8 (VD-178) + §4.4**: `?` — `xs[i]?` là chỉ số có kiểm tra; còn lại đòi hàm trả `T?`/`Result`.
pub(super) fn kiem_try(
    c: &mut super::super::Checker,
    expr: &vis_hir::hir::HExpr,
    span: vis_syntax::Span,
) -> Type {
    if let vis_hir::hir::HExpr::Index { base, index, .. } = expr {
        return kiem_index_opt(c, base, index, span);
    }
    let t = c.kiem_expr(expr);
    match t {
        Type::Opt(inner) => {
            if c.try_hop_le(true) {
                (*inner).clone()
            } else {
                c.diag(
                    super::super::MISMATCH,
                    format!(
                        "`?` trên `{}` chỉ dùng được khi hàm trả `{}?`, hàm này trả `{}` (§4.4)",
                        c.show(&Type::Opt(inner.clone())),
                        c.show(&inner),
                        c.show(&c.ham_tra())
                    ),
                    span,
                );
                Type::Error
            }
        }
        Type::Result(inner, _) => {
            if c.try_hop_le(false) {
                (*inner).clone()
            } else {
                c.diag(
                    super::super::MISMATCH,
                    format!(
                        "`?` trên `Result` chỉ dùng được khi hàm trả `Result[…, …]`, hàm này trả `{}` (§4.4)",
                        c.show(&c.ham_tra())
                    ),
                    span,
                );
                Type::Error
            }
        }
        Type::Error => Type::Error,
        other => {
            c.diag(
                super::super::MISMATCH,
                format!("`?` chỉ dùng cho `T?`/`Result`, được `{}`", c.show(&other)),
                span,
            );
            Type::Error
        }
    }
}

/// **R5c (VD-178) + VD-270** — khớp **mẫu tham số đầu** của hàm `std.*` với kiểu nhận, có
/// **buộc biến kiểu** (`T`/`K`/`V`): `list[T]`/`map[K,V]` nhận mọi kiểu phần tử và ghi kiểu
/// thật vào `bang` (lần gặp sau phải nhất quán). Không chẩn đoán — trả `false` im lặng để
/// caller rơi về đường báo lỗi thường (`VS0403`), đúng hợp đồng cũ với tham số **không** generic.
fn khop_nhan(
    c: &super::super::Checker<'_>,
    mau: &Type,
    that: &Type,
    gens: &[String],
    bang: &mut Vec<(String, Type)>,
) -> bool {
    match mau {
        Type::TypeRef { name, args } if args.is_empty() && gens.iter().any(|g| g == name) => {
            match bang.iter().find(|(n, _)| n == name) {
                Some((_, da)) => c.same(da, that),
                None => {
                    bang.push((name.clone(), that.clone()));
                    true
                }
            }
        }
        Type::List(a) => match that {
            Type::List(b) => khop_nhan(c, a, b, gens, bang),
            _ => false,
        },
        Type::Map(k, v) => match that {
            Type::Map(tk, tv) => khop_nhan(c, k, tk, gens, bang) && khop_nhan(c, v, tv, gens, bang),
            _ => false,
        },
        _ => c.same(mau, that),
    }
}

/// **R5c (VD-178)**: `x.f(a) ≡ std.<mod>.f(x, a)` khi **tham số đầu** của `f` có kiểu của `x`.
/// **VD-270**: tham số đầu generic (`list[T]`) được **hợp nhất** với kiểu nhận để buộc `T`,
/// rồi thay vào kiểu trả — nhờ đó `xs.windows(2)` có kiểu `list[list[int]]`, không còn `T` trần.
pub(crate) fn kiem_std_method(
    c: &mut super::super::Checker,
    recv: &Type,
    name: &str,
    args: &[vis_hir::hir::HExpr],
    span: vis_syntax::Span,
) -> Option<Type> {
    let m = match recv {
        Type::Str => "str",
        Type::List(_) => "list",
        Type::Map(..) => "map",
        _ => return None,
    };
    // **VD-270 (path.normalize)**: `s.normalize()` là sugar của `path.normalize`, không phải `str`.
    let m = vis_hir::stdlib::module_sugar(m, name).unwrap_or(m);
    let full = format!("{m}.{name}");
    let f = vis_types_stdlib_sig(&full)?;
    let gens: Vec<String> = (0..3)
        .map(|i| vis_hir::stdlib::ten_bien(i as u8).to_string())
        .collect();
    let mut bang: Vec<(String, Type)> = Vec::new();
    let want = f.params.first()?.sang_type();
    if !khop_nhan(c, &want, recv, &gens, &mut bang) {
        return None;
    }
    // **VD-270 (R5c arity)**: sugar **không** truyền `x` (đã là receiver) ⇒ số đối số phải bằng
    // `params.len() - 1`. Sai số ⇒ cùng `VS0401` như gọi module (`str.trim_matches`…), tại span
    // lời gọi — không để rơi xuống tầng chạy thành trap `VS0501`.
    let can = f.params.len().saturating_sub(1);
    if args.len() != can {
        // **ST-669 (VD-723)**: `replace(old,new,count)`/`find(sub,start)` kiểu Python.
        let goi_y = match (full.as_str(), args.len()) {
            ("str.replace", 3) => " — gợi ý: dùng `str.replace_n(s, cũ, mới, n)`",
            ("str.find", 2) => " — gợi ý: cắt trước bằng `str.slice` rồi `find`",
            _ => "",
        };
        c.diag(
            super::super::ARG_COUNT,
            format!("`{full}` cần {can} đối số, được {}{goi_y}", args.len()),
            span,
        );
    }
    for (i, a) in args.iter().enumerate() {
        // **ST-682 (VD-732)**: `sum_by`/`group_by` — lambda biết kiểu phần tử của list để
        // chối khoá sai tại `check` (không đợi trap `VS0501`).
        let ky_vong = f.params.get(i + 1);
        let ham = i == 0
            && matches!(
                ky_vong,
                Some(
                    vis_hir::stdlib::Ty::FnBool
                        | vis_hir::stdlib::Ty::FnKhoa
                        | vis_hir::stdlib::Ty::FnStr
                )
            );
        let mut ctx = false;
        if ham {
            if let Type::List(elem) = recv {
                if !elem.is_error_or_unknown() {
                    c.muc_tieu_lambda.push((**elem).clone());
                    ctx = true;
                }
            }
        }
        let at = c.kiem_expr(a);
        if ctx {
            c.muc_tieu_lambda.pop();
        }
        if let Some(mong) = ky_vong.filter(|_| ham) {
            super::builtin::kiem_lambda_ret(c, &full, mong, &at, a.span());
        }
        if let Some(p) = f.params.get(i + 1) {
            let pt = crate::tyck::thay_gen(&p.sang_type(), &bang);
            c.coerce_cuoi(a, &at, &pt, "đối số");
        }
    }
    Some(crate::tyck::thay_gen(&f.ret.sang_type(), &bang))
}

/// **VD-258** — hợp nhất một phần tử literal vào `acc` (có xử lý `Option`).
/// Literal `list`/`set`/`map` **không có biên nâng** plain → `T?`; trộn hai dạng ⇒ `VS0412`
/// thay vì để runtime giữ giá trị plain trong ô `T?`. `None` (`Option[{error}]`) nhường cho
/// vế có lõi cụ thể (cùng là `Option`).
pub(super) fn hop_ve_literal(
    c: &mut super::super::Checker,
    acc: &mut Type,
    e: &vis_hir::hir::HExpr,
    t: &Type,
    what: &str,
) {
    if acc.is_error_or_unknown() {
        *acc = t.clone();
        return;
    }
    let a_opt = acc.is_opt();
    let t_opt = t.is_opt();
    if a_opt != t_opt {
        c.diag(
            super::super::MISMATCH,
            format!(
                "{what}: không trộn `Option` và giá trị thường (`{}` và `{}`) — bọc `Some(…)` cho đồng nhất",
                c.show(acc),
                c.show(t)
            ),
            e.span(),
        );
        return;
    }
    if let Type::Opt(inner) = acc {
        if inner.is_error_or_unknown() {
            *acc = t.clone();
            return;
        }
    }
    if let Type::Opt(inner) = t {
        if inner.is_error_or_unknown() {
            return;
        }
    }
    if let Some(hop) = hop_nhat_la(acc, t) {
        *acc = hop;
        return;
    }
    c.coerce_e(e, t, acc, what);
}

/// **ST-514 #224(P)** — cờ provenance generic của một biểu thức: `true` khi giá trị
/// của nó suy ra từ biến mang tham số kiểu chưa giải (`gen_sym`). Thuần đọc (không
/// chẩn đoán/env), chỉ dùng để **gắn** cờ cho binding mới — lát #223 mới đọc cờ.
/// Match **không wildcard**: variant mới trong HIR sẽ gãy biên dịch tại đây.
impl<'a> super::super::Checker<'a> {
    pub(crate) fn expr_co_gen(&self, e: &HExpr) -> bool {
        match e {
            HExpr::Lit { .. }
            | HExpr::Lambda { .. }
            | HExpr::ChanNew { .. }
            | HExpr::CmdBlock { .. }
            | HExpr::Interp { .. }
            | HExpr::Error { .. } => false,
            HExpr::Var { sym, .. } => match sym {
                Some(id) => self.gen_sym.get(*id as usize).copied().unwrap_or(false),
                None => false,
            },
            HExpr::Bin { lhs, rhs, .. } => self.expr_co_gen(lhs) || self.expr_co_gen(rhs),
            HExpr::Un { expr, .. } => self.expr_co_gen(expr),
            HExpr::Call {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_co_gen(callee)
                    || args.iter().any(|a| self.expr_co_gen(a))
                    || named.iter().any(|(_, a)| self.expr_co_gen(a))
            }
            HExpr::Field { base, .. } => self.expr_co_gen(base),
            HExpr::Index { base, index, .. } => self.expr_co_gen(base) || self.expr_co_gen(index),
            HExpr::List { items, .. } | HExpr::Set { items, .. } => {
                items.iter().any(|a| self.expr_co_gen(a))
            }
            HExpr::Map { entries, .. } => entries
                .iter()
                .any(|(k, v)| self.expr_co_gen(k) || self.expr_co_gen(v)),
            HExpr::Record { fields, .. } => fields.iter().any(|(_, f)| self.expr_co_gen(f)),
            HExpr::EnumLit { args, .. } => args.iter().any(|a| self.expr_co_gen(a)),
            HExpr::Opt { value, .. } => match value {
                Some(v) => self.expr_co_gen(v),
                None => false,
            },
            HExpr::Try { expr, .. } => self.expr_co_gen(expr),
            HExpr::With { base, fields, .. } => {
                self.expr_co_gen(base) || fields.iter().any(|(_, f)| self.expr_co_gen(f))
            }
            HExpr::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_co_gen(cond)
                    || self.than_co_gen(then)
                    || elifs.iter().any(|(_, ss)| self.than_co_gen(ss))
                    || self.than_co_gen(else_)
            }
            HExpr::Match { subject, arms, .. } => {
                self.expr_co_gen(subject) || arms.iter().any(|a| self.than_co_gen(&a.body))
            }
            HExpr::Tuple { items, .. } => items.iter().any(|a| self.expr_co_gen(a)),
            HExpr::Ref { expr, .. } | HExpr::Await { expr, .. } => self.expr_co_gen(expr),
            HExpr::Spawn {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_co_gen(callee)
                    || args.iter().any(|a| self.expr_co_gen(a))
                    || named.iter().any(|(_, a)| self.expr_co_gen(a))
            }
        }
    }

    /// **#223 A1**: biểu thức "sinh từ container rỗng" (provenance đệ quy):
    /// literal rỗng và container toàn phần tử-rỗng là rỗng; `Var` đọc cờ `empty_sym`;
    /// `push` trên base rỗng giữ rỗng (assign `xs = xs.push(..)`); còn lại false.
    pub(crate) fn expr_rong_sym(&self, e: &HExpr) -> bool {
        match e {
            // `None` trần (Var tên "None", có thể mang sym builtin) tự xác định.
            HExpr::Var { name, .. } if name == "None" => true,
            HExpr::Var { sym, .. } => match sym {
                Some(id) => self.empty_sym.get(*id as usize).copied().unwrap_or(false),
                None => false,
            },
            HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
                items.iter().all(|a| self.expr_rong_sym(a))
            }
            HExpr::Map { entries, .. } => entries
                .iter()
                .all(|(k, v)| self.expr_rong_sym(k) && self.expr_rong_sym(v)),
            HExpr::Call {
                callee,
                args,
                named,
                ..
            } => {
                let la_push = matches!(
                    callee.as_ref(),
                    HExpr::Field { name, .. } if name == "push"
                );
                if la_push && args.len() == 1 && named.is_empty() {
                    if let HExpr::Field { base, .. } = callee.as_ref() {
                        return self.expr_rong_sym(base);
                    }
                }
                // **ST-517 #248 lát B**: phương thức giữ-rỗng trên base rỗng vẫn rỗng
                // (map/filter của [] là [], get/find/first/last của [] là None) ⇒
                // `Unknown` phần tử ở kết quả là vô hại, cổng được miễn.
                if let HExpr::Field { base, name, .. } = callee.as_ref() {
                    if matches!(
                        name.as_str(),
                        "get" | "map" | "filter" | "find" | "first" | "last"
                    ) {
                        return self.expr_rong_sym(base);
                    }
                }
                false
            }
            // `None` trần: giá trị tự nó xác định (không mang tải `{error}`) —
            // nhập vai `rong` để cổng #223 không bắn `[None]` vào `list[T?]` hợp lệ.
            HExpr::Opt { value, .. } => match value {
                Some(v) => self.expr_rong_sym(v),
                None => true,
            },
            HExpr::Try { expr, .. } => self.expr_rong_sym(expr),
            HExpr::Ref { expr, .. } | HExpr::Await { expr, .. } => self.expr_rong_sym(expr),
            HExpr::With { base, fields, .. } => {
                self.expr_rong_sym(base) && fields.iter().all(|(_, f)| self.expr_rong_sym(f))
            }
            HExpr::EnumLit { args, .. } => args.iter().all(|a| self.expr_rong_sym(a)),
            HExpr::Lit { .. }
            | HExpr::Bin { .. }
            | HExpr::Un { .. }
            | HExpr::Field { .. }
            | HExpr::Index { .. }
            | HExpr::Record { .. }
            | HExpr::If { .. }
            | HExpr::Match { .. }
            | HExpr::Lambda { .. }
            | HExpr::ChanNew { .. }
            | HExpr::Spawn { .. }
            | HExpr::CmdBlock { .. }
            | HExpr::Interp { .. }
            | HExpr::Error { .. } => false,
        }
    }

    pub(crate) fn stmt_co_gen(&self, s: &HStmt) -> bool {
        match s {
            HStmt::Expr(e) => self.expr_co_gen(e),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_co_gen(cond)
                    || self.than_co_gen(then)
                    || elifs.iter().any(|(_, ss)| self.than_co_gen(ss))
                    || else_.as_deref().is_some_and(|ss| self.than_co_gen(ss))
            }
            HStmt::Match { subject, arms, .. } => {
                self.expr_co_gen(subject) || arms.iter().any(|a| self.than_co_gen(&a.body))
            }
            HStmt::Scope { body, .. } | HStmt::Block { body, .. } => self.than_co_gen(body),
            HStmt::Let { .. }
            | HStmt::Var { .. }
            | HStmt::Assign { .. }
            | HStmt::For { .. }
            | HStmt::While { .. }
            | HStmt::Loop { .. }
            | HStmt::Return { .. }
            | HStmt::Break { .. }
            | HStmt::Continue { .. } => false,
        }
    }

    pub(crate) fn than_co_gen(&self, body: &[HStmt]) -> bool {
        body.last().is_some_and(|s| self.stmt_co_gen(s))
    }

    /// **#223 A1**: câu lệnh "sinh từ rỗng" theo **giá trị chảy ra** của nó
    /// (điểm khác `stmt_co_gen` ở phép nối: đuôi if/match là rỗng chỉ khi **mọi**
    /// nhánh đuôi đều rỗng — cổng cuối chỉ miễn trừ khi chắc chắn).
    pub(crate) fn stmt_rong_sym(&self, s: &HStmt) -> bool {
        match s {
            HStmt::Expr(e) => self.expr_rong_sym(e),
            HStmt::If {
                then, elifs, else_, ..
            } => {
                self.than_rong_sym(then)
                    && elifs.iter().all(|(_, ss)| self.than_rong_sym(ss))
                    && else_.as_deref().is_some_and(|ss| self.than_rong_sym(ss))
            }
            HStmt::Match { arms, .. } => arms.iter().all(|a| self.than_rong_sym(&a.body)),
            HStmt::Scope { body, .. } | HStmt::Block { body, .. } => self.than_rong_sym(body),
            HStmt::Let { .. }
            | HStmt::Var { .. }
            | HStmt::Assign { .. }
            | HStmt::For { .. }
            | HStmt::While { .. }
            | HStmt::Loop { .. }
            | HStmt::Return { .. }
            | HStmt::Break { .. }
            | HStmt::Continue { .. } => false,
        }
    }

    pub(crate) fn than_rong_sym(&self, body: &[HStmt]) -> bool {
        body.last().is_some_and(|s| self.stmt_rong_sym(s))
    }

    pub(crate) fn cond_co_gen(&self, c: &HCond) -> bool {
        match c {
            HCond::Expr(e) => self.expr_co_gen(e),
            HCond::Let { value, .. } => self.expr_co_gen(value),
        }
    }

    /// **ST-515 #242** — biểu thức có chứa biến trích `{error}` trần từ pattern
    /// chưa suy (`pat_err_sym`): bản sao cấu trúc của `expr_co_gen` với cờ riêng,
    /// thuần đọc (không chẩn đoán/env), chỉ dùng để gắn cờ cho binding mới và
    /// đọc ở cổng `kiem_kieu_cuoi` (vế trần). Match **không wildcard**.
    pub(crate) fn expr_pat_err(&self, e: &HExpr) -> bool {
        match e {
            HExpr::Lit { .. }
            | HExpr::Lambda { .. }
            | HExpr::ChanNew { .. }
            | HExpr::CmdBlock { .. }
            | HExpr::Interp { .. }
            | HExpr::Error { .. } => false,
            HExpr::Var { sym, .. } => match sym {
                Some(id) => self.pat_err_sym.get(*id as usize).copied().unwrap_or(false),
                None => false,
            },
            HExpr::Bin { lhs, rhs, .. } => self.expr_pat_err(lhs) || self.expr_pat_err(rhs),
            HExpr::Un { expr, .. } => self.expr_pat_err(expr),
            HExpr::Call {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_pat_err(callee)
                    || args.iter().any(|a| self.expr_pat_err(a))
                    || named.iter().any(|(_, a)| self.expr_pat_err(a))
            }
            HExpr::Field { base, .. } => self.expr_pat_err(base),
            HExpr::Index { base, index, .. } => self.expr_pat_err(base) || self.expr_pat_err(index),
            HExpr::List { items, .. } | HExpr::Set { items, .. } => {
                items.iter().any(|a| self.expr_pat_err(a))
            }
            HExpr::Map { entries, .. } => entries
                .iter()
                .any(|(k, v)| self.expr_pat_err(k) || self.expr_pat_err(v)),
            HExpr::Record { fields, .. } => fields.iter().any(|(_, f)| self.expr_pat_err(f)),
            HExpr::EnumLit { args, .. } => args.iter().any(|a| self.expr_pat_err(a)),
            HExpr::Opt { value, .. } => match value {
                Some(v) => self.expr_pat_err(v),
                None => false,
            },
            HExpr::Try { expr, .. } => self.expr_pat_err(expr),
            HExpr::With { base, fields, .. } => {
                self.expr_pat_err(base) || fields.iter().any(|(_, f)| self.expr_pat_err(f))
            }
            HExpr::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_pat_err(cond)
                    || self.than_pat_err(then)
                    || elifs.iter().any(|(_, ss)| self.than_pat_err(ss))
                    || self.than_pat_err(else_)
            }
            HExpr::Match { subject, arms, .. } => {
                self.expr_pat_err(subject) || arms.iter().any(|a| self.than_pat_err(&a.body))
            }
            HExpr::Tuple { items, .. } => items.iter().any(|a| self.expr_pat_err(a)),
            HExpr::Ref { expr, .. } | HExpr::Await { expr, .. } => self.expr_pat_err(expr),
            HExpr::Spawn {
                callee,
                args,
                named,
                ..
            } => {
                self.expr_pat_err(callee)
                    || args.iter().any(|a| self.expr_pat_err(a))
                    || named.iter().any(|(_, a)| self.expr_pat_err(a))
            }
        }
    }

    pub(crate) fn stmt_pat_err(&self, s: &HStmt) -> bool {
        match s {
            HStmt::Expr(e) => self.expr_pat_err(e),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                self.cond_pat_err(cond)
                    || self.than_pat_err(then)
                    || elifs.iter().any(|(_, ss)| self.than_pat_err(ss))
                    || else_.as_deref().is_some_and(|ss| self.than_pat_err(ss))
            }
            HStmt::Match { subject, arms, .. } => {
                self.expr_pat_err(subject) || arms.iter().any(|a| self.than_pat_err(&a.body))
            }
            HStmt::Scope { body, .. } | HStmt::Block { body, .. } => self.than_pat_err(body),
            HStmt::Let { .. }
            | HStmt::Var { .. }
            | HStmt::Assign { .. }
            | HStmt::For { .. }
            | HStmt::While { .. }
            | HStmt::Loop { .. }
            | HStmt::Return { .. }
            | HStmt::Break { .. }
            | HStmt::Continue { .. } => false,
        }
    }

    pub(crate) fn than_pat_err(&self, body: &[HStmt]) -> bool {
        body.last().is_some_and(|s| self.stmt_pat_err(s))
    }

    pub(crate) fn cond_pat_err(&self, c: &HCond) -> bool {
        match c {
            HCond::Expr(e) => self.expr_pat_err(e),
            HCond::Let { value, .. } => self.expr_pat_err(value),
        }
    }
}

/// **VD-258** — kiểu chung của dãy phần tử `list`/`set` (gọi từ `tyck/expr.rs`).
/// **ST-515 spike N (S1 §2.7)**: hợp nhất lá `{chua-suy}` với anh-em đã biết;
/// `{error}` giữ phía acc (E-REP thắng). `None` = khác hình thật (giữ đường diag cũ).
fn hop_nhat_la(a: &Type, b: &Type) -> Option<Type> {
    if a == b {
        return Some(a.clone());
    }
    match (a, b) {
        (Type::Unknown, _) => Some(b.clone()),
        (_, Type::Unknown) => Some(a.clone()),
        (Type::Error, _) => Some(a.clone()),
        (_, Type::Error) => Some(a.clone()),
        (Type::List(x), Type::List(y)) => Some(Type::List(Box::new(hop_nhat_la(x, y)?))),
        (Type::Set(x), Type::Set(y)) => Some(Type::Set(Box::new(hop_nhat_la(x, y)?))),
        (Type::Stream(x), Type::Stream(y)) => Some(Type::Stream(Box::new(hop_nhat_la(x, y)?))),
        (Type::Opt(x), Type::Opt(y)) => Some(Type::Opt(Box::new(hop_nhat_la(x, y)?))),
        (Type::Map(x1, x2), Type::Map(y1, y2)) => Some(Type::Map(
            Box::new(hop_nhat_la(x1, y1)?),
            Box::new(hop_nhat_la(x2, y2)?),
        )),
        (Type::Result(x1, x2), Type::Result(y1, y2)) => Some(Type::Result(
            Box::new(hop_nhat_la(x1, y1)?),
            Box::new(hop_nhat_la(x2, y2)?),
        )),
        (Type::Fn(p1, r1), Type::Fn(p2, r2)) if p1.len() == p2.len() => {
            let ps: Vec<Type> = p1
                .iter()
                .zip(p2.iter())
                .map(|(x, y)| hop_nhat_la(x, y))
                .collect::<Option<Vec<_>>>()?;
            Some(Type::Fn(
                ps.into_boxed_slice(),
                Box::new(hop_nhat_la(r1, r2)?),
            ))
        }
        (Type::TypeRef { name: n1, args: a1 }, Type::TypeRef { name: n2, args: a2 })
            if n1 == n2 && a1.len() == a2.len() =>
        {
            let args: Vec<Type> = a1
                .iter()
                .zip(a2.iter())
                .map(|(x, y)| hop_nhat_la(x, y))
                .collect::<Option<Vec<_>>>()?;
            Some(Type::TypeRef {
                name: n1.clone(),
                args,
            })
        }
        _ => None,
    }
}

pub(super) fn unify_all(
    c: &mut super::super::Checker,
    items: &[vis_hir::hir::HExpr],
    what: &str,
    _span: vis_syntax::Span,
) -> Type {
    let mut acc = Type::Error;
    for (i, it) in items.iter().enumerate() {
        let t = c.kiem_expr(it);
        if i == 0 {
            acc = t;
            continue;
        }
        hop_ve_literal(c, &mut acc, it, &t, what);
    }
    acc
}

/// **VD-258** — hợp nhất hai nhánh `if`/`match`; `None` trần (`Opt[{error}]`) với nhánh thường
/// cho `T?` để `fn f() -> int: if c: 1 else: None` bị từ chối ở biên return.
pub(super) fn unify_branch(
    c: &mut super::super::Checker,
    acc: &mut Type,
    t: &Type,
    span: vis_syntax::Span,
) {
    if matches!(acc, Type::Error | Type::Unknown) {
        *acc = t.clone();
        return;
    }
    // **VD-241 §6/B-A (A0, 2026-11-19)** — `Never` khớp mọi kiểu; một nhánh toàn `return`/di
    // không bao giờ ép bên kia.
    if matches!(t, Type::Error)
        || matches!(t, Type::Unknown)
        || matches!(t, Type::Never)
        || c.same(acc, t)
    {
        return;
    }
    if matches!(acc, Type::Never) {
        *acc = t.clone();
        return;
    }
    if let Type::Opt(inner) = t {
        if !matches!(acc, Type::Opt(_)) {
            // `None` (`Opt[{error}]`) hoặc nhánh `Some(…)` gặp nhánh thường: kiểu chung là `T?`;
            // runtime nâng nhánh thường (`than::do_if`/`do_match` + `lift_opt`).
            if inner.is_error_or_unknown() || c.same(acc, inner) {
                *acc = Type::Opt(Box::new(acc.clone()));
                return;
            }
        }
    }
    if let Type::Opt(inner) = acc {
        if c.same(inner, t) {
            return;
        }
    }
    if let Some(hop) = hop_nhat_la(acc, t) {
        *acc = hop;
        return;
    }
    let msg = format!("hai nhánh khác kiểu: `{}` và `{}`", c.show(acc), c.show(t));
    c.diag(super::super::MISMATCH, msg, span);
}

/// **VD-267** — chữ ký **builtin trần** (`stdlib::BUILTIN_FUNCS`): `panic(str|Error) -> never`.
/// Trả `None` nếu `name` không có trong bảng (để `kiem_builtin` xử lý các builtin cũ).
pub(super) fn kiem_builtin_sig(
    c: &mut super::super::Checker<'_>,
    name: &str,
    args: &[vis_hir::hir::HExpr],
    span: vis_syntax::Span,
) -> Option<Type> {
    let sig = vis_hir::stdlib::sig_builtin(name)?;
    let mut tys = Vec::with_capacity(args.len());
    for a in args {
        tys.push(c.kiem_expr(a));
    }
    if tys.len() != sig.so_doi() {
        c.diag(
            super::super::ARG_COUNT,
            format!("`{name}` cần {} đối số, được {}", sig.so_doi(), tys.len()),
            span,
        );
        return Some(sig.ret.sang_type());
    }
    if let Some(t) = tys.first() {
        // Thiết kế §6.4: `panic(err)` nhận `E: Error`; `Ty` không có union nên nhận diện
        // bản ghi dựng sẵn `Error` ở đây (cùng `RecId(0)` ở mọi bảng).
        let la_error = match t {
            Type::Record(id) => c.types.rec(*id).and_then(|r| r.name.as_deref()) == Some("Error"),
            _ => false,
        };
        if !matches!(t, Type::Str | Type::Error) && !la_error {
            c.diag(
                super::super::MISMATCH,
                format!("`{name}` cần `str` hoặc `Error`, được `{}`", c.show(t)),
                args[0].span(),
            );
        }
    }
    Some(sig.ret.sang_type())
}

/// **VD-258** — kiểm trường của literal/dựng bản ghi theo `Type::Record(id)`:
/// sai kiểu ⇒ `VS0412` (kèm VD-238 cho `None`), trường lạ ⇒ `VS0403`, thiếu trường bắt buộc
/// (HIR dựng tay) ⇒ `VS0412`.
pub(super) fn kiem_truong_ban_ghi(
    c: &mut super::super::Checker,
    fields: &[(String, vis_hir::hir::HExpr)],
    ty: &Type,
) {
    let Type::Record(id) = ty else {
        for (_, v) in fields {
            let _ = c.kiem_expr(v);
        }
        return;
    };
    for (n, v) in fields {
        let vt = c.kiem_expr(v);
        match c.types.field(*id, n) {
            Some(f) => {
                let want = f.ty.clone();
                c.coerce_cuoi(v, &vt, &want, "trường bản ghi");
            }
            None => c.diag(
                super::super::NO_FIELD,
                format!("bản ghi `{}` không có trường `{n}` (VD-43 #6)", c.show(ty)),
                v.span(),
            ),
        }
    }
    if let Some(def) = c.types.rec(*id).cloned() {
        for f in &def.fields {
            if !f.has_default && !fields.iter().any(|(n, _)| n == &f.name) {
                c.diag(
                    super::super::MISMATCH,
                    format!(
                        "thiếu trường bắt buộc `{}` của bản ghi `{}`",
                        f.name,
                        c.show(ty)
                    ),
                    f.span,
                );
            }
        }
    }
}

/// **VD-260** — tên `HExpr::Var{sym:None}` được miễn `VS0301`: tên dựng sẵn, module `std`,
/// tiền tố module của đơn vị biên dịch, hoặc tên kiểu dùng làm tiền tố ctor (`Json.Arr(…)`).
pub(super) fn ten_duoc_mien(c: &super::super::Checker<'_>, name: &str) -> bool {
    if name == "std" || name.starts_with("std.") || name.starts_with("exec.") {
        return true;
    }
    if crate::lower::BUILTIN_VALUE_NAMES.contains(&name) {
        return true;
    }
    if vis_hir::stdlib::MODULES.contains(&name) {
        return true;
    }
    if matches!(
        name,
        "assert"
            | "sort_by"
            | "get"
            | "select"
            | "where"
            | "each"
            | "chan"
            | "render"
            | "ls"
            | "open"
            | "count"
            | "first"
            | "pass"
            | "collect"
            | "Option"
            | "Result"
    ) {
        return true;
    }
    if Type::builtin(name).is_some()
        || c.types.find_rec_base(name).is_some()
        || c.types.find_enum_base(name).is_some()
    {
        return true;
    }
    c.symbols.mods.iter().any(|m| m.name == name)
}

/// **VD-260** — gọi/dựng bản ghi: chỉ nhận **trường có tên**; `U(1)`/`U()` bị từ chối tĩnh.
pub(super) fn kiem_goi_ban_ghi(
    c: &mut super::super::Checker<'_>,
    id: vis_hir::ty::RecId,
    args: &[vis_hir::hir::HExpr],
    named: &[(String, vis_hir::hir::HExpr)],
    span: vis_syntax::Span,
) {
    if !args.is_empty() {
        c.diag(
            super::super::MISMATCH,
            format!(
                "dựng bản ghi `{}` cần trường có tên — không nhận đối số vị trí (VD-260)",
                c.show(&Type::Record(id))
            ),
            span,
        );
        for a in args {
            let _ = c.kiem_expr(a);
        }
        for (n, a) in named {
            let at = c.kiem_expr(a);
            if let Some(f) = c.types.field(id, n) {
                let want = f.ty.clone();
                c.coerce(&at, &want, a.span(), "trường bản ghi");
            } else {
                c.diag(
                    super::super::NO_FIELD,
                    format!("bản ghi không có trường `{n}`"),
                    a.span(),
                );
            }
        }
    } else if named.is_empty() {
        let ten = c.show(&Type::Record(id));
        c.diag(
            super::super::MISMATCH,
            format!("dựng bản ghi `{ten}` thiếu trường — cần `{ten}(trường: giá trị, …)` (VD-260)"),
            span,
        );
    } else {
        kiem_truong_ban_ghi(c, named, &Type::Record(id));
    }
}

/// **VD-260** — `with` trùng trường không được lặng lẽ last-wins.
pub(super) fn kiem_with_trung(
    c: &mut super::super::Checker<'_>,
    fields: &[(String, vis_hir::hir::HExpr)],
    span: vis_syntax::Span,
) {
    let mut da_thay: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for (n, _) in fields {
        if !da_thay.insert(n.as_str()) {
            c.diag(
                super::super::MISMATCH,
                format!("`with`: trường `{n}` xuất hiện nhiều lần (VD-260)"),
                span,
            );
        }
    }
}

/// Tách riêng để `phu.rs` không phải `use` cả crate `stdlib` ở đầu tệp.
fn vis_types_stdlib_sig(name: &str) -> Option<&'static vis_hir::stdlib::StdFn> {
    vis_hir::stdlib::sig_of(name)
}

/// **ST-72 (VD-106)**: kiểu quyền `cap[...]` — chuyển từ `expr.rs` để giữ R1.
pub(super) fn la_cap(t: &Type) -> bool {
    matches!(t, Type::TypeRef { name, .. } if name == "cap")
}
