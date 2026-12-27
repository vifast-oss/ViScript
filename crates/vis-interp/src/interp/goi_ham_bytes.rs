// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1679 (v0.82.0)** — đường nhanh vị từ `bytes.*` một đối số trong interpreter,
//! tách khỏi `goi_ham.rs` để giữ trần 1.000 dòng/tệp nguồn.

use super::*;

impl<'a> Interp<'a> {
    /// **ST-1679 (v0.82.0)**: đường nhanh `bytes.starts_with`/`ends_with`/`contains` và ba
    /// biến thể `*_ignore_ascii_case` một đối số — eval `sub` đúng một lần, trả `Bool`;
    /// đối số không phải `bytes` rơi `builtin::method` với giá trị đã eval để giữ trap.
    #[inline(never)]
    pub(super) fn bytes_contains_nhanh(
        &mut self,
        recv: Value,
        name: &str,
        arg: &HExpr,
        span: Span,
    ) -> R<Value> {
        let sub = self.eval(arg)?;
        match (&recv, sub) {
            (Value::Bytes(d), Value::Bytes(n)) => Ok(Value::Bool(match name {
                "starts_with" => d.starts_with(n.as_slice()),
                "ends_with" => d.ends_with(n.as_slice()),
                "contains" => {
                    n.is_empty()
                        || (n.len() <= d.len() && d.windows(n.len()).any(|w| w == n.as_slice()))
                }
                "starts_with_ignore_ascii_case" => {
                    d.len() >= n.len() && d[..n.len()].eq_ignore_ascii_case(n.as_slice())
                }
                "ends_with_ignore_ascii_case" => {
                    d.len() >= n.len() && d[d.len() - n.len()..].eq_ignore_ascii_case(n.as_slice())
                }
                _ => {
                    n.is_empty()
                        || (n.len() <= d.len()
                            && d.windows(n.len())
                                .any(|w| w.eq_ignore_ascii_case(n.as_slice())))
                }
            })),
            (_, sub) => crate::builtin::method(self, recv, name, vec![sub], span),
        }
    }
}
