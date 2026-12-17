// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 04 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    let en = lang == Lang::En;
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::NotAField => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`{name}` is not a field")
            } else if lang == Lang::Zh {
                format!("`{name}` 不是字段")
            } else if lang == Lang::Ko {
                format!("`{name}`은(는) 필드가 아닙니다")
            } else {
                format!("`{name}` はフィールドではありません")
            }
        }
        MsgId::IndexNegative => {
            let Some(i) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("negative index `{i}` (use `.last()` or `xs[i]?`)")
            } else if lang == Lang::Zh {
                format!("负索引 `{i}`（请使用 `.last()` 或 `xs[i]?`）")
            } else if lang == Lang::Ko {
                format!("음수 인덱스 `{i}` (`.last()` 또는 `xs[i]?`를 사용하세요)")
            } else {
                format!("負のインデックス `{i}`（`.last()` か `xs[i]?` を使ってください）")
            }
        }
        MsgId::NotIndexable => {
            let (Some(base), Some(idx)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            if en {
                format!("cannot index `{base}` with `{idx}`")
            } else if lang == Lang::Zh {
                format!("无法用 `{idx}` 索引 `{base}`")
            } else if lang == Lang::Ko {
                format!("`{base}`을(를) `{idx}`(으)로 인덱싱할 수 없습니다")
            } else {
                format!("`{base}` を `{idx}` でインデックスできません")
            }
        }
        MsgId::InvalidIndexAssign => match lang {
            Lang::En => "invalid index assignment".to_string(),
            Lang::Ja => "無効なインデックス代入".to_string(),
            Lang::Zh => "无效的索引赋值".to_string(),
            Lang::Ko => "잘못된 인덱스 할당".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        MsgId::WithOnNonRecord => {
            let Some(got) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`with` cannot be used on `{got}`")
            } else if lang == Lang::Zh {
                format!("`with` 不能用于 `{got}`")
            } else if lang == Lang::Ko {
                format!("`with`를 `{got}`에 사용할 수 없습니다")
            } else {
                format!("`with` は `{got}` には使えません")
            }
        }
        MsgId::OverflowI64 => match lang {
            // Câu bản địa phải khớp từng ký tự sổ mã VS0507 (`books.rs`).
            Lang::En => "`i64` overflow at runtime".to_string(),
            Lang::Ja => "実行時の `i64` オーバーフロー".to_string(),
            Lang::Zh => "运行时 `i64` 溢出".to_string(),
            Lang::Ko => "런타임에 `i64` 오버플로가 발생했습니다".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        _ => fallback.to_string(),
    };
    s
}
