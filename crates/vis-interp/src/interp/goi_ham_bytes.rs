// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1679/ST-1682 (v0.82.0/v0.83.0)** — đường nhanh vị từ và tra/đếm `bytes.*` một
//! đối số trong interpreter, tách khỏi `goi_ham.rs` để giữ trần 1.000 dòng/tệp nguồn.

use super::*;

impl<'a> Interp<'a> {
    /// **ST-1679 (v0.82.0)**: `bytes.starts_with`/`ends_with`/`contains` + ba biến thể
    /// `*_ignore_ascii_case` một đối số — eval `sub` đúng một lần; sai kiểu rơi
    /// `builtin::method` với giá trị đã eval để giữ trap.
    /// **ST-1682 (v0.83.0)**: mở rộng thêm `index_of`, `count`, `find_ignore_ascii_case`,
    /// `count_ignore_ascii_case` (cùng helper, giữ đúng semantics stdlib: needle rỗng ⇒
    /// `Some(0)` cho find / `len+1` cho count; count không chồng lấn).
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
            (Value::Bytes(d), Value::Bytes(n)) => Ok(match name {
                "starts_with" => Value::Bool(d.starts_with(n.as_slice())),
                "ends_with" => Value::Bool(d.ends_with(n.as_slice())),
                "contains" => Value::Bool(
                    n.is_empty()
                        || (n.len() <= d.len() && d.windows(n.len()).any(|w| w == n.as_slice())),
                ),
                "starts_with_ignore_ascii_case" => Value::Bool(
                    d.len() >= n.len() && d[..n.len()].eq_ignore_ascii_case(n.as_slice()),
                ),
                "ends_with_ignore_ascii_case" => Value::Bool(
                    d.len() >= n.len() && d[d.len() - n.len()..].eq_ignore_ascii_case(n.as_slice()),
                ),
                "contains_ignore_ascii_case" => Value::Bool(
                    n.is_empty()
                        || (n.len() <= d.len()
                            && d.windows(n.len())
                                .any(|w| w.eq_ignore_ascii_case(n.as_slice()))),
                ),
                "index_of" => {
                    let pos = if n.is_empty() {
                        Some(0)
                    } else if n.len() > d.len() {
                        None
                    } else {
                        d.windows(n.len()).position(|w| w == n.as_slice())
                    };
                    Value::opt(pos.map(|i| Value::Int(i as i64)))
                }
                "find_ignore_ascii_case" => {
                    let pos = if n.is_empty() {
                        Some(0)
                    } else if n.len() > d.len() {
                        None
                    } else {
                        d.windows(n.len())
                            .position(|w| w.eq_ignore_ascii_case(n.as_slice()))
                    };
                    Value::opt(pos.map(|i| Value::Int(i as i64)))
                }
                "count" => {
                    let count = if n.is_empty() {
                        d.len() as i64 + 1
                    } else if n.len() > d.len() {
                        0
                    } else {
                        let mut count = 0i64;
                        let mut i = 0usize;
                        while i + n.len() <= d.len() {
                            if &d[i..i + n.len()] == n.as_slice() {
                                count += 1;
                                i += n.len();
                            } else {
                                i += 1;
                            }
                        }
                        count
                    };
                    Value::Int(count)
                }
                _ => {
                    let count = if n.is_empty() {
                        d.len().saturating_add(1)
                    } else if n.len() > d.len() {
                        0
                    } else {
                        let mut count = 0usize;
                        let mut i = 0usize;
                        while i + n.len() <= d.len() {
                            if d[i..i + n.len()].eq_ignore_ascii_case(n.as_slice()) {
                                count += 1;
                                i += n.len();
                            } else {
                                i += 1;
                            }
                        }
                        count
                    };
                    Value::Int(count as i64)
                }
            }),
            (_, sub) => crate::builtin::method(self, recv, name, vec![sub], span),
        }
    }
}
