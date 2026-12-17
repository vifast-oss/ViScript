// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 05 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    let en = lang == Lang::En;
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::DivByZero => {
            let (kind, sym) = match (a(0), a(1)) {
                (Some(k), Some(s)) => (k, s),
                _ => return fallback.to_string(),
            };
            let co = if sym.is_empty() {
                String::new()
            } else {
                format!(" (`{sym}0`)")
            };
            let goc = match lang {
                Lang::En => {
                    if kind == "rem" {
                        "remainder by zero"
                    } else {
                        "division by zero"
                    }
                }
                Lang::Ja => {
                    if kind == "rem" {
                        "0 による剰余"
                    } else {
                        "0 による除算"
                    }
                }
                Lang::Zh => {
                    if kind == "rem" {
                        "对零取余"
                    } else {
                        "除以零"
                    }
                }
                Lang::Ko => {
                    if kind == "rem" {
                        "0으로 나눈 나머지"
                    } else {
                        "0으로 나누기"
                    }
                }
                Lang::Vi => return fallback.to_string(),
            };
            format!("{goc}{co}")
        }
        MsgId::ArgTypeMismatch => {
            let (Some(name), Some(pos), Some(want), Some(got)) = (a(0), a(1), a(2), a(3)) else {
                return fallback.to_string();
            };
            if en {
                format!("`{name}`: argument {pos} must be `{want}`, got `{got}`")
            } else if lang == Lang::Zh {
                format!("`{name}`：第 {pos} 个参数需要 `{want}`，得到 `{got}`")
            } else if lang == Lang::Ko {
                format!(
                    "`{name}`: 인수 {pos}개는 `{want}`이(가) 필요합니다. `{got}`을(를) 받았습니다"
                )
            } else {
                format!("`{name}`: 引数 {pos} は `{want}` が必要、`{got}` が渡された")
            }
        }
        MsgId::SendClosed => {
            if en {
                "cannot `send` to a closed channel (it no longer accepts elements)".to_string()
            } else if lang == Lang::Ja {
                "閉じたチャネルへの `send` はできません（要素を受け付けなくなりました）".to_string()
            } else if lang == Lang::Zh {
                "无法向已关闭的通道 `send`（不再接受元素）".to_string()
            } else if lang == Lang::Ko {
                "닫힌 채널에 `send`할 수 없습니다(더 이상 요소를 받지 않음)".to_string()
            } else {
                return fallback.to_string();
            }
        }
        MsgId::DeadlockKind => {
            let Some(kind) = a(0) else {
                return fallback.to_string();
            };
            match (kind, lang) {
                ("send_full", Lang::En) => "deadlock: `send` on a **full** channel and no runnable task remains".to_string(),
                ("send_full", Lang::Ja) => "デッドロック: **満杯**のチャネルへの `send` で、実行可能なタスクが残っていません".to_string(),
                ("send_full", Lang::Zh) => "死锁：向**已满**的通道 `send`，且没有可运行的任务".to_string(),
                ("send_full", Lang::Ko) => "교착 상태: **가득한** 채널에 `send`했지만 실행 가능한 작업이 없습니다".to_string(),
                ("recv_empty", Lang::En) => "deadlock: `recv` on an **empty** channel and no runnable task remains".to_string(),
                ("recv_empty", Lang::Ja) => "デッドロック: **空**のチャネルへの `recv` で、実行可能なタスクが残っていません".to_string(),
                ("recv_empty", Lang::Zh) => "死锁：向**空**通道 `recv`，且没有可运行的任务".to_string(),
                ("recv_empty", Lang::Ko) => "교착 상태: **빈** 채널에 `recv`했지만 실행 가능한 작업이 없습니다".to_string(),
                ("rendezvous", Lang::En) => "deadlock: `send` on rendezvous channel `chan(0)` and no runnable task remains".to_string(),
                ("rendezvous", Lang::Ja) => "デッドロック: ランデブー `chan(0)` への `send` で、実行可能なタスクが残っていません".to_string(),
                ("rendezvous", Lang::Zh) => "死锁：向会合通道 `chan(0)` 执行 `send`，且没有可运行的任务".to_string(),
                ("rendezvous", Lang::Ko) => "교착 상태: 랑데부 채널 `chan(0)`에 `send`했지만 실행 가능한 작업이 없습니다".to_string(),
                ("stuck", Lang::En) => "deadlock: scheduler ran out of ready frames but tasks/frames are still waiting on events that will never arrive".to_string(),
                ("stuck", Lang::Ja) => "デッドロック: スケジューラに準備完了フレームがありませんが、タスク/フレームが永遠に来ないイベントを待っています".to_string(),
                ("stuck", Lang::Zh) => "死锁：调度器没有就绪帧，但任务/帧仍在等待永远不会到达的事件".to_string(),
                ("stuck", Lang::Ko) => "교착 상태: 스케줄러에 준비된 프레임이 없지만 작업/프레임이 절대 오지 않을 이벤트를 기다리고 있습니다".to_string(),
                ("await_self", Lang::En) => "deadlock: task is awaiting itself (awaiting the currently running task)".to_string(),
                ("await_self", Lang::Ja) => "デッドロック: タスクが自分自身（実行中のタスク）を await しています".to_string(),
                ("await_self", Lang::Zh) => "死锁：任务正在等待自身（等待正在运行的任务）".to_string(),
                ("await_self", Lang::Ko) => "교착 상태: 작업이 자기 자신(현재 실행 중인 작업)을 기다리고 있습니다".to_string(),
                ("chan0", Lang::En) => "`chan[T](0)`: capacity-0 channel (rendezvous) requires a real scheduler — not supported in this build; use capacity ≥ 1".to_string(),
                ("chan0", Lang::Ja) => "`chan[T](0)`: 容量 0 のチャネル（ランデブー）には実スケジューラが必要 — このビルドでは未対応。容量 ≥ 1 を使用してください".to_string(),
                ("chan0", Lang::Zh) => "`chan[T](0)`：容量 0 的通道（会合）需要真正的调度器——当前构建尚不支持；请使用容量 ≥ 1".to_string(),
                ("chan0", Lang::Ko) => "`chan[T](0)`: 용량 0 채널(랑데부)은 실제 스케줄러가 필요합니다 — 이 빌드에서는 미지원; 용량 ≥ 1을 사용하세요".to_string(),
                _ => return fallback.to_string(),
            }
        }
        MsgId::BudgetExceeded => {
            let Some(kind) = a(0) else {
                return fallback.to_string();
            };
            if kind == "worker" {
                // **ST-1246**: còn lại thật (>0) thì nêu; "0" (điểm cũ) giữ nguyên câu chung.
                let rem = a(2).filter(|r| *r != "0");
                match lang {
                    Lang::En if rem.is_some() => {
                        format!(
                            "worker semantic budget exceeded (remaining {})",
                            rem.unwrap()
                        )
                    }
                    Lang::Ja if rem.is_some() => {
                        format!("ワーカーの意味予算を超過しました（残り {}）", rem.unwrap())
                    }
                    Lang::Zh if rem.is_some() => {
                        format!("超出了工作线程的语义预算（剩余 {}）", rem.unwrap())
                    }
                    Lang::Ko if rem.is_some() => {
                        format!("작업자 시맨틱 예산을 초과했습니다(남음 {})", rem.unwrap())
                    }
                    Lang::En => "worker semantic budget exceeded".to_string(),
                    Lang::Ja => "ワーカーの意味予算を超過しました".to_string(),
                    Lang::Zh => "超出了工作线程的语义预算".to_string(),
                    Lang::Ko => "작업자 시맨틱 예산을 초과했습니다".to_string(),
                    _ => return fallback.to_string(),
                }
            } else {
                let (Some(want), Some(rem)) = (a(1), a(2)) else {
                    return fallback.to_string();
                };
                match lang {
                    Lang::En => format!("semantic budget exceeded ({kind}): need {want}, remaining {rem} — use `--max-budget <N>` or `--unlimited-budget`"),
                    Lang::Ja => format!("意味予算を超過しました（{kind}）：必要 {want}、残り {rem} — `--max-budget <N>` または `--unlimited-budget` を使用"),
                    Lang::Zh => format!("超出语义预算（{kind}）：需要 {want}，剩余 {rem} — 请使用 `--max-budget <N>` 或 `--unlimited-budget`"),
                    Lang::Ko => format!("시맨틱 예산 초과({kind}): 필요 {want}, 남음 {rem} — `--max-budget <N>` 또는 `--unlimited-budget`을 사용하세요"),
                    _ => return fallback.to_string(),
                }
            }
        }
        MsgId::SafetyFuel => {
            let Some(cap) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("VM safety fuel exhausted (>{cap} instructions) — bytecode safety barrier, not a semantic budget"),
                Lang::Ja => format!("VM 安全フェイル枯渇（>{cap} 命令）— バイトコード安全装置、意味予算ではない"),
                Lang::Zh => format!("VM 安全燃料耗尽（>{cap} 条指令）— bytecode 安全屏障，非语义预算"),
                Lang::Ko => format!("VM 안전 연료 소진(>{cap}개 명령) — 바이트코드 안전 장벽, 시맨틱 예산이 아님"),
                _ => return fallback.to_string(),
            }
        }
        _ => fallback.to_string(),
    };
    s
}
