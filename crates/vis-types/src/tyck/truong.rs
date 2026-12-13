// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-50**: truy cập **trường**/chỉ số — tách khỏi `expr.rs` cho luật R1 (≤1.500 dòng/tệp).
//! `kiem_field` là nơi **duy nhất** phát `VS0405` ("không có trường" của bản ghi).

use vis_hir::hir::HExpr;
use vis_hir::ty::Type;

use super::{Checker, MISMATCH, NO_FIELD};

impl<'a> Checker<'a> {
    /// **ST-596 (VD-662, nợ #249b)** — trường của `TypeRef{ten, args}` chưa intern (kết quả
    /// `thay_gen` ở call-site generic). Thử instantiation đã có; nếu chưa, tra template gốc
    /// `Symbols::rec_tmpl` rồi thay tham số theo **vị trí** (xử lý đúng `Pair[B,A]`).
    /// `None` = không phải bản ghi generic / không có trường / template không khớp.
    fn truong_typeref(&self, ten: &str, args: &[Type], name: &str) -> Option<Type> {
        if let Some(id) = self.types.find_rec_inst(ten, args) {
            if let Some(f) = self.types.field(id, name) {
                return Some(f.ty.clone());
            }
        }
        let id = self.types.find_rec_base(ten)?;
        let rec = self.types.rec(id)?;
        let i = rec.fields.iter().position(|f| f.name == name)?;
        let (params, tys) = self
            .symbols
            .rec_tmpl
            .iter()
            .find(|(n, _, _)| n == ten)
            .map(|(_, p, t)| (p, t))?;
        if params.len() != args.len() || tys.len() != rec.fields.len() {
            return None;
        }
        // Đối số còn `{error}` (chưa suy) ⇒ không kết luận trường, để đường cũ xử lý.
        if args.iter().any(|a| matches!(a, Type::Error)) {
            return None;
        }
        let bang: Vec<(String, Type)> = params.iter().cloned().zip(args.iter().cloned()).collect();
        Some(super::thay_gen(tys.get(i)?, &bang))
    }

    pub(crate) fn kiem_field(
        &mut self,
        base: &HExpr,
        name: &str,
        optional: bool,
        span: vis_syntax::Span,
        name_span: vis_syntax::Span,
    ) -> Type {
        let bt = self.kiem_expr(base);
        // **ST-791**: trường trên **giá trị dựng sẵn** (`int.xyz`, `str.xyz`, …) không tồn tại;
        // trước đây check xanh rồi trap runtime. Cho qua đúng dạng sugar `<module>.<hàm>(…)`
        // (vd `str.upper(s)`) — nhận diện bằng chữ ký std; `float.nan`/`float.inf` đã hạ thành
        // literal trước khi tới đây.
        if let HExpr::Var { name: b, sym, .. } = base {
            let la_builtin = match sym {
                Some(id) => self.symbols.kind_of(*id) == Some(crate::lower::SymKind::Builtin),
                None => crate::lower::BUILTIN_VALUE_NAMES.contains(&b.as_str()),
            };
            if la_builtin && vis_hir::stdlib::sig_of(&format!("{b}.{name}")).is_none() {
                self.diag(
                    vis_diag::ma_truong(),
                    format!("`{b}` là giá trị dựng sẵn, không có trường `{name}`"),
                    span,
                );
                return Type::Error;
            }
        }
        // **ST-239 (VD-242 Q2=A + §3.2, ca 6)**: `?.` chỉ có nghĩa trên base `Option[U]`.
        // Base thường `U` phải dùng `.`; cả hai engine từng chấp nhận chương trình sai
        // (interp trả trường thô, VM bọc `Some` rồi trap) ⇒ từ chối tĩnh `VS0412`.
        // **ST-526a (VD-620)**: base `Unknown` chưa suy — không phát `VS0412` oan;
        // trả `Opt[Unknown]` để cổng kiểu-cuối vẫn bắt nếu có annot.
        if optional && !matches!(bt, Type::Opt(_) | Type::Error | Type::Unknown) {
            self.diag(
                MISMATCH,
                format!(
                    "`?.` cần base `Option[U]`, được `{}` — dùng `.` cho base thường (VD-242 §3.2)",
                    self.show(&bt)
                ),
                span,
            );
            return Type::Error;
        }
        match &bt {
            Type::Error => Type::Error,
            Type::Unknown if optional => Type::Opt(Box::new(Type::Unknown)),
            Type::Unknown => Type::Unknown,
            Type::Record(id) => match self.types.field(*id, name) {
                Some(f) => f.ty.clone(),
                None => {
                    self.diag_msg(
                        vis_diag::ma_truong(),
                        format!("bản ghi không có trường `{name}` (VD-43 #6)"),
                        span,
                        vis_diag::MsgId::NoField,
                        vec![name.to_string()],
                    );
                    Type::Error
                }
            },
            // **ST-293 (VD-274/VD-280)**: pseudo-record `SelectRecv[T]` — hai trường cố định.
            Type::TypeRef { name: ten, args: a } if ten == "SelectRecv" && a.len() == 1 => {
                let t = a[0].clone();
                match name {
                    "index" => Type::Int,
                    "value" => Type::Opt(Box::new(t)),
                    _ => {
                        self.diag(
                            vis_diag::ma_truong(),
                            format!("`SelectRecv` không có trường `{name}`"),
                            span,
                        );
                        Type::Error
                    }
                }
            }
            // **ST-596 (VD-662, nợ #249b)**: `Hop[T]` trả từ call-site generic còn
            // `TypeRef` chưa intern; tra trường theo template + args đã thay.
            Type::TypeRef { name: ten, args } if ten != "SelectRecv" => {
                if let Some(t) = self.truong_typeref(ten, args, name) {
                    t
                } else if self.types.find_rec_base(ten).is_some() {
                    self.diag_msg(
                        vis_diag::ma_truong(),
                        format!("bản ghi không có trường `{name}` (VD-43 #6)"),
                        span,
                        vis_diag::MsgId::NoField,
                        vec![name.to_string()],
                    );
                    Type::Error
                } else {
                    self.diag_msg(
                        NO_FIELD,
                        format!("`{}` không có trường `{name}`", self.show(&bt)),
                        span,
                        vis_diag::MsgId::NoField,
                        vec![name.to_string(), self.show(&bt)],
                    );
                    Type::Error
                }
            }
            Type::Enum(id) => {
                if self.types.variant(*id, name).is_some() {
                    bt.clone()
                } else {
                    self.diag(
                        vis_diag::ma_truong(),
                        format!("enum không có biến thể `{name}`"),
                        span,
                    );
                    Type::Error
                }
            }
            Type::Opt(inner) => {
                if !optional {
                    self.diag(
                        MISMATCH,
                        format!(
                            "`{}` là optional — dùng `?.` để truy cập trường (§4.4)",
                            self.show(&bt)
                        ),
                        span,
                    );
                    return Type::Error;
                }
                match &**inner {
                    Type::Record(id) => match self.types.field(*id, name) {
                        Some(f) => {
                            let t = f.ty.clone();
                            Type::Opt(Box::new(t))
                        }
                        None => {
                            self.diag_msg(
                                vis_diag::ma_truong(),
                                format!("bản ghi không có trường `{name}`"),
                                span,
                                vis_diag::MsgId::NoField,
                                vec![name.to_string()],
                            );
                            Type::Error
                        }
                    },
                    // **ST-293**: `r?.index`/`r?.value` trên `SelectRecv[T]?`.
                    Type::TypeRef { name: ten, args: a } if ten == "SelectRecv" && a.len() == 1 => {
                        let t = a[0].clone();
                        match name {
                            "index" => Type::Opt(Box::new(Type::Int)),
                            "value" => Type::Opt(Box::new(Type::Opt(Box::new(t)))),
                            _ => {
                                self.diag(
                                    vis_diag::ma_truong(),
                                    format!("`SelectRecv` không có trường `{name}`"),
                                    span,
                                );
                                Type::Error
                            }
                        }
                    }
                    // **ST-596 (VD-662, nợ #249b)**: nhánh `Opt` inner `Hop[int]` chưa intern.
                    Type::TypeRef { name: ten, args } if ten != "SelectRecv" => {
                        if let Some(t) = self.truong_typeref(ten, args, name) {
                            Type::Opt(Box::new(t))
                        } else if self.types.find_rec_base(ten).is_some() {
                            self.diag(
                                vis_diag::ma_truong(),
                                format!("bản ghi không có trường `{name}`"),
                                span,
                            );
                            Type::Error
                        } else {
                            let hien = Type::TypeRef {
                                name: ten.clone(),
                                args: args.clone(),
                            };
                            self.diag(
                                NO_FIELD,
                                format!("`{}` không có trường `{name}`", self.show(&hien)),
                                span,
                            );
                            Type::Error
                        }
                    }
                    Type::Error => Type::Error,
                    Type::Unknown => Type::Unknown,
                    other => {
                        // Kiểu **không phải bản ghi**: giữ mã cũ `VS0403` (không phải "trường
                        // của bản ghi"); chỉ bản ghi/enum mới dùng `VS0405` (ST-50).
                        let goi_y = Self::goi_y_map_sua(other, name).map(|rep| {
                            Box::new(vis_syntax::Suggestion {
                                title: format!("Thay `{name}` bằng `{rep}`"),
                                span: name_span,
                                replacement: rep.to_string(),
                            })
                        });
                        self.diag_goi_y(
                            NO_FIELD,
                            format!(
                                "`{}` không có trường `{name}`{}",
                                self.show(other),
                                Self::goi_y_map(other, name)
                            ),
                            span,
                            goi_y,
                        );
                        self.gan_msg(
                            vis_diag::MsgId::NoField,
                            vec![name.to_string(), self.show(other)],
                        );
                        Type::Error
                    }
                }
            }
            other => {
                // Kiểu **không phải bản ghi** ⇒ `VS0403` như trước (ST-50 giữ nghĩa cũ).
                let goi_y = Self::goi_y_map_sua(other, name).map(|rep| {
                    Box::new(vis_syntax::Suggestion {
                        title: format!("Thay `{name}` bằng `{rep}`"),
                        span: name_span,
                        replacement: rep.to_string(),
                    })
                });
                self.diag_goi_y(
                    NO_FIELD,
                    format!(
                        "`{}` không có trường `{name}`{}",
                        self.show(other),
                        Self::goi_y_map(other, name)
                    ),
                    span,
                    goi_y,
                );
                self.gan_msg(
                    vis_diag::MsgId::NoField,
                    vec![name.to_string(), self.show(other)],
                );
                Type::Error
            }
        }
    }

    /// **B5c (VD-764)** — các tên quen Java/JS/Python có **thay thế một-span** an toàn.
    fn goi_y_map_sua(t: &Type, name: &str) -> Option<&'static str> {
        match t {
            Type::Map(k, _) if matches!(**k, Type::Str) => match name {
                "length" | "size" | "count" | "len" => Some("len()"),
                "isEmpty" => Some("is_empty()"),
                _ => None,
            },
            Type::Str => match name {
                "strip" => Some("trim()"),
                "trimStart" | "stripStart" | "lstrip" => Some("trim_start()"),
                "trimEnd" | "stripEnd" | "rstrip" => Some("trim_end()"),
                "isEmpty" => Some("is_empty()"),
                "toUpperCase" => Some("upper()"),
                "toLowerCase" => Some("lower()"),
                "length" | "size" => Some("len()"),
                _ => None,
            },
            _ => None,
        }
    }

    /// **ST-604 (VD-670)** — gợi ý khi truy cập `.khoá` trên `map[str, V]`: phải dùng `["khoá"]`.
    fn goi_y_map(t: &Type, name: &str) -> String {
        match t {
            Type::Map(k, _) if matches!(**k, Type::Str) => match name {
                // **ST-652 (VD-711)**: method kiểu Python/JS trên map.
                // **ST-707 (VD-758)**: `items` kiểu Python nay có API tương ứng `entries`.
                "items" => {
                    " — gợi ý: map không có `items`; dùng `m.entries()` (cặp `(k, v)` theo thứ tự chèn)"
                        .to_string()
                }
                "update" => " — gợi ý: dùng `map.merge(m, khác)`".to_string(),
                "length" | "size" | "count" => " — gợi ý: dùng `len()`".to_string(),
                "keys" | "values" => format!(" — gợi ý: gọi `{name}()`"),
                // **ST-691 (VD-743)**: tên quen Java/JS trên map.
                "len" => " — gợi ý: dùng `len()`".to_string(),
                "isEmpty" => " — gợi ý: dùng `is_empty()`".to_string(),
                "containsKey" => " — gợi ý: dùng `has(...)` hoặc `contains_key(...)`".to_string(),
                "put" => " — gợi ý: dùng `insert(...)`".to_string(),
                "getOrDefault" => " — gợi ý: dùng `get_or(...)`".to_string(),
                _ => format!(" — gợi ý: truy cập phần tử map dùng [\"{name}\"]"),
            },
            // **ST-654 (VD-713)**: method chuỗi kiểu Python/JS/Java.
            Type::Str => match name {
                "strip" => " — gợi ý: dùng `trim`".to_string(),
                "trimStart" | "stripStart" | "lstrip" => " — gợi ý: dùng `trim_start`".to_string(),
                "trimEnd" | "stripEnd" | "rstrip" => " — gợi ý: dùng `trim_end`".to_string(),
                "length" | "size" => {
                    " — gợi ý: dùng `len()` (byte) hoặc `char_count()` (ký tự)".to_string()
                }
                "isEmpty" => " — gợi ý: dùng `is_empty()`".to_string(),
                "startsWith" => " — gợi ý: dùng `starts_with`".to_string(),
                "endsWith" => " — gợi ý: dùng `ends_with`".to_string(),
                "indexOf" => " — gợi ý: dùng `find`".to_string(),
                "toUpperCase" => " — gợi ý: dùng `upper()`".to_string(),
                "toLowerCase" => " — gợi ý: dùng `lower()`".to_string(),
                "substring" => " — gợi ý: dùng `slice`".to_string(),
                "equals" => " — gợi ý: dùng `==`".to_string(),
                // **ST-657 (VD-716)**: đọc thuộc tính quen kiểu JS/Java.
                "chars" => " — gợi ý: gọi `chars()`".to_string(),
                "upper" | "lower" | "trim" => format!(" — gợi ý: gọi `{name}()`"),
                "len" => " — gợi ý: dùng `len()`".to_string(),
                _ => String::new(),
            },
            // **ST-652 (VD-711)**: method kiểu Python/JS trên list.
            Type::List(_) => match name {
                "append" => {
                    " — gợi ý: dùng `push` (trên `var` sửa tại chỗ; `let` phải gán lại)".to_string()
                }
                "extend" => " — gợi ý: dùng `list.concat(xs, ys)`".to_string(),
                "remove" => {
                    " — gợi ý: `remove(v)` kiểu Python bỏ theo giá trị — dùng `filter`; `list.remove_at(xs, i)` bỏ theo chỉ số"
                        .to_string()
                }
                "pop" => {
                    " — gợi ý: dùng `last()` hoặc `list.remove_at(xs, xs.len() - 1)`".to_string()
                }
                // **ST-707 (VD-758)**: dựng map từ list cặp — API mới `map.from_entries`.
                "to_map" | "toMap" => " — gợi ý: dùng `map.from_entries(xs)`".to_string(),
                "indexOf" => " — gợi ý: dùng `index_of` (snake_case)".to_string(),
                "removeAt" => " — gợi ý: dùng `remove_at` (snake_case)".to_string(),
                "length" | "size" => " — gợi ý: dùng `len()`".to_string(),
                "first" | "last" => format!(" — gợi ý: gọi `{name}()`"),
                "len" => " — gợi ý: dùng `len()`".to_string(),
                _ => String::new(),
            },
            // **ST-654 (VD-713)**: `Set.contains` quen thuộc (Java/JS) là `has`.
            Type::Set(_) if name == "contains" => " — gợi ý: dùng `has`".to_string(),
            _ => String::new(),
        }
    }

    pub(crate) fn kiem_index(
        &mut self,
        base: &HExpr,
        index: &HExpr,
        _span: vis_syntax::Span,
    ) -> Type {
        let bt = self.kiem_expr(base);
        let it = self.kiem_expr(index);
        match &bt {
            Type::List(t) => {
                let want = Type::Int;
                self.coerce(&it, &want, index.span(), "chỉ số `list`");
                (**t).clone()
            }
            Type::Map(k, v) => {
                let kk = (**k).clone();
                self.coerce(&it, &kk, index.span(), "khoá `map`");
                (**v).clone()
            }
            Type::Str => {
                self.diag(
                    MISMATCH,
                    "`str` không có `s[i]` — dùng `.chars()`, `.char_at(i)` hoặc `.slice(start, end)` (VD-18)",
                    base.span(),
                );
                Type::Error
            }
            Type::Error => Type::Error,
            Type::Unknown => Type::Unknown,
            other => {
                self.diag(
                    MISMATCH,
                    format!("không chỉ số được kiểu `{}`", self.show(other)),
                    base.span(),
                );
                Type::Error
            }
        }
    }
}

/// **VD-258** — kiểm giá trị mặc định của trường bản ghi tại **khai báo** (`type U: age: int = "x"`).
/// Tách khỏi `mod.rs` để giữ R1; vẫn kiểm lại ở call-site vì lower chép default vào
/// `HExpr::Record`.
///
/// **VD-260**: trùng tên trường trong cùng khai báo ⇒ `VS0412` (trước đây `field()` lấy trường
/// đầu, runtime/interp lại lấy trường cuối).
pub(super) fn kiem_khai_rec(c: &mut Checker<'_>, r: &vis_hir::hir::HRec) {
    c.kiem_khai_bounds(&r.generic_bounds, r.span);
    let mut da_thay: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for f in &r.fields {
        if !da_thay.insert(f.name.as_str()) {
            c.diag(
                super::MISMATCH,
                format!(
                    "bản ghi `{}` có trường `{}` khai báo nhiều lần (VD-260)",
                    r.name, f.name
                ),
                f.span,
            );
        }
    }
    kiem_default_rec(c, r);
}

pub(super) fn kiem_default_rec(c: &mut Checker<'_>, r: &vis_hir::hir::HRec) {
    let luu = std::mem::take(&mut c.generic_scope);
    c.generic_scope = r.generics.clone();
    // **#249-B (VD-605)**: bật `gens_than` của bản ghi để `la_than` nhận `T` trần
    // (mẫu E-lat ở biên hàm/method) — mặc-định cho trường tham-số-kiểu được kiểm
    // như thân generic thay vì bị `erase_gen` xoá thành `{error}`.
    let luu_gens = std::mem::replace(&mut c.gens_than, r.generics.clone());
    let luu_bounds = std::mem::replace(&mut c.bounds_than, r.generic_bounds.clone());
    for (i, f) in r.fields.iter().enumerate() {
        if let Some(d) = &f.default {
            let mut raw = c.resolve_ann(&f.ty, f.span);
            // **#249-B (VD-605)**: trường `T` **trần** đã bị hạ thành `{error}` ở
            // `named_type` (`sym_generic=false` ngoài template), nên bỏ `erase_gen`
            // một mình không cứu được ca trần — khôi phục kiểu template ký hiệu của
            // bản ghi (`Symbols::rec_tmpl`, chỉ khi khớp số trường) làm `want`.
            if c.chua_error_bat_ky(&raw) {
                let tmpl_ty = c
                    .symbols
                    .rec_tmpl
                    .iter()
                    .find(|(ten, _, _)| ten == &r.name)
                    .and_then(|(_, _, tys)| {
                        if tys.len() == r.fields.len() {
                            tys.get(i).cloned()
                        } else {
                            None
                        }
                    });
                if let Some(t) = tmpl_ty {
                    raw = c.resolve_ann(&t, f.span);
                }
            }
            let want = if c.la_than(&raw) {
                raw.clone()
            } else {
                c.chuan(&raw)
            };
            let got = c.kiem_expr(d);
            c.coerce_cuoi(d, &got, &want, "giá trị mặc định của trường");
        }
    }
    c.bounds_than = luu_bounds;
    c.generic_scope = luu;
    c.gens_than = luu_gens;
}

/// **VD-260** — khai báo enum: trùng **biến thể** hoặc trùng **tên trường** trong một biến thể
/// ⇒ `VS0412`. Không chạy thêm kiểm thân (enum không có default).
pub(super) fn kiem_khai_enum(c: &mut Checker<'_>, e: &vis_hir::hir::HEnum) {
    c.kiem_khai_bounds(&e.generic_bounds, e.span);
    let mut da_thay: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for v in &e.variants {
        if !da_thay.insert(v.name.as_str()) {
            c.diag(
                super::MISMATCH,
                format!(
                    "enum `{}` có biến thể `{}` khai báo nhiều lần (VD-260)",
                    e.name, v.name
                ),
                v.span,
            );
        }
        let mut truong: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for f in &v.fields {
            if !truong.insert(f.name.as_str()) {
                c.diag(
                    super::MISMATCH,
                    format!(
                        "biến thể `{}` của enum `{}` có trường `{}` khai báo nhiều lần (VD-260)",
                        v.name, e.name, f.name
                    ),
                    f.span,
                );
            }
        }
    }
}

/// **VD-258** — kiểm `const Name: T = value` (tách khỏi `mod.rs` để giữ R1).
pub(super) fn kiem_const(c: &mut Checker<'_>, h: &vis_hir::hir::HConst) {
    let want = c.resolve_ann(&h.ty, h.span);
    let got = c.kiem_expr(&h.value);
    // **ST-812**: `const` dùng **cùng** biên nâng `Option` 1 lớp như `let` (`coerce.rs`), vì
    // runtime đã lift khi dựng giá trị hằng ở cả interp (thường + frame) lẫn codegen inline.
    // `int → int?` ✓, `int? → int??` ✓, `int → int??` ✗ (nâng đúng **một** lớp), `None` trần
    // vẫn hợp lệ qua `la_none_bare` — không còn câu "không tự nâng Option tại `const`".
    c.coerce_cuoi(&h.value, &got, &want, "hằng");
}
