// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1242** — gợi ý kiểu cho `std.*` (tách khỏi `builtin.rs` giữ trần dòng).

use vis_hir::ty::Type;

use super::super::{Checker, MISMATCH};

impl Checker<'_> {
    /// **ST-685 (VD-737)** — thay câu `VS0412` chung bằng gợi ý đúng khi chỉ lệch
    /// `list[float]` ↔ `list[int]` hoặc `float` ↔ `int` ở các hàm hay gặp. Trả `true` khi
    /// đã phát chẩn đoán (người gọi bỏ qua `hop_nhat` để không lặp).
    pub(super) fn goi_y_kieu(
        &mut self,
        ngan: &str,
        mong: &vis_hir::stdlib::Ty,
        that: &Type,
        span: vis_syntax::Span,
    ) -> bool {
        // **ST-703 (VD-754)**: `hash.crc32` nhận `bytes`; người dùng hay truyền `str`/`list[int]`.
        if ngan == "hash.crc32" {
            let goi_y = match that {
                Type::Str => Some(" — gợi ý: `bytes.from_str(s)`"),
                Type::List(_) => Some(" — gợi ý: `bytes.from_list(xs)` (trả `Result`)"),
                _ => None,
            };
            if let Some(goi_y) = goi_y {
                self.diag_mau(
                    MISMATCH,
                    "t0255",
                    span,
                    &[(self.show(that)).to_string(), (goi_y).to_string()],
                );
                return true;
            }
        }
        if let vis_hir::stdlib::Ty::List(inner) = mong {
            if matches!(**inner, vis_hir::stdlib::Ty::Float)
                && matches!(that, Type::List(e) if matches!(**e, Type::Int))
            {
                self.diag_mau(
                    MISMATCH,
                    "t0256",
                    span,
                    std::slice::from_ref(&(ngan).to_string()),
                );
                return true;
            }
        }
        if matches!(mong, vis_hir::stdlib::Ty::Float) && matches!(that, Type::Int) {
            let goi_y = match ngan {
                "math.abs" => " — dùng `math.abs_int`",
                "math.min" => " — dùng `math.min_int`",
                "math.max" => " — dùng `math.max_int`",
                "math.clamp" => " — dùng `math.clamp_int`",
                "math.signum" => " — dùng `math.signum_int`",
                "math.pow" => " — luỹ thừa `int` dùng toán tử `**`",
                "str.to_fixed" => " — dùng `float(n)`",
                _ => return false,
            };
            self.diag_mau(
                MISMATCH,
                "t0257",
                span,
                &[(ngan).to_string(), (goi_y).to_string()],
            );
            return true;
        }
        false
    }
}
