// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A4** — hàm tự do dùng chung của `lower::expr` (`first_known`, `giai_escape`,
//! `tach_spec`, `bo_opt`), tách khỏi `expr.rs` để giữ tệp ≤ 1.000 dòng (**chỉ di chuyển mã**).
//! `expr.rs` re-export `pub(super) use tien_ich::*;` nên `chuoi.rs`/`goi/*` giữ nguyên `super::*`.

use super::*;

/// Kiểu "đã biết" đầu tiên trong danh sách; `Type::Error` nếu không có.
pub(crate) fn first_known(it: impl Iterator<Item = Type>) -> Type {
    for t in it {
        if !t.is_error_or_unknown() {
            return t;
        }
    }
    Type::Unknown
}

/// Giải một escape trong chuỗi (`\n`, `\t`, `\"`, `\\`, `\{`, …) — trả (ký tự, số byte đã dùng
/// sau dấu `\`).
/// **VD-241 §3/T4 (A0, 2026-11-19)** — giải mã escape sa `\`; hợp lệ thì trả `(ký tự, số byte)`,
/// sai hoặc không-known-escape thì `Err(VS0102)`. Hỗ trợ: `\n \t \r \0 \\ \" \' \{ \} \u{…}`.
pub(crate) fn giai_escape(sau: &str) -> Result<(char, usize), u16> {
    let mut it = sau.chars();
    match it.next() {
        Some('n') => Ok(('\n', 1)),
        Some('t') => Ok(('\t', 1)),
        Some('r') => Ok(('\r', 1)),
        Some('0') => Ok(('\0', 1)),
        Some('\\') => Ok(('\\', 1)),
        Some('"') => Ok(('"', 1)),
        Some('\'') => Ok(('\'', 1)),
        Some('{') => Ok(('{', 1)),
        Some('}') => Ok(('}', 1)),
        Some('u') => {
            // `\u{XXXXXX}` — 1..=6 chữ hex; giá trị phải là Unicode scalar hợp lệ.
            let rest = &sau[1..];
            if !rest.starts_with('{') {
                return Err(102);
            }
            let Some(close) = rest.find('}') else {
                return Err(102);
            };
            let hex = &rest[1..close];
            if hex.is_empty() || hex.len() > 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(102);
            }
            let v = u32::from_str_radix(hex, 16).map_err(|_| 102u16)?;
            let ch = char::from_u32(v).ok_or(102u16)?;
            Ok((ch, 1 + 1 + hex.len() + 1)) // 'u' + '{' + hex + '}'
        }
        Some(_) => Err(102), // escape không hợp lệ — trùng luật ở lexer (VS0102).
        None => Err(102),
    }
}

/// **R6c (VD-178)**: tách `expr` và `:spec` ở **độ sâu ngoặc 0** của một chỗ nội suy.
/// **ST-784**: bỏ qua `:` nằm trong literal chuỗi/ký tự (`{f("a:b")}`), nếu không sẽ cắt sai
/// thành `spec = "b…"`.
pub(crate) fn tach_spec(inner: &str) -> (&str, Option<String>) {
    let mut depth = 0usize;
    let mut quote: Option<char> = None;
    let mut esc = false;
    for (idx, ch) in inner.char_indices() {
        if let Some(q) = quote {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => {
                return (&inner[..idx], Some(inner[idx + 1..].to_string()));
            }
            _ => {}
        }
    }
    (inner, None)
}

/// **ST-784**: giải mã escape của **chuỗi ngoài** trong một mảnh nội suy `{…}`. Lexer ngoài chỉ
/// quét `{…}` mà không giải mã (và không hiểu string bên trong), nên `"x{f(\"abc\")}y"` từng
/// `VS0101` khi parse lại mảnh. Bộ escape **cùng bảng** với chuỗi thường (`SPEC-lex` §3).
pub(crate) fn giai_escape_noi_suy(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(e) = it.next() else {
            out.push('\\');
            break;
        };
        match e {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '0' => out.push('\0'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            '{' => out.push('{'),
            '}' => out.push('}'),
            'u' => {
                let mut hex = String::new();
                if it.peek() == Some(&'{') {
                    it.next();
                    while let Some(&d) = it.peek() {
                        if d == '}' {
                            it.next();
                            break;
                        }
                        hex.push(d);
                        it.next();
                    }
                    if let Ok(v) = u32::from_str_radix(&hex, 16) {
                        if let Some(ch) = char::from_u32(v) {
                            out.push(ch);
                            continue;
                        }
                    }
                }
                // Không hợp lệ: giữ nguyên để tầng parse báo đúng mã.
                out.push_str("\\u");
                out.push_str(&hex);
            }
            other => {
                // Giữ nguyên escape lạ (`\xNN`…) cho parser chẩn đoán.
                out.push('\\');
                out.push(other);
            }
        }
    }
    out
}

/// **VD-263** — bỏ mọi lớp `Option` ngoài cùng của **kiểu mong đợi**: constructor dựng kiểu lõi
/// (`G[int?]`) rồi biên annot mới nâng cả giá trị lên `G[int?]?`.
pub(crate) fn bo_opt(t: &Type) -> &Type {
    let mut cur = t;
    while let Type::Opt(inner) = cur {
        cur = inner;
    }
    cur
}

impl<'a> Lowerer<'a> {
    /// **ST-790** — `float.nan`/`float.inf` (SPEC-lex §2: NaN/inf **không có literal**).
    /// Chỉ nhận khi `float` là tên dựng sẵn (không bị biến người dùng che) và đây là truy cập
    /// trường thường (không phải `?.`); trả `None` để hạ thành `HExpr::Field` như thường.
    pub(super) fn hang_float_dac_biet(
        &self,
        node: &Node,
        base: &HExpr,
        name: &str,
        span: Span,
    ) -> Option<HExpr> {
        if node.kind != NodeKind::Field || !matches!(name, "nan" | "inf") {
            return None;
        }
        let HExpr::Var { name: b, sym, .. } = base else {
            return None;
        };
        if b != "float" {
            return None;
        }
        let dung_san = sym
            .is_none_or(|id| self.symbols.kind_of(id) == Some(vis_hir::symbols::SymKind::Builtin));
        if !dung_san {
            return None;
        }
        Some(HExpr::Lit {
            lit: Lit {
                kind: LitKind::Float,
                text: if name == "nan" { "NaN" } else { "inf" }.to_string(),
            },
            ty: Type::Float,
            span,
        })
    }
}
