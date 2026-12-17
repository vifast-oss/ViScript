// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 03 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    let en = lang == Lang::En;
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::IndexOutOfRange => {
            let (i, len) = match (a(0), a(1)) {
                (Some(i), Some(len)) => (i, len),
                _ => return fallback.to_string(),
            };
            if en {
                format!("index {i} out of range (length {len})")
            } else if lang == Lang::Zh {
                format!("索引 {i} 超出范围（长度 {len}）")
            } else if lang == Lang::Ko {
                format!("인덱스 {i}이(가) 범위를 벗어났습니다 (길이 {len})")
            } else {
                format!("インデックス {i} が範囲外です（長さ {len}）")
            }
        }
        MsgId::KeyNotInMap => {
            let Some(k) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("key `{k}` not found in map")
            } else if lang == Lang::Zh {
                format!("map 中没有键 `{k}`")
            } else if lang == Lang::Ko {
                format!("map에 키 `{k}`이(가) 없습니다")
            } else {
                format!("キー `{k}` が map にありません")
            }
        }
        MsgId::MustUse => match lang {
            Lang::En => "ignored return value of a pure call/method (must_use)".to_string(),
            Lang::Ja => "純粋な呼び出し/メソッドの戻り値を無視しています (must_use)".to_string(),
            Lang::Zh => "忽略了纯调用/方法的返回值（must_use）".to_string(),
            Lang::Ko => "순수 호출/메서드의 반환값을 무시했습니다 (must_use)".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        MsgId::IfLetIrrefutable => match lang {
            Lang::En => "`if let` pattern is always irrefutable".to_string(),
            Lang::Ja => "`if let` のパターンは常に一致します (irrefutable)".to_string(),
            Lang::Zh => "`if let` 的模式总是匹配（irrefutable）".to_string(),
            Lang::Ko => "`if let` 패턴이 항상 일치합니다 (irrefutable)".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        MsgId::IoReadError => {
            let Some(detail) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("cannot read file: {detail}"),
                Lang::Ja => format!("ファイルを読み込めません: {detail}"),
                Lang::Zh => format!("无法读取文件：{detail}"),
                Lang::Ko => format!("파일을 읽을 수 없습니다: {detail}"),
                Lang::Vi => return fallback.to_string(),
            }
        }
        MsgId::EnumArgMissing => {
            let Some(i) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("no argument #{i}")
            } else if lang == Lang::Zh {
                format!("没有第 {i} 个参数")
            } else if lang == Lang::Ko {
                format!("{i}번째 인수가 없습니다")
            } else {
                format!("第 {i} 引数はありません")
            }
        }
        _ => fallback.to_string(),
    };
    s
}
