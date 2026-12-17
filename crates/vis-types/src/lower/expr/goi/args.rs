// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — lower tham số lời gọi tách cơ cấu từ `lower/expr/goi.rs`.
use super::*;

impl<'a> Lowerer<'a> {
    /// (đối số vị trí, đối số có tên) từ node `Args`.
    pub(crate) fn lower_args(&mut self, args: &Node) -> (Vec<HExpr>, Vec<(String, HExpr)>) {
        let mut positional = Vec::new();
        let mut named = Vec::new();
        for e in args.children() {
            match e.kind {
                NodeKind::NamedArg => {
                    let name = self.decl_name(e).unwrap_or_default();
                    let value = e
                        .children()
                        .next()
                        .map(|c| self.lower_expr(c))
                        // **ST-783**: `--desc` (cờ không giá trị) = `true` — trước đây hạ
                        // `{error}` im lặng nên `check` xanh còn hai engine lỗi khác nhau.
                        .unwrap_or_else(|| HExpr::Lit {
                            lit: Lit {
                                kind: LitKind::Bool,
                                text: "true".to_string(),
                            },
                            ty: Type::Bool,
                            span: e.span,
                        });
                    named.push((name, value));
                }
                _ => positional.push(self.lower_expr(e)),
            }
        }
        (positional, named)
    }

    /// **VD-263** — như [`Lowerer::lower_args`] nhưng truyền **kiểu mong đợi** của tham số
    /// (`Some(x)` dưới annot `T?`, đối số biến thể/trường của instantiation) xuống từng biểu thức.
    pub(crate) fn lower_args_expect(
        &mut self,
        args: &Node,
        callee: &HExpr,
        expect: Option<&Type>,
    ) -> (Vec<HExpr>, Vec<(String, HExpr)>) {
        let (pos_expect, named_expect) = self.expect_call_args(callee, expect);
        let mut positional = Vec::new();
        let mut named = Vec::new();
        let mut named_idx = 0usize;
        for e in args.children() {
            match e.kind {
                NodeKind::NamedArg => {
                    let name = self.decl_name(e).unwrap_or_default();
                    // **ST-514 lát 2 (iv)**: biến kiểu `Fn` không mang tên tham số
                    // (`Type::Fn`) nên `named_expect` rỗng; runtime gắn named theo
                    // thứ tự xuất hiện ⇒ expect theo đúng thứ tự đó để literal
                    // int→float được viết lại. Nguồn có tên thật giữ nguyên.
                    let want = named_expect
                        .iter()
                        .find(|(n, _)| n == &name)
                        .map(|(_, t)| t.clone())
                        .or_else(|| {
                            if named_expect.is_empty() {
                                pos_expect.get(named_idx).cloned()
                            } else {
                                None
                            }
                        });
                    named_idx += 1;
                    let value = e
                        .children()
                        .next()
                        .map(|c| self.lower_expr_as(c, want))
                        // **ST-783**: cờ `--ten` không giá trị = `true` (xem `lower_args`).
                        .unwrap_or_else(|| HExpr::Lit {
                            lit: Lit {
                                kind: LitKind::Bool,
                                text: "true".to_string(),
                            },
                            ty: Type::Bool,
                            span: e.span,
                        });
                    named.push((name, value));
                }
                _ => {
                    let want = pos_expect.get(positional.len()).cloned();
                    positional.push(self.lower_expr_as(e, want));
                }
            }
        }
        (positional, named)
    }

    pub(crate) fn expect_call_args(
        &self,
        callee: &HExpr,
        expect: Option<&Type>,
    ) -> (Vec<Type>, Vec<(String, Type)>) {
        // **VD-263**: chữ ký hàm đã hạ (`fn f(b: Box[int?])`) là kiểu mong đợi của đối số.
        // **VD-265**: pre-pass nạp **mọi** chữ ký (hàm khai sau call-site), kiểu `fn(…)` của
        // biến (giá trị hàm/closure), và chữ ký phương thức `impl` khi bên nhận có kiểu tĩnh.
        let (mut pos, named) = match callee {
            HExpr::Var {
                name: vname,
                sym: Some(id),
                ..
            } => match self.fn_params.get(id) {
                Some(ps) => (
                    ps.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>(),
                    ps.clone(),
                ),
                None => match self.type_env.get(id) {
                    Some(Type::Fn(ps, _)) => (ps.to_vec(), Vec::new()),
                    _ => {
                        // **ST-514 lát 2 (a)-1**: ctor chưa annot (kể cả khai trước
                        // `type`) — fallback khung trường non-generic từ pre-pass.
                        // Chỉ khi callee là chính item kiểu (Item), không phải biến thường.
                        let la_item = self
                            .symbols
                            .get(*id)
                            .is_some_and(|sy| sy.kind == SymKind::Item);
                        let ctor_named = if la_item {
                            self.rec_names
                                .iter()
                                .find(|(n, _)| n == vname)
                                .and_then(|(_, rid)| self.tbl.rec(*rid))
                                .map(|d| {
                                    d.fields
                                        .iter()
                                        .map(|f| (f.name.clone(), f.ty.clone()))
                                        .collect::<Vec<_>>()
                                })
                                .unwrap_or_default()
                        } else {
                            Vec::new()
                        };
                        (Vec::new(), ctor_named)
                    }
                },
            },
            HExpr::Lambda { params, .. } => (
                params.iter().map(|p| p.ty.clone()).collect(),
                params
                    .iter()
                    .map(|p| (p.name.clone(), p.ty.clone()))
                    .collect(),
            ),
            HExpr::Field {
                base,
                name,
                optional: false,
                ..
            } => match self.tham_so_phuong_thuc(base, name) {
                Some(ps) => {
                    // `fn_params` của phương thức có `self` đầu; đối số call-site **không** có.
                    let ps: &[(String, Type)] = if ps.first().is_some_and(|(n, _)| n == "self") {
                        &ps[1..]
                    } else {
                        &ps[..]
                    };
                    (ps.iter().map(|(_, t)| t.clone()).collect(), ps.to_vec())
                }
                None => {
                    // **ST-514 lambda-expect tổng hợp HOF**: receiver `list[elem]`
                    // với 6 list-method lõi ⇒ đối số lambda nhận Fn([elem], {error}).
                    let hof = if matches!(
                        name.as_str(),
                        "map" | "filter" | "each" | "any" | "all" | "find"
                    ) {
                        match self.kieu_item_ha(base) {
                            Some(Type::List(e)) => Some(*e),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    match hof {
                        Some(elem) => (
                            vec![Type::Fn(
                                vec![elem].into_boxed_slice(),
                                Box::new(Type::Error),
                            )],
                            Vec::new(),
                        ),
                        None => (Vec::new(), Vec::new()),
                    }
                }
            },
            _ => (Vec::new(), Vec::new()),
        };
        let Some(expect) = expect else {
            return (pos, named);
        };
        if let HExpr::Var { name, .. } = callee {
            match (name.as_str(), expect) {
                ("Some", Type::Opt(inner)) => {
                    return (vec![(**inner).clone()], Vec::new());
                }
                ("Ok", Type::Result(ok, _)) => {
                    return (vec![(**ok).clone()], Vec::new());
                }
                ("Err", Type::Result(_, err)) => {
                    return (vec![(**err).clone()], Vec::new());
                }
                _ => {}
            }
        }
        // Ctor trực tiếp dưới `T?`/`T??` vẫn dựng kiểu **lõi** trước khi biên annot nâng.
        match bo_opt(expect) {
            Type::Enum(inst) => {
                // **ST-514 lát 2 (mở enum gốc)**: expect là enum gốc (không phải
                // instantiation) cũng cấp trường biến thể làm expect đối số.
                let ten_inst = match self.tbl.enum_inst_of(*inst) {
                    Some((n, _)) => n.clone(),
                    None => match self.tbl.enum_def(*inst) {
                        Some(d) => d.name.clone(),
                        None => return (pos, named),
                    },
                };
                let variant = match callee {
                    HExpr::Var { name, .. } => Some(name.as_str()),
                    HExpr::Field { base, name, .. } => match &**base {
                        HExpr::Var { name: en, .. } if en == &ten_inst => Some(name.as_str()),
                        _ => None,
                    },
                    _ => None,
                };
                let Some(v) = variant else {
                    return (pos, named);
                };
                if let Some(vd) = self.tbl.variant(*inst, v) {
                    pos = vd.fields.iter().map(|f| f.ty.clone()).collect();
                }
            }
            Type::Record(inst) => {
                let HExpr::Var { name, .. } = callee else {
                    return (pos, named);
                };
                let Some((base, _)) = self.tbl.rec_inst_of(*inst) else {
                    return (pos, named);
                };
                if base == name {
                    if let Some(r) = self.tbl.rec(*inst) {
                        return (
                            Vec::new(),
                            r.fields
                                .iter()
                                .map(|f| (f.name.clone(), f.ty.clone()))
                                .collect(),
                        );
                    }
                }
            }
            _ => {}
        }
        (pos, named)
    }
}
