// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 08 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    let en = lang == Lang::En;
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::StreamReentry => match lang {
            Lang::En => "stream is being consumed re-entrantly".to_string(),
            Lang::Ja => "ストリームが再入的に消費されています".to_string(),
            Lang::Zh => "流正在被重入消费".to_string(),
            Lang::Ko => "스트림이 재진입으로 소비되고 있습니다".to_string(),
            _ => return fallback.to_string(),
        },
        MsgId::CallbackReturn => {
            let (Some(kind), Some(shown)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            let (en_t, ja_t, zh_t, ko_t) = match kind {
                "flat_map" => (
                    "`flat_map` callback must return `list`, got `{s}`",
                    "`flat_map` コールバックは `list` を返さなければなりません（{s}）",
                    "`flat_map` 回调必须返回 `list`，得到 `{s}`",
                    "`flat_map` 콜백은 `list`를 반환해야 합니다({s})",
                ),
                "stream_flat_map" => (
                    "`flat_map` callback must return `list` or `stream`, got `{s}`",
                    "`flat_map` コールバックは `list` または `stream` を返さなければなりません（{s}）",
                    "`flat_map` 回调必须返回 `list` 或 `stream`，得到 `{s}`",
                    "`flat_map` 콜백은 `list` 또는 `stream`을 반환해야 합니다({s})",
                ),
                "filter_map" => (
                    "`filter_map` callback must return `Option`, got `{s}`",
                    "`filter_map` コールバックは `Option` を返さなければなりません（{s}）",
                    "`filter_map` 回调必须返回 `Option`，得到 `{s}`",
                    "`filter_map` 콜백은 `Option`을 반환해야 합니다({s})",
                ),
                "and_then_option" => (
                    "`and_then` callback must return `Option`, got `{s}`",
                    "`and_then` コールバックは `Option` を返さなければなりません（{s}）",
                    "`and_then` 回调必须返回 `Option`，得到 `{s}`",
                    "`and_then` 콜백은 `Option`을 반환해야 합니다({s})",
                ),
                "and_then_result" => (
                    "`and_then` callback must return `Result`, got `{s}`",
                    "`and_then` コールバックは `Result` を返さなければなりません（{s}）",
                    "`and_then` 回调必须返回 `Result`，得到 `{s}`",
                    "`and_then` 콜백은 `Result`를 반환해야 합니다({s})",
                ),
                "where_bool" => (
                    "`where`: filter callback must return `bool`, got `{s}`",
                    "`where`：フィルタコールバックは `bool` を返さなければなりません（{s}）",
                    "`where`：过滤回调必须返回 `bool`，得到 `{s}`",
                    "`where`: 필터 콜백은 `bool`을 반환해야 합니다({s})",
                ),
                _ => return fallback.to_string(),
            };
            match lang {
                Lang::En => en_t.replace("{s}", shown),
                Lang::Ja => ja_t.replace("{s}", shown),
                Lang::Zh => zh_t.replace("{s}", shown),
                Lang::Ko => ko_t.replace("{s}", shown),
                _ => return fallback.to_string(),
            }
        }
        MsgId::TooManyElements => {
            let (Some(kind), Some(limit)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            match (kind, lang) {
                ("collect", Lang::En) => {
                    format!("`collect`: result too large (> {limit} elements)")
                }
                ("collect", Lang::Ja) => format!("`collect`：結果が大きすぎます（> {limit} 要素）"),
                ("collect", Lang::Zh) => format!("`collect`：结果过大（> {limit} 个元素）"),
                ("collect", Lang::Ko) => format!("`collect`: 결과가 너무 큽니다(> {limit}개 요소)"),
                ("count", Lang::En) => format!("`count`: exceeds {limit} elements"),
                ("count", Lang::Ja) => format!("`count`：{limit} 要素を超えます"),
                ("count", Lang::Zh) => format!("`count`：超过 {limit} 个元素"),
                ("count", Lang::Ko) => format!("`count`: {limit}개 요소를 초과합니다"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::PercentOverflow => super::msg_assert::render_percent_overflow(args, lang, fallback),
        MsgId::TaskFailed => {
            let (Some(name), Some(orig)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            // ST-1215/ST-1219: mã gốc tra sổ mã theo ngôn ngữ đích (không trộn câu Việt);
            // mã lạ mới dùng chi tiết gốc truyền kèm (nếu có).
            let detail = a(2).filter(|d| !d.is_empty());
            let mo_ta = match crate::lookup_str(orig) {
                Some(code) => code.message(lang).to_string(),
                None => detail.unwrap_or(orig).to_string(),
            };
            let orig = if mo_ta == orig {
                orig.to_string()
            } else {
                format!("{orig}: {mo_ta}")
            };
            if en {
                format!("task `{name}` failed: {orig}")
            } else if lang == Lang::Ja {
                format!("タスク `{name}` が失敗しました: {orig}")
            } else if lang == Lang::Zh {
                format!("任务 `{name}` 失败：{orig}")
            } else if lang == Lang::Ko {
                format!("작업 `{name}` 실패: {orig}")
            } else {
                return fallback.to_string();
            }
        }
        _ => fallback.to_string(),
    };
    s
}
