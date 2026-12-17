// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 02 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    let en = lang == Lang::En;
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::TypeNotExist => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("type not found: `{name}`")
            } else if lang == Lang::Zh {
                format!("找不到类型：`{name}`")
            } else if lang == Lang::Ko {
                format!("타입을 찾을 수 없습니다: `{name}`")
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
            } else if lang == Lang::Zh {
                format!("分支类型不同：`{x}` 和 `{y}`")
            } else if lang == Lang::Ko {
                format!("분기들의 타입이 다릅니다: `{x}`과(와) `{y}`")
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
            } else if lang == Lang::Zh {
                format!("无法比较类型：`{x}` 和 `{y}`")
            } else if lang == Lang::Ko {
                format!("타입을 비교할 수 없습니다: `{x}`과(와) `{y}`")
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
            } else if lang == Lang::Zh {
                format!("`{param}` 的类型 `{ty}` 未实现 trait `{tr}`")
            } else if lang == Lang::Ko {
                format!("`{param}`용 타입 `{ty}`은(는) trait `{tr}`을(를) 구현하지 않습니다")
            } else {
                format!("型 `{ty}`（`{param}` 用）は trait `{tr}` を実装していない")
            }
        }
        MsgId::MatchUndetermined => {
            if en {
                "`match` on an undetermined type requires a `_` arm or an unguarded bare-name arm — add a `_` arm or annotate the scrutinee type".to_string()
            } else if lang == Lang::Zh {
                "对未确定类型使用 `match` 时，需要 `_` 分支或无守卫的裸名称分支 — 请添加 `_` 分支或为 scrutinee 标注类型".to_string()
            } else if lang == Lang::Ko {
                "확정되지 않은 타입에 대한 `match`에는 `_` 분기나 가드가 없는 이름 분기가 필요합니다 — `_` 분기를 추가하거나 검사 대상 식에 타입을 주석하세요".to_string()
            } else {
                "未確定の型に対する `match` には `_` 分岐かガードなしの名前分岐が必要です — `_` 分岐を追加するか、対象式に型を注釈してください".to_string()
            }
        }
        MsgId::MatchGenericUndetermined => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`match` on undetermined type parameter `{name}` requires a `_` arm or an unguarded bare-name arm — add a `_` arm")
            } else if lang == Lang::Zh {
                format!("对未确定的类型参数 `{name}` 使用 `match` 时，需要 `_` 分支或无守卫的裸名称分支 — 请添加 `_` 分支")
            } else if lang == Lang::Ko {
                format!("확정되지 않은 타입 매개변수 `{name}`에 대한 `match`에는 `_` 분기나 가드가 없는 이름 분기가 필요합니다 — `_` 분기를 추가하세요")
            } else {
                format!("未確定の型パラメータ `{name}` に対する `match` には `_` 分岐かガードなしの名前分岐が必要です — `_` 分岐を追加してください")
            }
        }
        _ => fallback.to_string(),
    };
    s
}
