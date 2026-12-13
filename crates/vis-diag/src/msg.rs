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
    /// `[a, b]` — hai nhánh `if`/`match` khác kiểu (đối xứng, không want/got).
    BranchMismatch,
    /// `[a, b]` — so sánh `==`/`<` giữa hai kiểu khác nhau (đối xứng).
    CompareMismatch,
    /// `[ty, param, trait]` — kiểu không cài đặt trait bound (`ten` hàm không có trong args).
    TraitBoundMissing,
    /// `[]` — `match` trên kiểu chưa xác định, bắt buộc có nhánh `_`/tên trần.
    MatchUndetermined,
    /// `[name]` — `match` trên tham số kiểu generic chưa xác định.
    MatchGenericUndetermined,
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
            // **ST-825**: `ctx_en` là cụm **tiếng Anh**; ja không chèn để tránh trộn ngôn ngữ.
            let ctx = if ctx.is_empty() || !en {
                String::new()
            } else {
                format!(" in {ctx}")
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
        MsgId::BranchMismatch => {
            let (x, y) = match (a(0), a(1)) {
                (Some(x), Some(y)) => (x, y),
                _ => return fallback.to_string(),
            };
            if en {
                format!("branches have different types: `{x}` and `{y}`")
            } else {
                format!("分岐の型が異なる: `{x}` と `{y}`")
            }
        }
        MsgId::CompareMismatch => {
            let (x, y) = match (a(0), a(1)) {
                (Some(x), Some(y)) => (x, y),
                _ => return fallback.to_string(),
            };
            if en {
                format!("cannot compare types: `{x}` and `{y}`")
            } else {
                format!("比較できない型: `{x}` と `{y}`")
            }
        }
        MsgId::TraitBoundMissing => {
            let (ty, param, tr) = match (a(0), a(1), a(2)) {
                (Some(t), Some(p), Some(k)) => (t, p, k),
                _ => return fallback.to_string(),
            };
            if en {
                format!("type `{ty}` for `{param}` does not implement trait `{tr}`")
            } else {
                format!("型 `{ty}`（`{param}` 用）は trait `{tr}` を実装していない")
            }
        }
        MsgId::MatchUndetermined => {
            if en {
                "`match` on an undetermined type (`{error}`) requires a `_` arm or an unguarded bare-name arm — add a `_` arm or annotate the scrutinee type".to_string()
            } else {
                "未確定の型 (`{error}`) に対する `match` には `_` 分岐かガードなしの名前分岐が必要です — `_` 分岐を追加するか、対象式に型を注釈してください".to_string()
            }
        }
        MsgId::MatchGenericUndetermined => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`match` on undetermined type parameter `{name}` requires a `_` arm or an unguarded bare-name arm — add a `_` arm")
            } else {
                format!("未確定の型パラメータ `{name}` に対する `match` には `_` 分岐かガードなしの名前分岐が必要です — `_` 分岐を追加してください")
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
