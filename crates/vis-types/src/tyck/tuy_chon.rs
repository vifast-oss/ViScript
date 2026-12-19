// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-269** — `recv?.m(…)`: gọi phương thức qua **một** lớp `Option`.
//!
//! Lowering **không** dispatch được callee `HExpr::Field { optional: true }` (kiểu nhận là
//! `Option[T]`), nên checker tự phân giải:
//!
//! 1. Bóc **đúng một** lớp `Option` của base; base không phải `Option` ⇒ `VS0412` (kể cả
//!    `Result` — `?.` chỉ có nghĩa trên `Option`).
//! 2. Phương thức `impl` trước (bảng [`vis_hir::MethodRet`]), rồi phương thức lõi `list`/`str`/
//!    `map`/`Chan`, rồi `std.<module>.<fn>` (R5c). Thiếu phương thức trên bản ghi/enum ⇒
//!    `VS0405`; kiểu khác ⇒ `VS0403`.
//! 3. Kiểu kết quả = [`vis_hir::nang_optional`]: `U` ⇒ `U?`, `U?` ⇒ `U?` (không hai lớp),
//!    `()`/`{error}`/`never` giữ nguyên.
//!
//! Đối số được kiểm **một lần** đúng nhánh phân giải được (không kiểm trùng).

use vis_hir::hir::HExpr;
use vis_hir::ty::Type;
use vis_syntax::Span;

use super::{Checker, MISMATCH, NO_FIELD};

/// **ST-516 S4**: tập receiver đủ điều kiện thử impl người dùng / `show()`
/// tĩnh — nguyên thủy + 4 container. Loại trừ có chủ đích: `Record`/`Enum`
/// (lower đã dispatch tĩnh), `DynTrait` (nhánh riêng), `Fn`/`TypeRef`/
/// `Result`/`Opt` (Opt đi đường `?.` với inner đã bóc).
fn du_dieukien_user(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Int
            | Type::Float
            | Type::Str
            | Type::Bool
            | Type::Bytes
            | Type::Path
            | Type::Instant
            | Type::DateTime
            | Type::TimeZone
            | Type::ZonedDateTime
            | Type::PlainDate
            | Type::PlainTime
            | Type::PlainDateTime
            | Type::Char
            | Type::Size
            | Type::Duration
            | Type::Percent
            | Type::Unit
            | Type::List(_)
            | Type::Map(..)
            | Type::Set(_)
            | Type::Stream(_)
    )
}

impl<'a> Checker<'a> {
    /// **VD-269** — callee dạng `Field`: `recv.m(…)` (lõi/std) hoặc `recv?.m(…)` (qua Option).
    /// Trả `None` nếu callee không phải `Field` (để `kiem_call` đi tiếp hàm/biến).
    pub(crate) fn kiem_goi_field(
        &mut self,
        callee: &HExpr,
        args: &[HExpr],
        named: &[(String, HExpr)],
        span: Span,
    ) -> Option<Type> {
        let HExpr::Field {
            base,
            name,
            optional,
            name_span,
            ..
        } = callee
        else {
            return None;
        };
        if *optional {
            return Some(self.kiem_goi_tuy_chon(base, name, args, named, span, *name_span));
        }
        let recv = self.kiem_expr(base);
        if let Some(t) = self.kiem_method(&recv, name, args, span, *name_span) {
            return Some(t);
        }
        // **R5c (VD-178)**: `x.f(a) ≡ std.<mod>.f(x, a)` — tham số đầu có kiểu của `x`.
        if let Some(t) = super::expr::phu::kiem_std_method(self, &recv, name, args, span) {
            return Some(t);
        }
        // **ST-516 S4 (#230)**: thử impl người dùng (core > sugar > user) —
        // trước `show` đa dụng để chữ ký `show` của user được validate như
        // mọi method khác (runtime vốn ưu tiên user, hậu-audit AJ).
        if du_dieukien_user(&recv) {
            if let Some((t, _)) = self.kiem_user_method(&recv, name, args, named, span) {
                return Some(t);
            }
        }
        // **ST-516 S4**: `show()` tĩnh cho nguyên thủy/container qua cổng có
        // sẵn `co_show` (Span/Error/record giữ nguyên đường cũ).
        if name == vis_hir::builtin_method::SHOW_UNIVERSAL.ten
            && du_dieukien_user(&recv)
            && self.co_show(&recv)
        {
            self.arity(args, 0, name, span);
            return Some(Type::Str);
        }
        // Giữ nguyên văn chẩn đoán cũ cho set/stream khi vẫn không có impl
        // (hai nhánh này nay rơi xuống đây thay vì dừng ở `kiem_method`).
        match &recv {
            Type::Set(_) => {
                let goi_y = (name == "contains").then(|| {
                    Box::new(vis_syntax::Suggestion {
                        title: "Thay `contains` bằng `has`".to_string(),
                        span: *name_span,
                        replacement: "has".to_string(),
                    })
                });
                self.diag_goi_y_mau(
                    MISMATCH,
                    "t0007",
                    span,
                    goi_y,
                    &[(name).to_string(), (goi_y_set(name)).to_string()],
                );
                return Some(Type::Error);
            }
            Type::Stream(_) => {
                self.diag_mau(
                    MISMATCH,
                    "t0008",
                    span,
                    std::slice::from_ref(&(name).to_string()),
                );
                return Some(Type::Error);
            }
            _ => {}
        }
        None
    }

    /// **ST-516 S4**: thử impl người dùng qua `MethodRet` cho một receiver
    /// đã xác định — trích nguyên văn khối đầu của `kiem_goi_tuy_chon`
    /// (VD-270, VD-284). Trả `(kiểu, is_async)`; `None` = không có impl.
    pub(crate) fn kiem_user_method(
        &mut self,
        recv: &Type,
        name: &str,
        args: &[HExpr],
        named: &[(String, HExpr)],
        span: Span,
    ) -> Option<(Type, bool)> {
        // **VD-270**: tra **kèm `TypeTable`** — biến nhận có thể là **instantiation**
        // (`Hop[int]`), chỉ bảng mới ánh xạ `RecId` instantiation về tên `impl`.
        let mut sig = self
            .mret
            .sym(recv, name, self.types)
            .and_then(|sym| self.sigs.get(sym as usize).and_then(|s| s.clone()))?;
        // Chữ ký phương thức có `self` đầu; call-site **không** truyền `self`.
        let self_raw = if sig
            .params
            .first()
            .is_some_and(|p| p.0 == "self" || p.0 == "dt")
        {
            sig.params.remove(0);
            if !sig.raw_params.is_empty() {
                Some(sig.raw_params.remove(0))
            } else {
                None
            }
        } else {
            None
        };
        // Phương thức `impl`: chữ ký đầy đủ như gọi hàm cấp tệp (`kiem_args` kiểm **một**
        // lần), kể cả hợp nhất generic để kiểu trả không còn `T`.
        let arg_tys = self.kiem_args(&sig, args, named, span);
        if sig.generics.is_empty() {
            if sig.is_async {
                return Some((
                    Type::TypeRef {
                        name: "Task".into(),
                        args: vec![sig.ret],
                    },
                    true,
                ));
            }
            Some((sig.ret, false))
        } else {
            let mut bang: Vec<(String, Type)> = Vec::new();
            if let Some(raw_self) = self_raw {
                self.hop_nhat(&raw_self, recv, &sig.generics, &mut bang, &sig.name, span);
            }
            for (i, t) in arg_tys.iter().enumerate() {
                if let Some(raw) = sig.raw_params.get(i) {
                    let raw = raw.clone();
                    self.hop_nhat(&raw, t, &sig.generics, &mut bang, &sig.name, args[i].span());
                }
            }
            self.kiem_bounds_goi(&sig.generic_bounds, &bang, &sig.name, span);
            let ret = super::thay_gen(&sig.ret_raw(), &bang);
            if sig.is_async {
                Some((
                    Type::TypeRef {
                        name: "Task".into(),
                        args: vec![ret],
                    },
                    true,
                ))
            } else {
                Some((ret, false))
            }
        }
    }

    /// Kiểu của `recv?.name(args)` với `recv: Option[T]` (đã kiểm `recv` ở caller).
    pub(crate) fn kiem_goi_tuy_chon(
        &mut self,
        base: &HExpr,
        name: &str,
        args: &[HExpr],
        named: &[(String, HExpr)],
        span: Span,
        ten_span: Span,
    ) -> Type {
        let recv = self.kiem_expr(base);
        let inner = match &recv {
            Type::Error => return Type::Error,
            // **ST-526a (VD-620)**: base `Unknown` chưa suy ⇒ giữ `Unknown` trong
            // `Opt` thay vì phát `VS0412` oan; args vẫn được kiểm để không bỏ lỗi.
            Type::Unknown => {
                for a in args {
                    let _ = self.kiem_expr(a);
                }
                for (_, a) in named {
                    let _ = self.kiem_expr(a);
                }
                return Type::Opt(Box::new(Type::Unknown));
            }
            Type::Opt(t) => (**t).clone(),
            other => {
                // **VD-269**: cùng luật với `?.` trường (VD-242 §3.2): base phải `Option[U]`.
                // `Result` rơi vào đây ⇒ bị từ chối, không có `Result?.m()`.
                self.diag_mau(
                    MISMATCH,
                    "t0009",
                    span,
                    std::slice::from_ref(&(self.show(other)).to_string()),
                );
                return Type::Error;
            }
        };
        // **ST-516 S4 hậu-audit (AJ)**: receiver nguyên thủy/container đi
        // theo thứ tự lõi > sugar > user > show như đường tĩnh; receiver
        // khác giữ nguyên thứ tự user-trước của VD-269. Async trả thẳng
        // `Task[ret]` không qua `nang_optional` ở cả hai đường (VD-284).
        let ret_opt: Option<(Type, bool)> = if du_dieukien_user(&inner) {
            if let Some(t) = self.kiem_method(&inner, name, args, span, ten_span) {
                Some((t, false))
            } else if let Some(t) =
                super::expr::phu::kiem_std_method(self, &inner, name, args, span)
            {
                Some((t, false))
            } else if let Some(r) = self.kiem_user_method(&inner, name, args, named, span) {
                Some(r)
            } else if name == vis_hir::builtin_method::SHOW_UNIVERSAL.ten && self.co_show(&inner) {
                self.arity(args, 0, name, span);
                Some((Type::Str, false))
            } else {
                None
            }
        } else if let Some(r) = self.kiem_user_method(&inner, name, args, named, span) {
            Some(r)
        } else if let Some(t) = self.kiem_method(&inner, name, args, span, ten_span) {
            Some((t, false))
        } else {
            super::expr::phu::kiem_std_method(self, &inner, name, args, span).map(|t| (t, false))
        };
        let ret = match ret_opt {
            Some((t, true)) => return t,
            Some((t, false)) => t,
            None => {
                if inner.is_error() {
                    return Type::Error;
                }
                // **ST-526a (VD-620)**: inner `Unknown` ⇒ trả `Opt[Unknown]`,
                // không biến thành `VS0403` sai mã (args đã kiểm qua `kiem_method`).
                if inner.is_unknown() {
                    return Type::Opt(Box::new(Type::Unknown));
                }
                // **ST-516 S4**: giữ nguyên văn chẩn đoán cũ cho set/stream khi
                // mọi bước trên đều trượt (hai nhánh này trước đây dừng ở
                // `kiem_method` bằng đúng hai câu này).
                match &inner {
                    Type::Set(_) => {
                        let goi_y = (name == "contains").then(|| {
                            Box::new(vis_syntax::Suggestion {
                                title: "Thay `contains` bằng `has`".to_string(),
                                span: ten_span,
                                replacement: "has".to_string(),
                            })
                        });
                        self.diag_goi_y_mau(
                            MISMATCH,
                            "t0007",
                            span,
                            goi_y,
                            &[(name).to_string(), (goi_y_set(name)).to_string()],
                        );
                        return Type::Error;
                    }
                    Type::Stream(_) => {
                        self.diag_mau(
                            MISMATCH,
                            "t0008",
                            span,
                            std::slice::from_ref(&(name).to_string()),
                        );
                        return Type::Error;
                    }
                    _ => {}
                }
                // Bản ghi/enum: giữ mã "không có trường" `VS0405` (cùng sổ với `?.f` lạ) nhưng nói
                // rõ **phương thức** để không gợi ý sai; kiểu khác giữ `VS0403` như gọi phương thức
                // thường trên kiểu không có phương thức.
                let (code, what) = match &inner {
                    Type::Record(_) | Type::Enum(_) => (vis_diag::ma_truong(), "phương thức"),
                    _ => (NO_FIELD, "phương thức"),
                };
                self.diag_msg(
                    code,
                    format!(
                        "`{}` không có {what} `{name}` (VD-269 — kiểm tra `impl`/tên)",
                        self.show(&inner)
                    ),
                    span,
                    vis_diag::MsgId::NoMethod,
                    vec![self.show(&inner), name.to_string()],
                );
                return Type::Error;
            }
        };
        vis_hir::nang_optional(ret)
    }
}

/// **ST-654 (VD-713)**: gợi ý method `set` quen thuộc từ Java/JS.
fn goi_y_set(name: &str) -> &'static str {
    match name {
        "contains" => " — gợi ý: dùng `has`",
        _ => "",
    }
}
