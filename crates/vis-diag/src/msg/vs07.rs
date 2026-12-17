// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 07 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::NoHost => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("`std/{name}` is not supported in this environment (no host)"),
                Lang::Ja => format!("`std/{name}` はこの環境では未対応です（ホストなし）"),
                Lang::Zh => format!("`std/{name}` 在当前环境不受支持（无宿主）"),
                Lang::Ko => {
                    format!("`std/{name}`은(는) 이 환경에서 지원되지 않습니다(호스트 없음)")
                }
                _ => return fallback.to_string(),
            }
        }
        MsgId::NegativeMs => {
            let (Some(name), Some(ms)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("`{name}`: `ms` must not be negative (got {ms})"),
                Lang::Ja => format!("`{name}`: `ms` は負にはできません（{ms}）"),
                Lang::Zh => format!("`{name}`：`ms` 不能为负（得到 {ms}）"),
                Lang::Ko => format!("`{name}`: `ms`는 음수가 될 수 없습니다({ms})"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::FrameRequired => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("`{name}` requires the frame test/async path - the synchronous runtime does not support it yet"),
                Lang::Ja => format!("`{name}` には frame test/async 経路が必要です — 同期ランタイムはまだ対応していません"),
                Lang::Zh => format!("`{name}` 需要 frame test/async 路径——同步运行时尚不支持"),
                Lang::Ko => format!("`{name}`은 frame test/async 경로가 필요합니다 — 동기 런타임은 아직 지원하지 않습니다"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::EmptyChanList => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!(
                    "`{name}`: channel list is **empty** - at least one channel is required"
                ),
                Lang::Ja => format!(
                    "`{name}`: チャネルリストが**空**です — 少なくとも1つのチャネルが必要です"
                ),
                Lang::Zh => format!("`{name}`：通道列表**为空**——至少需要一个通道"),
                Lang::Ko => {
                    format!("`{name}`: 채널 목록이 **비어 있습니다** — 채널이 최소 하나 필요합니다")
                }
                _ => return fallback.to_string(),
            }
        }
        MsgId::UnsupportedBuiltin => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("unknown name `{name}`"),
                Lang::Ja => format!("未知の名前 `{name}`"),
                Lang::Zh => format!("未知名称 `{name}`"),
                Lang::Ko => format!("알 수 없는 이름 `{name}`"),
                _ => return fallback.to_string(),
            }
        }
        _ => fallback.to_string(),
    };
    s
}
