// SPDX-License-Identifier: MIT OR Apache-2.0
//! Gán kiểu cho binding trong pattern + kiểm literal/ctor khớp chủ thể — tách khỏi `pat.rs` ở
//! `ST-317b`.

use std::collections::BTreeSet;

use vis_syntax::Span;

use vis_hir::hir::HPat;
use vis_hir::ty::Type;

use super::phu::cap_dau;
use crate::tyck::{ty_chua_gen, Checker, ARG_COUNT, MISMATCH, NO_FIELD};

impl<'a> Checker<'a> {
    /// Gán kiểu cho các tên trong pattern; kiểm literal/ctor khớp `subj`.
    pub(crate) fn bind_pat(&mut self, pat: &HPat, subj: &Type) {
        self.bind_pat_go(pat, subj, false);
    }

    /// **ST-515 #242**: `trong_cau_truc` = pattern con nằm trong một pattern cấu
    /// trúc đã khớp (ctor/tuple/list/record) — chỉ lá ở trong mới gắn cờ trích
    /// `{error}`; bind trần ở gốc (vd `let v = r?` khi `r?` đã báo lỗi) không
    /// gắn, tránh chẩn đoán kép trên chương trình đã lỗi (R6).
    fn bind_pat_go(&mut self, pat: &HPat, subj: &Type, trong_cau_truc: bool) {
        match pat {
            HPat::Wild { .. } => {}
            HPat::Rest { .. } => {}
            HPat::Bind { sym, .. } => {
                self.set_ty(*sym, subj.clone());
                // **ST-515 #242**: trích `{error}` trần thì gắn cờ provenance,
                // tích-lũy-true (or-pattern bind tuần tự từng alt — overwrite
                // theo alt-cuối sẽ xoá cờ oan; xoá thuộc Assign/Var/snapshot).
                if trong_cau_truc && subj.is_error_or_unknown() {
                    self.set_pat_err(*sym, true);
                }
            }
            HPat::Lit { lit, span } => {
                // **VD-266**: pattern `int` cũng phải biểu diễn được trong `i64`; lexer chỉ
                // kiểm **độ lớn** nên literal dương 2^63 bị chặn ở đây (pattern không đi qua
                // phép gộp `-` của tầng hạ biểu thức).
                self.kiem_int_lit(lit, *span);
                let t = lit.ty();
                // **ST-515 lát E**: subject chứa tham số kiểu của thân đang kiểm ⇒ bỏ qua kiểm
                // khớp literal (chưa có bound; `xet_het` nhánh-T vẫn buộc catch-all — lát P-C1
                // #237 gỡ cả hai). Giữ xanh `match-error-bind/catchall`.
                if !self.same(&t, subj) && !ty_chua_gen(subj, &self.gens_than) {
                    let shown_subj = self.show(subj);
                    let shown_t = self.show(&t);
                    self.diag_mau(MISMATCH, "t0318", *span, &[shown_subj, shown_t]);
                }
            }
            HPat::Or { alts, .. } => {
                for a in alts {
                    self.bind_pat_go(a, subj, trong_cau_truc);
                }
            }
            HPat::Range { lo, hi, .. } => {
                for p in [lo, hi].into_iter().flatten() {
                    self.bind_pat_go(p, subj, trong_cau_truc);
                }
            }
            HPat::Tuple { items, .. } => {
                let elem: Vec<Type> = match subj {
                    Type::TypeRef { name, args } if name == "tuple" => args.clone(),
                    _ => Vec::new(),
                };
                // **ST-531 (#245 R6)**: subject `{error}` ở gốc đã có chẩn đoán
                // (vd `VS0301` tại biểu thức bị thử) — không gắn cờ provenance
                // cho lá, tránh `VS0412` kép ở điểm dùng. Subject `Unknown` vẫn
                // gắn (chưa có lỗi gốc, cần chối tại biên). Lồng trong pattern
                // cấu trúc khác (`Ok((a,b))`) giữ nguyên cờ.
                let trong = trong_cau_truc || !subj.is_error();
                for (i, it) in items.iter().enumerate() {
                    let t = elem.get(i).cloned().unwrap_or(Type::Error);
                    self.bind_pat_go(it, &t, trong);
                }
            }
            HPat::List { items, rest, .. } => {
                let elem = match subj {
                    Type::List(t) => (**t).clone(),
                    _ => Type::Error,
                };
                let trong = trong_cau_truc || !subj.is_error();
                for it in items {
                    self.bind_pat_go(it, &elem, trong);
                }
                if let Some(r) = rest {
                    let rt = Type::List(Box::new(elem));
                    self.bind_pat_go(r, &rt, trong);
                }
            }
            HPat::Record { fields, .. } => {
                // **VD-260**: `{a, a, b}` — cùng một trường xuất hiện nhiều lần trong pattern.
                let mut da_thay: BTreeSet<String> = BTreeSet::new();
                for (name, _) in fields {
                    if !name.is_empty() && !da_thay.insert(name.clone()) {
                        self.diag_mau(
                            MISMATCH,
                            "t0276",
                            pat.span(),
                            std::slice::from_ref(&(name).to_string()),
                        );
                    }
                }
                let id = match subj {
                    Type::Record(id) => Some(*id),
                    Type::Error | Type::Unknown => None,
                    other => {
                        self.diag_mau(
                            MISMATCH,
                            "t0277",
                            pat.span(),
                            std::slice::from_ref(&(self.show(other)).to_string()),
                        );
                        None
                    }
                };
                for (name, sub) in fields {
                    let fty = id
                        .and_then(|id| self.types.field(id, name).map(|f| f.ty.clone()))
                        .unwrap_or_else(|| {
                            if let (Some(id), "") = (id, name.as_str()) {
                                let _ = id;
                            }
                            // **ST-515 C2 (R-a)**: chủ thể chưa suy (`Unknown`) thì
                            // trường con cũng chưa suy, không chế `{error}` mới.
                            if matches!(subj, Type::Unknown) {
                                Type::Unknown
                            } else {
                                Type::Error
                            }
                        });
                    if id.is_some() && fty.is_error() && !name.is_empty() {
                        self.diag_mau(
                            NO_FIELD,
                            "t0016",
                            pat.span(),
                            std::slice::from_ref(&(name).to_string()),
                        );
                    }
                    if let Some(s) = sub {
                        // **ST-515 #246**: trường không tồn tại đã báo
                        // `NO_FIELD` ở trên — không gắn cờ trích để khỏi
                        // cộng thêm chẩn đoán cổng ở điểm dùng (R6 mở rộng).
                        let co_truong = matches!(subj, Type::Unknown)
                            || id.is_some_and(|id| self.types.field(id, name).is_some());
                        self.bind_pat_go(s, &fty, co_truong);
                    }
                }
            }
            HPat::Ctor { path, args, span } => {
                let name = path.last().cloned().unwrap_or_default();
                match subj {
                    Type::Error => {
                        for a in args {
                            self.bind_pat_go(a, &Type::Error, trong_cau_truc);
                        }
                    }
                    Type::Unknown => {
                        for a in args {
                            self.bind_pat_go(a, &Type::Unknown, trong_cau_truc);
                        }
                    }
                    Type::Enum(id) => {
                        let def = self.types.enum_def(*id).cloned();
                        let variant = def
                            .as_ref()
                            .and_then(|d| d.variants.iter().find(|v| v.name == name).cloned());
                        match variant {
                            Some(v) => {
                                self.kiem_ctor_args(&v.fields, args, *span, &name);
                            }
                            None => {
                                // **VD-212 (A0)**: biến thể viết sai hoa thường ⇒ gợi ý dạng đúng
                                // (`circle` ⇒ `Circle`); enum người dùng cũng vậy (hai biến thể
                                // `A`/`a` phải khớp đúng từng biến thể).
                                let sai_case = def.as_ref().and_then(|d| {
                                    d.variants
                                        .iter()
                                        .find(|v| v.name.eq_ignore_ascii_case(&name))
                                        .cloned()
                                });
                                let ename = def.map(|d| d.name).unwrap_or_default();
                                match sai_case {
                                    Some(v) => {
                                        self.diag_mau(
                                            &vis_diag::SYNTAX_CODES[2],
                                            "t0278",
                                            *span,
                                            &[(name).to_string(), (v.name).to_string()],
                                        );
                                        self.kiem_ctor_args(&v.fields, args, *span, &v.name);
                                    }
                                    None => {
                                        self.diag_mau(
                                            NO_FIELD,
                                            "t0215",
                                            *span,
                                            &[(ename).to_string(), (name).to_string()],
                                        );
                                        for a in args {
                                            self.bind_pat_go(a, &Type::Error, trong_cau_truc);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Type::Opt(inner) => match name.as_str() {
                        "Some" => {
                            if args.len() != 1 {
                                self.diag_mau(
                                    ARG_COUNT,
                                    "t0279",
                                    *span,
                                    std::slice::from_ref(&(args.len()).to_string()),
                                );
                            }
                            let t = (**inner).clone();
                            for a in args {
                                self.bind_pat_go(a, &t, true);
                            }
                        }
                        "None" => {
                            if !args.is_empty() {
                                self.diag_mau(
                                    ARG_COUNT,
                                    "t0280",
                                    *span,
                                    std::slice::from_ref(&(args.len()).to_string()),
                                );
                            }
                        }
                        other => {
                            // **VD-212 (A0)**: sai hoa thường (`some`/`none`) — hạ đã báo `VS0203`
                            // (lower/pat.rs) nên ở đây chỉ bind đúng kiểu, không báo trùng.
                            let cap = cap_dau(other);
                            if cap == "Some" || cap == "None" {
                                let t = (**inner).clone();
                                if cap == "Some" {
                                    if args.len() != 1 {
                                        self.diag_mau(
                                            ARG_COUNT,
                                            "t0279",
                                            *span,
                                            std::slice::from_ref(&(args.len()).to_string()),
                                        );
                                    }
                                    for a in args {
                                        self.bind_pat_go(a, &t, true);
                                    }
                                } else if !args.is_empty() {
                                    self.diag_mau(
                                        ARG_COUNT,
                                        "t0280",
                                        *span,
                                        std::slice::from_ref(&(args.len()).to_string()),
                                    );
                                }
                            } else {
                                self.diag_mau(
                                    NO_FIELD,
                                    "t0281",
                                    *span,
                                    std::slice::from_ref(&(self.show(subj)).to_string()),
                                );
                                for a in args {
                                    self.bind_pat_go(a, &Type::Error, trong_cau_truc);
                                }
                            }
                        }
                    },
                    Type::Result(a, b) => match name.as_str() {
                        "Ok" => {
                            let t = (**a).clone();
                            if args.len() != 1 {
                                self.diag_mau(ARG_COUNT, "t0251", *span, &[]);
                            }
                            for x in args {
                                self.bind_pat_go(x, &t, true);
                            }
                        }
                        "Err" => {
                            let t = (**b).clone();
                            if args.len() != 1 {
                                self.diag_mau(ARG_COUNT, "t0252", *span, &[]);
                            }
                            for x in args {
                                self.bind_pat_go(x, &t, true);
                            }
                        }
                        other => {
                            // **VD-212 (A0)**: sai hoa thường — hạ đã báo `VS0203` (lower/pat.rs);
                            // chỉ bind đúng kiểu, không báo trùng.
                            let cap = cap_dau(other);
                            if cap == "Ok" || cap == "Err" {
                                let t = if cap == "Ok" {
                                    (**a).clone()
                                } else {
                                    (**b).clone()
                                };
                                if args.len() != 1 {
                                    self.diag_mau(
                                        ARG_COUNT,
                                        "t0282",
                                        *span,
                                        std::slice::from_ref(&(cap).to_string()),
                                    );
                                }
                                for x in args {
                                    self.bind_pat_go(x, &t, true);
                                }
                            } else {
                                self.diag_mau(
                                    NO_FIELD,
                                    "t0283",
                                    *span,
                                    std::slice::from_ref(&(self.show(subj)).to_string()),
                                );
                                for x in args {
                                    self.bind_pat_go(x, &Type::Error, trong_cau_truc);
                                }
                            }
                        }
                    },
                    other => {
                        self.diag_mau(
                            MISMATCH,
                            "t0284",
                            *span,
                            &[(name).to_string(), (self.show(other)).to_string()],
                        );
                        for a in args {
                            self.bind_pat_go(a, &Type::Error, trong_cau_truc);
                        }
                    }
                }
            }
        }
    }

    fn kiem_ctor_args(
        &mut self,
        fields: &[vis_hir::ty::FieldDef],
        args: &[HPat],
        span: Span,
        name: &str,
    ) {
        if args.len() != fields.len() {
            let (want, got) = (fields.len().to_string(), args.len().to_string());
            self.diag_msg(
                ARG_COUNT,
                format!("biến thể `{name}` cần {want} đối số, pattern có {got}"),
                span,
                vis_diag::MsgId::Arity,
                vec![name.to_string(), want, got],
            );
        }
        for (i, a) in args.iter().enumerate() {
            let t = fields.get(i).map(|f| f.ty.clone()).unwrap_or(Type::Error);
            self.bind_pat_go(a, &t, true);
        }
    }
}
