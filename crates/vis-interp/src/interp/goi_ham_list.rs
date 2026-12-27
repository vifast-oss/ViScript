// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1685 (v0.84.0)** — đường nhanh tra cứu một đối số `list.*`/`map.*`/`bytes.*`
//! trong interpreter, tách khỏi `goi_ham.rs` để giữ trần 1.000 dòng/tệp nguồn.

use super::*;

impl<'a> Interp<'a> {
    /// **ST-1685 (v0.84.0)**: `list.contains`/`index_of`/`last_index_of` một đối số —
    /// eval `value` đúng một lần; so bằng `vis_core::value::eq` đúng semantics `indexof::tim`;
    /// `index_of`/`last_index_of` trả `Option[int]`, `contains` trả `Bool`.
    #[inline(never)]
    pub(super) fn list_tim_nhanh(
        &mut self,
        recv: Value,
        name: &str,
        arg: &HExpr,
        span: Span,
    ) -> R<Value> {
        let value = self.eval(arg)?;
        if let Value::List(xs) = &recv {
            let kq = match name {
                "contains" => Value::Bool(xs.iter().any(|x| vis_core::value::eq(x, &value))),
                "index_of" => Value::opt(
                    xs.iter()
                        .position(|x| vis_core::value::eq(x, &value))
                        .map(|i| Value::Int(i as i64)),
                ),
                _ => Value::opt(
                    xs.iter()
                        .rposition(|x| vis_core::value::eq(x, &value))
                        .map(|i| Value::Int(i as i64)),
                ),
            };
            return Ok(kq);
        }
        crate::builtin::method(self, recv, name, vec![value], span)
    }
}
