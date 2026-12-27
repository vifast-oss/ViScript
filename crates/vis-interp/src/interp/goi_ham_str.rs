// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1688 (v0.85.0)** — đường nhanh `str` một đối số trong interpreter, tách khỏi
//! `goi_ham.rs` để giữ trần 1.000 dòng/tệp nguồn.

use super::*;

impl<'a> Interp<'a> {
    /// **ST-1655/ST-1658 (v0.74.0/v0.75.0)**: đường nhanh `str.contains`/`starts_with`/
    /// `ends_with` một đối số — eval receiver trước (đã ở `eval_call`), eval `sub` đúng một
    /// lần, trả `Bool`; đối số không phải `str` rơi `builtin::method` với giá trị đã eval để
    /// giữ nguyên thông điệp trap.
    /// **ST-1688 (v0.85.0)**: mở rộng thêm `find`/`rfind` (vị trí scalar `Option[int]`, đúng
    /// `strfind`), `count` (không chồng lấn, needle rỗng ⇒ len_scalar+1), `strip_prefix`/
    /// `strip_suffix` (`Option[str]`, affix rỗng ⇒ nguyên chuỗi) — cùng bỏ hai `format!` R5c.
    /// **ST-1691 (v0.86.0)**: thêm `remove_prefix`/`remove_suffix` (`str`, không khớp ⇒ nguyên
    /// chuỗi), `split_once`/`rsplit_once` (`Option[list[str]]` đúng 2 phần) và `matches`
    /// (`list[str]` không chồng lấn, needle rỗng đúng Rust).
    #[inline(never)]
    pub(super) fn str_nhanh(
        &mut self,
        recv: Value,
        name: &str,
        arg: &HExpr,
        span: Span,
    ) -> R<Value> {
        let sub = self.eval(arg)?;
        match (&recv, sub) {
            (Value::Str(s), Value::Str(sub)) => {
                let n = sub.as_str();
                let vi_tri = |b: Option<usize>| {
                    Value::opt(b.map(|b| Value::Int(s[..b].chars().count() as i64)))
                };
                let kq = match name {
                    "contains" => Value::Bool(s.contains(n)),
                    "starts_with" => Value::Bool(s.starts_with(n)),
                    "ends_with" => Value::Bool(s.ends_with(n)),
                    "find" => vi_tri(s.find(n)),
                    "rfind" => {
                        if n.is_empty() {
                            Value::opt(Some(Value::Int(s.chars().count() as i64)))
                        } else {
                            vi_tri(s.rfind(n))
                        }
                    }
                    "count" => Value::Int(s.matches(n).count() as i64),
                    "strip_prefix" => Value::opt(s.strip_prefix(n).map(|x| Value::Str(x.into()))),
                    "strip_suffix" => Value::opt(s.strip_suffix(n).map(|x| Value::Str(x.into()))),
                    "remove_prefix" => Value::Str(s.strip_prefix(n).unwrap_or(s).into()),
                    "remove_suffix" => Value::Str(s.strip_suffix(n).unwrap_or(s).into()),
                    "split_once" => Value::opt(s.split_once(n).map(|(a, b)| {
                        Value::list(vec![Value::Str(a.into()), Value::Str(b.into())])
                    })),
                    "rsplit_once" => Value::opt(s.rsplit_once(n).map(|(a, b)| {
                        Value::list(vec![Value::Str(a.into()), Value::Str(b.into())])
                    })),
                    _ => Value::list(s.matches(n).map(|x| Value::Str(x.into())).collect()),
                };
                Ok(kq)
            }
            (_, sub) => crate::builtin::method(self, recv, name, vec![sub], span),
        }
    }
}
