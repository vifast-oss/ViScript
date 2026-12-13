// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318c** — kiểm **toán tử nhị phân** (`kiem_bin`, nguyên văn từ `tyck/expr.rs`; 0 đổi
//! hành vi/chẩn đoán).

use vis_hir::hir::BinOp;
use vis_hir::ty::Type;

use super::super::{num, Checker, ARG_COUNT, MISMATCH, RANGE_KHONG_INT, TOAN_TU};
use super::phu::{is_percent_float, la_cap};

impl<'a> Checker<'a> {
    /// **ST-821** — kiểm `a in b` / `a not in b` (đã hạ thành `$in(a, b)`): vế phải phải là
    /// `list[T]`, `set[T]`, `map[K, V]` (kiểm `a: K`), `str` (kiểm `a: str`) hoặc `range[int]`
    /// (kiểm `a: int`). Mã: `VS0412` cho vế trái sai kiểu, `VS0414` cho vế phải ngoài 5 loại,
    /// `VS0416` cho range không phải `int`.
    pub(super) fn kiem_in(&mut self, args: &[vis_hir::hir::HExpr], span: vis_syntax::Span) -> Type {
        if args.len() != 2 {
            self.diag(ARG_COUNT, "toán tử `in` cần đúng hai vế", span);
            return Type::Error;
        }
        let ta = self.kiem_expr(&args[0]);
        let tb = self.kiem_expr(&args[1]);
        if ta.is_error() || tb.is_error() {
            return Type::Bool;
        }
        if ta.is_unknown() || tb.is_unknown() {
            return Type::Unknown;
        }
        if self.la_than(&ta) || self.la_than(&tb) {
            return Type::Bool;
        }
        let want = match &tb {
            Type::List(e) | Type::Set(e) => (**e).clone(),
            Type::Map(k, _) => (**k).clone(),
            Type::Str => Type::Str,
            Type::TypeRef { name, args } if name == "range" => match args.first() {
                Some(Type::Int) | None => Type::Int,
                Some(Type::Error) => return Type::Bool,
                Some(other) => {
                    self.diag(
                        RANGE_KHONG_INT,
                        format!(
                            "`in` chỉ hỗ trợ range `int`, được range `{}`",
                            self.show(other)
                        ),
                        span,
                    );
                    return Type::Bool;
                }
            },
            // Giá trị động (`dyn`): runtime phân xử theo `Value` (gương `flow.rs`).
            Type::DynTrait(_) => return Type::Bool,
            other => {
                self.diag(
                    TOAN_TU,
                    format!(
                        "toán tử `in` không hỗ trợ kiểu vế phải `{}` — cần `list`/`set`/`map`/`str`/`range`",
                        self.show(other)
                    ),
                    span,
                );
                return Type::Bool;
            }
        };
        let l_lit = matches!(
            &args[0],
            vis_hir::hir::HExpr::Lit { lit, .. } if lit.kind == vis_hir::hir::LitKind::Int
        );
        let (pa, pw) = num::promote(&ta, &want, l_lit, false);
        if !self.same(&pa, &pw) {
            self.diag(
                MISMATCH,
                format!(
                    "`in`: cần `{}` ở vế trái, được `{}`",
                    self.show(&want),
                    self.show(&ta)
                ),
                args[0].span(),
            );
        }
        Type::Bool
    }

    pub(super) fn kiem_bin(
        &mut self,
        op: BinOp,
        (l, r): (&Type, &Type),
        (l_lit, r_lit): (bool, bool),
        (lspan, rspan): (vis_syntax::Span, vis_syntax::Span),
        span: vis_syntax::Span,
    ) -> Type {
        match op {
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::FloorDiv
            | BinOp::Rem
            | BinOp::Pow
            | BinOp::Range
            | BinOp::RangeIncl => {
                // **ST-515 lát E (carve toán tử-T)**: toán tử chạm tham số kiểu của thân đang
                // kiểm (`a + b`, `x + 1` với `x: T`) không có bound để chứng minh tĩnh — trả
                // chính `T` và để runtime phân xử (trap `VS0501` nếu instantiation không hỗ
                // trợ), như triết lý ST-28 nhưng thu hẹp đúng thân generic. Khoảng `a..b`
                // loại khỏi carve: kết quả phải là `range[T]`, trả `T` sẽ sai kiểu thầm lặng.
                if !matches!(op, BinOp::Range | BinOp::RangeIncl) {
                    if self.la_than(l) {
                        return l.clone();
                    }
                    if self.la_than(r) {
                        return r.clone();
                    }
                }
                match num::so_hoc(op, l, r, l_lit, r_lit) {
                    Some(t) => t,
                    None => {
                        // **R9 (VD-178)**: toán tử không hỗ trợ cho kiểu ⇒ `VS0414` (tách khỏi `VS0412`).
                        // **ST-624 (VD-690)**: range không phải `int` là `VS0416`, thay vì câu
                        // “`float` và `float` không cùng kiểu/đơn vị” vô nghĩa.
                        if matches!(op, BinOp::Range | BinOp::RangeIncl) {
                            self.diag(
                                RANGE_KHONG_INT,
                                format!(
                                    "`{}` chỉ hỗ trợ `int`, được `{}` và `{}`",
                                    op.text(),
                                    self.show(l),
                                    self.show(r)
                                ),
                                span,
                            );
                            return Type::Error;
                        }
                        // **ST-625 (VD-691)**: hai vế **cùng kiểu** nhưng toán tử không hỗ trợ
                        // (`bool + bool`, `"a" - "b"`, `1.5 % 2.0`) — câu "không cùng kiểu/đơn vị"
                        // là sai; nói rõ kiểu không hỗ trợ.
                        // **ST-687 (VD-739)**: `7.0 // 2`, `7 % 2.0` là phản xạ Python —
                        // `//`/`%` chỉ cho `int`, nêu công thức float thay thế.
                        let goi_y_float = if matches!(op, BinOp::FloorDiv | BinOp::Rem)
                            && (matches!(l, Type::Float) || matches!(r, Type::Float))
                        {
                            if op == BinOp::FloorDiv {
                                " — gợi ý: `//` chỉ cho `int`; float dùng `math.floor(a / b)`"
                            } else {
                                " — gợi ý: `%` chỉ cho `int`; float dùng `a - math.floor(a / b) * b`"
                            }
                        } else {
                            ""
                        };
                        if l == r && !l.is_error_or_unknown() {
                            self.diag(
                                super::super::TOAN_TU,
                                format!(
                                    "toán tử `{}` không hỗ trợ kiểu `{}`{}",
                                    op.text(),
                                    self.show(l),
                                    goi_y_float
                                ),
                                span,
                            );
                        } else {
                            // **ST-612 (VD-679)**: `str + int` là lỗi phổ biến — gợi ý f-string/`str(x)`.
                            let goi_y = if op == BinOp::Add
                                && (matches!(l, Type::Str) != matches!(r, Type::Str))
                            {
                                " — gợi ý: ghép chuỗi bằng f-string \"…{x}\" hoặc `str(x)`"
                            } else {
                                goi_y_float
                            };
                            self.diag(
                                super::super::TOAN_TU,
                                format!(
                                    "toán tử `{}`: `{}` và `{}` không cùng kiểu/đơn vị{}",
                                    op.text(),
                                    self.show(l),
                                    self.show(r),
                                    goi_y
                                ),
                                span,
                            );
                        }
                        Type::Error
                    }
                }
            }
            BinOp::Coalesce => {
                let inner = match l {
                    Type::Opt(i) => (**i).clone(),
                    Type::Error => return Type::Error,
                    Type::Unknown => return Type::Unknown,
                    other => {
                        // **ST-634 (VD-699)**: nêu cách sửa thay vì chỉ báo kiểu.
                        let other_s = self.show(other);
                        self.diag_msg(
                            MISMATCH,
                            format!(
                                "`??` cần vế trái kiểu `T?`, được `{other_s}` — nếu vế trái không thể `None` thì bỏ `??`, nếu có thể thì bọc `Some(…)`"
                            ),
                            lspan,
                            vis_diag::MsgId::TypeMismatch,
                            vec![String::new(), "T?".to_string(), other_s],
                        );
                        return Type::Error;
                    }
                };
                self.coerce_lit(r, &inner, rspan, "`??`", r_lit);
                inner
            }
            BinOp::Eq | BinOp::Ne => {
                // **ST-72 (VD-106 (1))**: `cap` là quyền — **không** so sánh được.
                if la_cap(l) || la_cap(r) {
                    self.diag(
                        MISMATCH,
                        format!("`cap` không so sánh được (`{}`)", self.show(l)),
                        span,
                    );
                    return Type::Bool;
                }
                if matches!(l, Type::Fn(..)) || matches!(r, Type::Fn(..)) {
                    self.diag(MISMATCH, "không so sánh được hàm (VD-43 #4)", span);
                    return Type::Bool;
                }
                if is_percent_float(l, r) {
                    return Type::Bool;
                }
                // **ST-530b (#251)**: `{error}` phục hồi giữ `bool`; vế `Unknown`
                // (lambda chưa chú thích) lan `Unknown` để cổng kiểu-cuối bắt ở biên
                // annot, không rửa thành `bool` sạch.
                if l.is_error() || r.is_error() {
                    return Type::Bool;
                }
                if l.is_unknown() || r.is_unknown() {
                    return Type::Unknown;
                }
                let (a, b) = num::promote(l, r, l_lit, r_lit);
                if !self.same(&a, &b) {
                    let goi_y = self.goi_y_option(&a, &b, false);
                    let (l_s, r_s) = (self.show(l), self.show(r));
                    self.diag_msg(
                        MISMATCH,
                        format!("so sánh khác kiểu: `{l_s}` và `{r_s}`{goi_y}"),
                        span,
                        vis_diag::MsgId::CompareMismatch,
                        vec![l_s, r_s],
                    );
                }
                Type::Bool
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                // `{error}` lan truyền im lặng; `Unknown` lan `Unknown` (ST-530b #251).
                if l.is_error() || r.is_error() {
                    return Type::Bool;
                }
                if l.is_unknown() || r.is_unknown() {
                    return Type::Unknown;
                }
                // **ST-515 lát E**: so thứ tự chạm `T` trần ⇒ `bool` (cùng carve số học; runtime
                // phân xử theo instantiation) — nếu không, `ordered(T)=false` ở `num.rs` sẽ
                // chối mọi `x < y` trong thân generic.
                if self.la_than(l) || self.la_than(r) {
                    return Type::Bool;
                }
                // ST-12b (MAJOR #6): `percent` so sánh `float` **theo tỉ lệ** (§3.1/§3.6).
                if is_percent_float(l, r) {
                    return Type::Bool;
                }
                let (a, b) = num::promote(l, r, l_lit, r_lit);
                if !self.same(&a, &b) {
                    let goi_y = self.goi_y_option(&a, &b, true);
                    self.diag(
                        MISMATCH,
                        format!(
                            "so sánh thứ tự cần cùng kiểu sắp được: `{}` và `{}`{goi_y}",
                            self.show(l),
                            self.show(r)
                        ),
                        span,
                    );
                } else if !num::ordered(&a) {
                    // **ST-625 (VD-691)**: cùng kiểu nhưng không sắp được (vd `bool`) ⇒ câu rõ.
                    self.diag(
                        MISMATCH,
                        format!("so sánh thứ tự không hỗ trợ `{}`", self.show(&a)),
                        span,
                    );
                }
                Type::Bool
            }
            BinOp::And | BinOp::Or => {
                if !matches!(l, Type::Bool | Type::Error | Type::Unknown)
                    || !matches!(r, Type::Bool | Type::Error | Type::Unknown)
                {
                    self.diag(
                        MISMATCH,
                        format!(
                            "`{}` cần `bool`, được `{}` và `{}`",
                            op.text(),
                            self.show(l),
                            self.show(r)
                        ),
                        span,
                    );
                }
                // **ST-530b (#251)**: vế `Unknown` ⇒ kết quả `Unknown` (không rửa `bool`).
                if l.is_error() || r.is_error() {
                    Type::Bool
                } else if l.is_unknown() || r.is_unknown() {
                    Type::Unknown
                } else {
                    Type::Bool
                }
            }
            BinOp::Pipe => match r {
                Type::Fn(params, ret) => {
                    if params.len() == 1 {
                        let p = params[0].clone();
                        self.coerce(l, &p, lspan, "`|>`");
                    } else {
                        // **ST-817b**: pipe luôn chèn 1 đối số ⇒ hàm 0 đối số cũng là
                        // `VS0401` tĩnh (trước đây lọt rồi trap `VS0501` lúc chạy).
                        self.diag(
                            ARG_COUNT,
                            format!("`|>` cần hàm **một** đối số, hàm này nhận {}", params.len()),
                            span,
                        );
                    }
                    (**ret).clone()
                }
                Type::Error => Type::Error,
                Type::Unknown => Type::Unknown,
                other => {
                    self.diag(
                        MISMATCH,
                        format!("`|>` cần hàm ở vế phải, được `{}`", self.show(other)),
                        span,
                    );
                    Type::Error
                }
            },
        }
    }
}

impl<'a> Checker<'a> {
    /// **ST-634 (VD-699)**: khi đúng một vế là `Option` và phần trong khớp vế kia, nêu rõ
    /// vế nào `Option` + cách bóc. `thu_tu` chọn gợi ý so sánh thứ tự (Option không sắp được).
    fn goi_y_option(&self, a: &Type, b: &Type, thu_tu: bool) -> String {
        let (ben, inner) = match (a, b) {
            (Type::Opt(i), other) if self.same(i, other) => ("trái", i),
            (other, Type::Opt(i)) if self.same(other, i) => ("phải", i),
            _ => return String::new(),
        };
        if thu_tu {
            format!(
                " — vế {ben} là `Option` (bên trong `{}`): bóc bằng `(x ?? …)` hoặc `match` trước khi so sánh thứ tự",
                self.show(inner)
            )
        } else {
            format!(
                " — vế {ben} là `Option` (bên trong `{}`): thử `x == Some(…)`, `(x ?? …) == …`, hoặc `match x:` với `Some(v): …`/`None: …`",
                self.show(inner)
            )
        }
    }
}
