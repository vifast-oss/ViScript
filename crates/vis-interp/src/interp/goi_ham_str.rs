// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1688 (v0.85.0), ST-1694 (v0.87.0), ST-1700 (v0.89.0)** — đường nhanh `str` (một đối số, không đối số,
//! và vị từ) trong interpreter, tách khỏi `goi_ham.rs` để giữ trần 1.000 dòng/tệp nguồn.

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
    /// **ST-1694 (v0.87.0)**: thêm `split` (sep rỗng ⇒ tách scalar không sinh phần rỗng đầu,
    /// đúng `strsplit` VS) và `trim_matches`/`trim_start_matches`/`trim_end_matches` (tập
    /// scalar `chars`, đúng `strtrim` VS).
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
                    "split" => Value::list(if n.is_empty() {
                        s.chars().map(|c| Value::Str(c.to_string())).collect()
                    } else {
                        s.split(n).map(|x| Value::Str(x.into())).collect()
                    }),
                    "trim_matches" | "trim_start_matches" | "trim_end_matches" => {
                        let thuoc = |c: char| n.chars().any(|x| x == c);
                        Value::Str(
                            match name {
                                "trim_start_matches" => s.trim_start_matches(thuoc),
                                "trim_end_matches" => s.trim_end_matches(thuoc),
                                _ => s.trim_matches(thuoc),
                            }
                            .to_string(),
                        )
                    }
                    _ => Value::list(s.matches(n).map(|x| Value::Str(x.into())).collect()),
                };
                Ok(kq)
            }
            (_, sub) => crate::builtin::method(self, recv, name, vec![sub], span),
        }
    }

    /// **ST-1661/ST-1664 (v0.76.0/v0.77.0)**: đường nhanh họ vị từ `str` không đối số
    /// (`is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`,
    /// `is_ascii_whitespace`, `is_alphabetic`, `is_blank`) — bỏ R5c `format!` hai lần +
    /// `Vec` args + dispatch mỗi lời gọi; giữ đúng hợp đồng stdlib (`is_ascii`/`is_blank`
    /// rỗng ⇒ true; `is_ascii_*` còn lại rỗng ⇒ false; `is_alphabetic` theo Unicode).
    #[inline(never)]
    pub(super) fn str_pred_nhanh(&self, recv: &Value, name: &str) -> Option<bool> {
        let Value::Str(s) = recv else {
            return None;
        };
        let b = match name {
            "is_ascii" => s.is_ascii(),
            "is_ascii_digit" => !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()),
            "is_ascii_alphabetic" => !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic()),
            "is_ascii_alphanumeric" => {
                !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric())
            }
            "is_ascii_whitespace" => !s.is_empty() && s.chars().all(|c| c.is_ascii_whitespace()),
            "is_alphabetic" => !s.is_empty() && s.chars().all(|c| c.is_alphabetic()),
            "is_blank" => s.chars().all(|c| c.is_whitespace()),
            _ => return None,
        };
        Some(b)
    }

    /// **ST-1667 (v0.78.0)**: đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số —
    /// bỏ R5c `format!` hai lần + `Vec` args + dispatch; nếu không cắt byte nào thì trả lại
    /// chính `recv` (khỏi cấp phát `String`), còn lại cắt theo `str::trim*` rồi `to_string`.
    #[inline(never)]
    pub(super) fn str_trim_nhanh(&self, recv: Value, name: &str) -> Value {
        let same_len = match &recv {
            Value::Str(s) => {
                let t = match name {
                    "trim" => s.trim(),
                    "trim_start" => s.trim_start(),
                    _ => s.trim_end(),
                };
                t.len() == s.len()
            }
            _ => return recv,
        };
        if same_len {
            return recv;
        }
        let Value::Str(s) = recv else {
            unreachable!("chỗ gọi đã kiểm receiver Str");
        };
        Value::Str(
            match name {
                "trim" => s.trim(),
                "trim_start" => s.trim_start(),
                _ => s.trim_end(),
            }
            .to_string(),
        )
    }

    /// **ST-1670 (v0.79.0)**: đường nhanh `str.upper`/`str.lower` không đối số — bỏ R5c
    /// `format!` hai lần + `Vec` args + dispatch; giữ đúng `str::to_uppercase`/
    /// `to_lowercase` (Unicode) và trần `STR_MAX_BYTES`; vượt trần rơi đường cũ để giữ
    /// nguyên thông điệp trap.
    #[inline(never)]
    pub(super) fn str_case_nhanh(&mut self, recv: Value, name: &str, span: Span) -> R<Value> {
        let out = match &recv {
            Value::Str(s) => {
                if name == "upper" {
                    s.to_uppercase()
                } else {
                    s.to_lowercase()
                }
            }
            _ => return crate::builtin::method(self, recv, name, vec![], span),
        };
        if out.len() > vis_core::limits::STR_MAX_BYTES {
            return crate::builtin::method(self, recv, name, vec![], span);
        }
        Ok(Value::Str(out))
    }

    /// **ST-1673 (v0.80.0)**: đường nhanh `str.byte_len`/`char_count`/`reverse` không đối
    /// số — bỏ R5c `format!` hai lần + `Vec` args + dispatch; giữ đúng `s.len()`,
    /// `s.chars().count()` và `s.chars().rev().collect()` (scalar Unicode).
    #[inline(never)]
    pub(super) fn str_meta_nhanh(&self, recv: &Value, name: &str) -> Option<Value> {
        let Value::Str(s) = recv else {
            return None;
        };
        Some(match name {
            "byte_len" => Value::Int(s.len() as i64),
            "char_count" => Value::Int(s.chars().count() as i64),
            "reverse" => Value::Str(s.chars().rev().collect()),
            "lines" => Value::list(s.lines().map(|x| Value::Str(x.into())).collect()),
            "split_whitespace" => {
                Value::list(s.split_whitespace().map(|x| Value::Str(x.into())).collect())
            }
            _ => return None,
        })
    }

    /// **ST-1676 (v0.81.0)**: đường nhanh `str.parse_int`/`parse_float`/`parse_bool` không
    /// đối số — bỏ R5c `format!` hai lần + `Vec` args + dispatch; giữ đúng
    /// `str::parse::<i64>()`, `f64` hữu hạn (từ chối inf/NaN/tràn) và bool chỉ
    /// `"true"`/`"false"` phân biệt hoa thường.
    #[inline(never)]
    pub(super) fn str_parse_nhanh(&self, recv: &Value, name: &str) -> Option<Value> {
        let Value::Str(s) = recv else {
            return None;
        };
        Some(match name {
            "parse_int" => Value::opt(s.parse::<i64>().ok().map(Value::Int)),
            "parse_float" => Value::opt(
                s.parse::<f64>()
                    .ok()
                    .filter(|f| f.is_finite())
                    .map(Value::Float),
            ),
            _ => Value::opt(match s.as_str() {
                "true" => Some(Value::Bool(true)),
                "false" => Some(Value::Bool(false)),
                _ => None,
            }),
        })
    }

    /// **ST-1700 (v0.89.0)**: `str.replace`/`replace_first`/`replace_last` hai đối số —
    /// eval `from`/`to` đúng một lần; kiểm trần `STR_MAX_BYTES` đúng `kiem_ket_thay` (vượt
    /// trần/sai kiểu rơi `builtin::method` giữ nguyên trap); `replace` khớp không chồng lấn,
    /// `replace_first` lần đầu, `replace_last` lần cuối (`from` rỗng đúng Rust).
    #[inline(never)]
    pub(super) fn str_thay_nhanh(
        &mut self,
        recv: Value,
        name: &str,
        args: &[HExpr],
        span: Span,
    ) -> R<Value> {
        let tu = self.eval(&args[0])?;
        let den = self.eval(&args[1])?;
        if let (Value::Str(s), Value::Str(tu), Value::Str(den)) = (&recv, &tu, &den) {
            let lan = if tu.is_empty() {
                match name {
                    "replace" => s.chars().count() + 1,
                    _ => 1,
                }
            } else {
                match name {
                    "replace" => s.match_indices(tu.as_str()).count(),
                    _ => usize::from(s.contains(tu.as_str())),
                }
            };
            let giam = lan.saturating_mul(tu.len());
            let tang = lan.saturating_mul(den.len());
            let tong = s.len().saturating_sub(giam).saturating_add(tang);
            if tong <= vis_core::limits::STR_MAX_BYTES {
                let out = match name {
                    "replace" => s.replace(tu.as_str(), den.as_str()),
                    "replace_first" => s.replacen(tu.as_str(), den.as_str(), 1),
                    _ => match s.rfind(tu.as_str()) {
                        Some(i) => {
                            let mut o = String::with_capacity(s.len() - tu.len() + den.len());
                            o.push_str(&s[..i]);
                            o.push_str(den);
                            o.push_str(&s[i + tu.len()..]);
                            o
                        }
                        None => s.clone(),
                    },
                };
                return Ok(Value::Str(out));
            }
        }
        crate::builtin::method(self, recv, name, vec![tu, den], span)
    }
}
