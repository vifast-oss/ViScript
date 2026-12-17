// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — suy kiểu thân/pattern tách cơ cấu từ `codegen/than.rs`.
use super::*;

pub(crate) fn la_error(t: &Type) -> bool {
    matches!(t, Type::Error | Type::Unknown)
}

/// **VD-260** — `sym` hàm thường/phương thức `impl` → kiểu trả về. `HExpr::Call` chỉ có `sym`
/// của callee nên codegen cần bảng này để suy lớp Option của lời gọi (`f() -> int?`).
pub(crate) fn collect_fn_rets(hir: &Hir) -> HashMap<u32, Type> {
    let mut m = HashMap::new();
    for it in &hir.items {
        match it {
            HItem::Fn(f) => {
                m.insert(f.sym, f.ret.clone());
            }
            HItem::Impl(i) => {
                for meth in &i.methods {
                    m.insert(meth.sym, meth.ret.clone());
                }
            }
            _ => {}
        }
    }
    m
}

/// **VD-265** — bảng kiểu trả phương thức người dùng; kèm `TypeTable` (nếu có) để thay generic
/// cho instantiation. Tách hàm để `Gen` khởi tạo một dòng và giữ `codegen.rs` ≤ R1.
pub(crate) fn collect_mret(hir: &Hir, types: Option<&vis_hir::TypeTable>) -> MethodRet {
    types
        .map(|t| MethodRet::from_hir_voi_bang(hir, t))
        .unwrap_or_else(|| MethodRet::from_hir(hir))
}

/// **VD-265** — gọi [`do_match`] với các bảng của `Gen` (một dòng ở `codegen.rs`, giữ R1).
pub(crate) fn do_match_emit(g: &Gen, arms: &[vis_hir::hir::HArm]) -> (usize, usize) {
    do_match(arms, &g.sym_ty, &g.rec_fields, &g.fn_rets, &g.mret)
}

/// **VD-264** — số nút `Error` trong một kiểu (đệ quy). Dùng để chọn giữa kiểu lower và kiểu
/// suy từ phần tử: kiểu suy chỉ thắng khi **ít lỗi hơn** (không đổi kiểu đã biết đầy đủ).
pub(crate) fn so_loi(t: &Type) -> usize {
    match t {
        Type::Error | Type::Unknown => 1,
        Type::Opt(x) | Type::List(x) | Type::Set(x) => so_loi(x),
        Type::Map(k, v) | Type::Result(k, v) => so_loi(k) + so_loi(v),
        Type::TypeRef { args, .. } => args.iter().map(so_loi).sum(),
        Type::Fn(params, ret) => params.iter().map(so_loi).sum::<usize>() + so_loi(ret),
        _ => 0,
    }
}

/// **VD-264** — thay `a` bằng kiểu suy `s` khi `a` là `Error` (giữ hành vi VD-260) hoặc `s`
/// có **ít nút `Error` hơn** (suy sâu hơn mà không đổi kiểu đã biết đầy đủ).
pub(crate) fn chon_kieu(a: &mut Type, s: Type) {
    if la_error(a) || so_loi(&s) < so_loi(a) {
        *a = s;
    }
}

/// **VD-260** — kiểu của giá trị cuối một khối (`None` = khối không cho giá trị).
pub(crate) fn infer_than(
    sts: &[HStmt],
    sym: &HashMap<u32, Type>,
    fn_rets: &HashMap<u32, Type>,
    mret: &MethodRet,
    rec_fields: &HashMap<(u32, String), Type>,
) -> Option<Type> {
    match sts.last()? {
        HStmt::Expr(e) => infer_ty(e, sym, fn_rets, mret, rec_fields),
        HStmt::If {
            then, elifs, else_, ..
        } => infer_if(
            then,
            elifs,
            else_.as_deref(),
            sym,
            fn_rets,
            mret,
            rec_fields,
        ),
        HStmt::Match { arms, .. } => infer_match(arms, sym, fn_rets, mret, rec_fields),
        HStmt::Block { body, .. } | HStmt::Scope { body, .. } => {
            infer_than(body, sym, fn_rets, mret, rec_fields)
        }
        HStmt::Return { .. } | HStmt::Break { .. } | HStmt::Continue { .. } => None,
        _ => None,
    }
}

/// **VD-260** — chọn kiểu nhánh có **nhiều lớp Option nhất** (hoà ⇒ nhánh sau; chỉ độ sâu
/// được dùng). Checker đã chấp nhận chương trình nên không cần hợp nhất đầy đủ ở đây.
///
/// **VD-269**: ưu tiên nhánh **ít `{error}` hơn** (vd `Some(U(…))`/`U(…)` vs `None` ⇒ lấy
/// `U`, không lấy `Option[{error}]`) rồi **nâng** lên đủ độ sâu `Option` của nhánh sâu nhất —
/// đúng biên nâng nhánh VD-258. Nhờ vậy codegen phân giải được phương thức của `recv?.m(…)`.
pub(crate) fn hop_nhanh(ds: Vec<Type>) -> Option<Type> {
    let max = ds.iter().map(opt_depth).max()?;
    let mut best: Option<Type> = None;
    let mut it_loi = usize::MAX;
    for t in ds {
        let loi = so_loi(&t);
        if loi <= it_loi {
            it_loi = loi;
            best = Some(t);
        }
    }
    let mut t = best?;
    while opt_depth(&t) < max {
        t = Type::Opt(Box::new(t));
    }
    Some(t)
}

pub(crate) fn infer_if(
    then: &[HStmt],
    elifs: &[(HCond, Vec<HStmt>)],
    else_: Option<&[HStmt]>,
    sym: &HashMap<u32, Type>,
    fn_rets: &HashMap<u32, Type>,
    mret: &MethodRet,
    rec_fields: &HashMap<(u32, String), Type>,
) -> Option<Type> {
    let else_ = else_?;
    let mut ds = Vec::new();
    for body in std::iter::once(then)
        .chain(elifs.iter().map(|(_, b)| b.as_slice()))
        .chain(std::iter::once(else_))
    {
        if let Some(t) = infer_than(body, sym, fn_rets, mret, rec_fields) {
            ds.push(t);
        }
    }
    hop_nhanh(ds)
}

pub(crate) fn infer_match(
    arms: &[vis_hir::hir::HArm],
    sym: &HashMap<u32, Type>,
    fn_rets: &HashMap<u32, Type>,
    mret: &MethodRet,
    rec_fields: &HashMap<(u32, String), Type>,
) -> Option<Type> {
    let ds: Vec<Type> = arms
        .iter()
        .filter_map(|a| infer_than(&a.body, sym, fn_rets, mret, rec_fields))
        .collect();
    hop_nhanh(ds)
}

/// **VD-264** — kiểu phần tử của biểu thức `for` (mirror checker `elem_of_iter`).
pub(crate) fn elem_of_iter_ty(t: &Type) -> Option<Type> {
    match t {
        Type::List(x) | Type::Set(x) | Type::Stream(x) => Some((**x).clone()),
        Type::Map(k, v) => Some(Type::TypeRef {
            name: "tuple".into(),
            args: vec![(**k).clone(), (**v).clone()],
        }),
        Type::Str => Some(Type::Char),
        Type::TypeRef { name, args } if name == "range" => {
            Some(args.first().cloned().unwrap_or(Type::Int))
        }
        _ => None,
    }
}

/// **VD-263** — bind biến của `if let` / `elif let` theo kiểu giá trị vế phải (nếu biết).
pub(crate) fn bind_cond_let(
    c: &HCond,
    sym: &mut HashMap<u32, Type>,
    fn_rets: &HashMap<u32, Type>,
    mret: &MethodRet,
    rec_fields: &HashMap<(u32, String), Type>,
    enum_fields: &HashMap<(u32, String, usize), Type>,
) {
    if let HCond::Let { pat, value, .. } = c {
        if let Some(t) = infer_ty(value, sym, fn_rets, mret, rec_fields) {
            bind_pat_ty(pat, &t, sym, rec_fields, enum_fields);
        }
    }
}

/// **ST-248 / VD-260** — đi khối câu lệnh để gom kiểu biến không có annotation (vd
/// `var u = U(…)`/`var u = pick(true)` ⇒ `u: Record(U)`) và biến bind trong pattern
/// (`match`/`if let`/`for`). Chỉ đọc cấu trúc HIR, không gọi mã người dùng (VD-242 §3.4).
pub(crate) fn walk_stmts(
    sts: &[HStmt],
    sym: &mut HashMap<u32, Type>,
    fn_rets: &HashMap<u32, Type>,
    mret: &MethodRet,
    rec_fields: &HashMap<(u32, String), Type>,
    enum_fields: &HashMap<(u32, String, usize), Type>,
) {
    for s in sts {
        match s {
            HStmt::Var {
                sym: id, ty, init, ..
            } => {
                // **VD-260**: annotation `Error` (không có/không phân giải) vẫn cho phép suy
                // từ initializer — trước đây chỉ `ty.is_none()` nên `var` thiếu kiểu bị bỏ.
                let t = ty
                    .clone()
                    .filter(|t| !la_error(t))
                    .or_else(|| infer_ty(init, sym, fn_rets, mret, rec_fields));
                if let Some(t) = t {
                    sym.insert(*id, t);
                }
            }
            HStmt::Let { pat, ty, init, .. } => {
                // **VD-258**: annotation của `let` (`let u: U? = …`) trước đây không vào
                // `sym_ty` (chỉ `var`/tham số có), nên `u?.f` không biết kiểu field để lift.
                let t = ty
                    .clone()
                    .filter(|t| !la_error(t))
                    .or_else(|| infer_ty(init, sym, fn_rets, mret, rec_fields));
                if let Some(t) = t {
                    bind_pat_ty(pat, &t, sym, rec_fields, enum_fields);
                }
            }
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                ..
            } => {
                bind_cond_let(cond, sym, fn_rets, mret, rec_fields, enum_fields);
                walk_stmts(then, sym, fn_rets, mret, rec_fields, enum_fields);
                for (c, b) in elifs {
                    bind_cond_let(c, sym, fn_rets, mret, rec_fields, enum_fields);
                    walk_stmts(b, sym, fn_rets, mret, rec_fields, enum_fields);
                }
                if let Some(b) = else_ {
                    walk_stmts(b, sym, fn_rets, mret, rec_fields, enum_fields);
                }
            }
            HStmt::For {
                pat, iter, body, ..
            } => {
                // **VD-260**: biến vòng lặp lấy kiểu phần tử của list (nếu biết).
                // **VD-264**: dùng `elem_of_iter` như checker (list/map/str/range) — trước đây
                // truyền **cả** kiểu iter nên pattern tuple/ctor trong `for` mất kiểu.
                if let Some(t) =
                    infer_ty(iter, sym, fn_rets, mret, rec_fields).and_then(|t| elem_of_iter_ty(&t))
                {
                    bind_pat_ty(pat, &t, sym, rec_fields, enum_fields);
                }
                walk_stmts(body, sym, fn_rets, mret, rec_fields, enum_fields);
            }
            HStmt::While { cond, body, .. } => {
                // **VD-264**: `while let Some(x) = …` — biến của pattern phải có kiểu tĩnh
                // trong thân như `if let` (interp/codegen cùng luật).
                bind_cond_let(cond, sym, fn_rets, mret, rec_fields, enum_fields);
                walk_stmts(body, sym, fn_rets, mret, rec_fields, enum_fields);
            }
            HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
                walk_stmts(body, sym, fn_rets, mret, rec_fields, enum_fields)
            }
            HStmt::Match { subject, arms, .. } => {
                // **VD-263**: biến bind trong arm (`Some(u)`, `[u]`, `{f}`, ctor enum) lấy
                // kiểu từ chủ thể — trước đây arm chỉ được đi thân, không bind kiểu.
                let subj = infer_ty(subject, sym, fn_rets, mret, rec_fields);
                for a in arms {
                    if let Some(t) = &subj {
                        bind_pat_ty(&a.pat, t, sym, rec_fields, enum_fields);
                    }
                    walk_stmts(&a.body, sym, fn_rets, mret, rec_fields, enum_fields);
                }
            }
            _ => {}
        }
    }
}

/// **ST-248 / VD-260** — `sym` → kiểu đầy đủ = annotation + kiểu suy từ initializer (mirror
/// interp). `self` trong method `impl` lấy kiểu bản ghi của `impl` (kể cả khi không annot).
pub(crate) fn collect_sym_tys(
    hir: &Hir,
    symbols: &Symbols,
    types: Option<&vis_hir::TypeTable>,
) -> HashMap<u32, Type> {
    let mut m: HashMap<u32, Type> = crate::util::sym_annot_map(symbols)
        .into_iter()
        .filter(|(_, t)| !la_error(t))
        .collect();
    let fn_rets = collect_fn_rets(hir);
    let mret = types
        .map(|t| MethodRet::from_hir_voi_bang(hir, t))
        .unwrap_or_else(|| MethodRet::from_hir(hir));
    let rec_fields = collect_rec_fields(hir, types);
    let enum_fields = collect_enum_fields(hir, types);
    // `self` của `impl U` có kiểu `U` dù tham số không annot (lowering để `Error`).
    for it in &hir.items {
        if let HItem::Impl(i) = it {
            if la_error(&i.ty) {
                continue;
            }
            for meth in &i.methods {
                for p in &meth.params {
                    if p.is_self {
                        m.insert(p.sym, i.ty.clone());
                    }
                }
            }
        }
    }
    walk_stmts(
        &hir.stmts,
        &mut m,
        &fn_rets,
        &mret,
        &rec_fields,
        &enum_fields,
    );
    for it in &hir.items {
        match it {
            HItem::Fn(f) => walk_stmts(&f.body, &mut m, &fn_rets, &mret, &rec_fields, &enum_fields),
            HItem::Impl(i) => {
                for meth in &i.methods {
                    walk_stmts(
                        &meth.body,
                        &mut m,
                        &fn_rets,
                        &mret,
                        &rec_fields,
                        &enum_fields,
                    );
                }
            }
            _ => {}
        }
    }
    m
}

/// Số lớp `Opt` của một **đích kiểu** — đếm từ ngoài vào (mirror vis-interp `opt_depth_ty`).
pub(crate) fn opt_depth(t: &vis_hir::Type) -> usize {
    let mut d = 0;
    let mut cur = t;
    while let vis_hir::Type::Opt(inner) = cur {
        d += 1;
        cur = inner;
    }
    d
}
