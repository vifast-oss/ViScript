// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 01 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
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
            } else if lang == Lang::Zh {
                format!("类型不匹配：期望 `{want}`，得到 `{got}`")
            } else if lang == Lang::Ko {
                format!("타입 불일치: `{want}`을(를) 기대했지만 `{got}`을(를) 받았습니다")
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
            } else if lang == Lang::Zh {
                format!("`{name}` 需要 {want} 个参数，得到 {got} 个")
            } else if lang == Lang::Ko {
                format!("`{name}`은(는) 인수 {want}개가 필요하지만 {got}개를 받았습니다")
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
            } else if lang == Lang::Zh {
                format!("`match` 缺少分支：{ds} — 请添加这些分支或通配符 `_`")
            } else if lang == Lang::Ko {
                format!("`match`에 누락된 분기가 있습니다: {ds} — 해당 분기나 와일드카드 `_`를 추가하세요")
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
            } else if lang == Lang::Zh {
                format!("`{ty}` 没有方法 `{name}`")
            } else if lang == Lang::Ko {
                format!("`{ty}`에 메서드 `{name}`이(가) 없습니다")
            } else {
                format!("`{ty}` にメソッド `{name}` はない")
            }
        }
        MsgId::NoField => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match (lang, a(1)) {
                (Lang::En, Some(ty)) => format!("`{ty}` has no field `{name}`"),
                (Lang::Zh, Some(ty)) => format!("`{ty}` 没有字段 `{name}`"),
                (Lang::Ko, Some(ty)) => format!("`{ty}`에 필드 `{name}`이(가) 없습니다"),
                (Lang::Ja, Some(ty)) => format!("`{ty}` にフィールド `{name}` はない"),
                (Lang::En, None) => format!("record has no field `{name}`"),
                (Lang::Zh, None) => format!("record 没有字段 `{name}`"),
                (Lang::Ko, None) => format!("레코드에 필드 `{name}`이(가) 없습니다"),
                (Lang::Ja, None) => format!("レコードにフィールド `{name}` はない"),
                (Lang::Vi, _) => return fallback.to_string(),
            }
        }
        MsgId::NameNotExist => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("name not found: `{name}`")
            } else if lang == Lang::Zh {
                format!("找不到名称：`{name}`")
            } else if lang == Lang::Ko {
                format!("이름을 찾을 수 없습니다: `{name}`")
            } else {
                format!("名前が見つからない: `{name}`")
            }
        }
        _ => fallback.to_string(),
    };
    s
}
