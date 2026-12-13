// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-825** — `MsgId` + mẫu câu chẩn đoán đa ngữ (`vi`/`en`/`ja`).
//!
//! Bất biến: `Diagnostic.message` **luôn** là câu tiếng Việt (fallback byte-identical);
//! renderer chỉ dịch khi `lang != Vi` **và** có mẫu. Thiếu mẫu/args ⇒ trả fallback nguyên văn.
//! `args` là `Vec<String>` theo **đúng thứ tự** của từng `MsgId` (hợp đồng tay, ghi ở đây).

use crate::codes::Lang;

/// Khoá mẫu câu — **không** phải mã chẩn đoán (sổ 57 mã giữ nguyên, R10 không đụng).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MsgId {
    /// `[ctx_en, want, got]` — `ctx_en` rỗng hoặc cụm tiếng Anh (`let declaration`, `argument`, …).
    TypeMismatch,
    /// `[name, want, got]` — chữ ký hàm.
    Arity,
    /// `[missing_csv]` — danh sách nhánh thiếu, cách nhau `, `.
    MatchMissing,
    /// `[ty, name]` — kiểu không có phương thức.
    NoMethod,
    /// `[name]` — bản ghi không có trường (kiểu đã nằm trong ngữ cảnh khác).
    NoField,
    /// `[name]`.
    NameNotExist,
    /// `[name]`.
    TypeNotExist,
}

/// Dịch một câu theo mẫu; trả `fallback` khi `Vi`, thiếu mẫu hoặc thiếu args.
pub fn render(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    if lang == Lang::Vi {
        return fallback.to_string();
    }
    let en = lang == Lang::En;
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::TypeMismatch => {
            let (ctx, want, got) = match (a(0), a(1), a(2)) {
                (Some(c), Some(w), Some(g)) => (c, w, g),
                _ => return fallback.to_string(),
            };
            let ctx = if ctx.is_empty() {
                String::new()
            } else if en {
                format!(" in {ctx}")
            } else {
                format!("（{ctx}）")
            };
            if en {
                format!("type mismatch{ctx}: expected `{want}`, got `{got}`")
            } else {
                format!("型の不一致{ctx}: `{want}` が必要、`{got}` が渡された")
            }
        }
        MsgId::Arity => {
            let (name, want, got) = match (a(0), a(1), a(2)) {
                (Some(n), Some(w), Some(g)) => (n, w, g),
                _ => return fallback.to_string(),
            };
            if en {
                format!("`{name}` expects {want} argument(s), got {got}")
            } else {
                format!("`{name}` は引数 {want} 個が必要、{got} 個が渡された")
            }
        }
        MsgId::MatchMissing => {
            let Some(ds) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`match` is missing arm(s): {ds} — add them or a wildcard `_`")
            } else {
                format!("`match` に足りない分岐: {ds} — 各分岐かワイルドカード `_` を追加")
            }
        }
        MsgId::NoMethod => {
            let (ty, name) = match (a(0), a(1)) {
                (Some(t), Some(n)) => (t, n),
                _ => return fallback.to_string(),
            };
            if en {
                format!("`{ty}` has no method `{name}`")
            } else {
                format!("`{ty}` にメソッド `{name}` はない")
            }
        }
        MsgId::NoField => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match (en, a(1)) {
                (true, Some(ty)) => format!("`{ty}` has no field `{name}`"),
                (false, Some(ty)) => format!("`{ty}` にフィールド `{name}` はない"),
                (true, None) => format!("record has no field `{name}`"),
                (false, None) => format!("レコードにフィールド `{name}` はない"),
            }
        }
        MsgId::NameNotExist => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("name not found: `{name}`")
            } else {
                format!("名前が見つからない: `{name}`")
            }
        }
        MsgId::TypeNotExist => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("type not found: `{name}`")
            } else {
                format!("型が見つからない: `{name}`")
            }
        }
    };
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vi_tra_fallback_nguyen_van() {
        let fb = "khai báo `let`: cần `int`, được `str`";
        assert_eq!(render(MsgId::TypeMismatch, &[], Lang::Vi, fb), fb);
        // thiếu args ở en/ja cũng phải fallback, không panic/mất câu.
        assert_eq!(render(MsgId::TypeMismatch, &[], Lang::En, fb), fb);
    }

    #[test]
    fn en_ja_dung_tham_so_va_khong_lan_cau_mau() {
        let args = vec!["let declaration".to_string(), "int".into(), "str".into()];
        let en = render(MsgId::TypeMismatch, &args, Lang::En, "x");
        assert!(en.contains("let declaration") && en.contains("int") && en.contains("str"));
        assert!(!en.contains("khai báo"));
        let ja = render(MsgId::TypeMismatch, &args, Lang::Ja, "x");
        assert!(ja.contains("int") && ja.contains("str"));
    }

    #[test]
    fn match_missing_va_ten() {
        let a = vec!["Square, Empty".to_string()];
        assert!(render(MsgId::MatchMissing, &a, Lang::En, "x").contains("Square, Empty"));
        let b = vec!["foo".to_string()];
        assert_eq!(
            render(MsgId::NameNotExist, &b, Lang::En, "x"),
            "name not found: `foo`"
        );
    }
}
