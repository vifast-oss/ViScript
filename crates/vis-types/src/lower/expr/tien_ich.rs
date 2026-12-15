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
/// **ST-797** — giải **escape mức ngoài** của một fragment nội suy: chỉ `\\`, `\"`, `\'`
/// (những escape cần thiết để nhúng fragment vào chuỗi ngoài). Các escape khác (`\n`, `\t`,
/// `\u{…}`, `\xNN`) **giữ nguyên** cho tầng parse của biểu thức/nested string xử lý — trước đây
/// giải hết khiến `"x{f(\"a\nb\")}y"` thành newline thô trong chuỗi một dòng (VS0101).
/// **ST-945** — giải escape mức ngoài của một mảnh nội suy **theo vùng quote**
/// (Code/Bare/Escaped), trả `(C, ban_do)` với `ban_do[i]` là byte-offset trong R của
/// cụm sinh ra byte thứ i trong C, chốt `ban_do[C.len()] == s.len()`.
/// Vùng trần phát nguyên văn; vùng escaped đóng theo số backslash đã giải trong C chẵn.
pub(crate) fn giai_escape_ngoai(s: &str) -> (String, Vec<u32>) {
    enum Vung {
        Code,
        Bare(char),
        Escaped(char),
    }
    let mut out = String::with_capacity(s.len());
    let mut map: Vec<u32> = Vec::with_capacity(s.len() + 1);
    let mut vung = Vung::Code;
    let mut run: u32 = 0;
    let mut it = s.char_indices().peekable();
    macro_rules! phat {
        ($ch:expr, $pos:expr) => {{
            let ch: char = $ch;
            out.push(ch);
            for _ in 0..ch.len_utf8() {
                map.push($pos as u32);
            }
        }};
    }
    while let Some((pos, c)) = it.next() {
        match vung {
            Vung::Code => match c {
                '\\' => match it.next() {
                    Some((_, n @ ('"' | '\''))) => {
                        phat!(n, pos);
                        vung = Vung::Escaped(n);
                        run = 0;
                    }
                    Some((_, '\\')) => {
                        phat!('\\', pos);
                        run = 1;
                    }
                    Some((p2, o)) => {
                        phat!('\\', pos);
                        phat!(o, p2);
                        run = 0;
                    }
                    None => {
                        phat!('\\', pos);
                        run = 1;
                    }
                },
                '"' | '\'' => {
                    phat!(c, pos);
                    vung = Vung::Bare(c);
                    run = 0;
                }
                _ => {
                    phat!(c, pos);
                    run = 0;
                }
            },
            Vung::Bare(q) => {
                let dong = c == q && run.is_multiple_of(2);
                phat!(c, pos);
                run = if c == '\\' { run + 1 } else { 0 };
                if dong {
                    vung = Vung::Code;
                }
            }
            Vung::Escaped(q) => {
                if c == '\\' {
                    match it.next() {
                        Some((_, '\\')) => {
                            phat!('\\', pos);
                            run += 1;
                        }
                        Some((_, n)) if n == q => {
                            let dong = run.is_multiple_of(2);
                            phat!(n, pos);
                            run = 0;
                            if dong {
                                vung = Vung::Code;
                            }
                        }
                        // Dấu nháy CÒN LẠI (vd `\'` trong Escaped('"')): collapse như
                        // bản cũ và reset run, nhưng KHÔNG bao giờ đóng vùng này.
                        Some((_, n @ ('"' | '\''))) => {
                            phat!(n, pos);
                            run = 0;
                        }
                        Some((p2, o)) => {
                            phat!('\\', pos);
                            phat!(o, p2);
                            run = 0;
                        }
                        None => {
                            phat!('\\', pos);
                            run += 1;
                        }
                    }
                } else if c == q {
                    let dong = run.is_multiple_of(2);
                    phat!(c, pos);
                    run = 0;
                    if dong {
                        vung = Vung::Code;
                    }
                } else {
                    phat!(c, pos);
                    run = 0;
                }
            }
        }
    }
    map.push(s.len() as u32);
    (out, map)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// **ST-945** — map R→C của vùng escaped: nháy nội dung `\"` (run lẻ) không đóng,
    /// nháy đóng `\"` (run chẵn) đóng; mỗi byte C trỏ đầu cụm R sinh ra nó.
    #[test]
    fn st945_giai_escape_ngoai_map_va_vung() {
        let (c, m) = giai_escape_ngoai(r#"f(\"a\\\"b\")"#);
        assert_eq!(c, "f(\"a\\\"b\")");
        assert_eq!(m, vec![0, 1, 2, 4, 5, 7, 9, 10, 12, 13]);

        // Vùng bare: R ≡ C, backslash không bị collapse, map là đồng nhất.
        let s = r#"id("a\\")"#;
        let (c, m) = giai_escape_ngoai(s);
        assert_eq!(c, s);
        assert_eq!(m, (0..=s.len() as u32).collect::<Vec<_>>());

        // Vùng Code: `\\`, `\"`, `\'` collapse; escape khác giữ nguyên.
        let s = r#"a\\b\"c\'d\n"#;
        let (c, m) = giai_escape_ngoai(s);
        assert_eq!(c, "a\\b\"c'd\\n");
        assert_eq!(m.len(), c.len() + 1);
        assert_eq!(*m.last().unwrap(), s.len() as u32);

        // Nhánh dấu-nháy-còn-lại trong vùng Escaped: collapse nhưng KHÔNG đóng vùng.
        let (c, _) = giai_escape_ngoai(r#"f(\"a\\\'b\")"#);
        assert_eq!(c, r#"f("a\'b")"#);
        // `\n` trong vùng Escaped giữ nguyên hai ký tự cho parser chuỗi lồng.
        let (c, _) = giai_escape_ngoai(r#"f(\"a\nb\")"#);
        assert_eq!(c, r#"f("a\nb")"#);
    }
}
