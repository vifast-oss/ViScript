// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — nhóm `MsgId` cơ cấu 06 tách khỏi `msg.rs` (dispatch ở `msg/mod.rs`).

use super::MsgId;
use crate::codes::Lang;

pub(super) fn thu(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::DeadlineExceeded => match lang {
            Lang::En => "VM execution deadline exceeded (maximum wall-clock runtime)".to_string(),
            Lang::Ja => "VM 実行期限超過（最大ウォールクロック時間）".to_string(),
            Lang::Zh => "VM 执行期限已超过（最大墙钟运行时长）".to_string(),
            Lang::Ko => "VM 실행 마감 시간을 초과했습니다 (최대 벽시계 실행 시간)".to_string(),
            _ => return fallback.to_string(),
        },
        MsgId::CrossWorkerWrite => {
            let (Some(vars), Some(task)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("cross-worker write (W>1): variable {vars} (task `{task}`)"),
                Lang::Ja => {
                    format!("クロスワーカー書き込み（W>1）：変数 {vars}（タスク `{task}`）")
                }
                Lang::Zh => format!("跨工作线程写入（W>1）：变量 {vars}（任务 `{task}`）"),
                Lang::Ko => format!("교차 작업자 쓰기(W>1): 변수 {vars} (작업 `{task}`)"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::NotSendable => {
            let (Some(kind), Some(ctx)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            let detail = a(2).unwrap_or("");
            // Cụm loại giá trị theo ngôn ngữ đích.
            let loai = match (kind, lang) {
                ("range", Lang::En) => "an internal range",
                ("range", Lang::Ja) => "内部 Range",
                ("range", Lang::Zh) => "内部 Range",
                ("range", Lang::Ko) => "내부 Range",
                ("stream", Lang::En) => "a stream",
                ("stream", Lang::Ja) => "ストリーム",
                ("stream", Lang::Zh) => "流",
                ("stream", Lang::Ko) => "스트림",
                ("closure", Lang::En) => "a closure/handle/Task/capability",
                ("closure", Lang::Ja) => "クロージャ/ハンドル/Task/キャパビリティ",
                ("closure", Lang::Zh) => "闭包/句柄/Task/能力",
                ("closure", Lang::Ko) => "클로저/핸들/Task/캡",
                ("ref", Lang::En) => "a reference/weak reference",
                ("ref", Lang::Ja) => "参照/弱参照",
                ("ref", Lang::Zh) => "引用/弱引用",
                ("ref", Lang::Ko) => "참조/약한 참조",
                _ => return fallback.to_string(),
            };
            let them = if detail.is_empty() {
                String::new()
            } else {
                format!(" ({detail})")
            };
            match (ctx, lang) {
                ("spawnfn", Lang::En) => {
                    format!("`spawn` closure is not Sendable with `--workers > 1`{them}: {loai}")
                }
                ("spawnfn", Lang::Ja) => {
                    format!("`--workers > 1` では `spawn` クロージャは送信できません{them}：{loai}")
                }
                ("spawnfn", Lang::Zh) => {
                    format!("`--workers > 1` 时 `spawn` 闭包不可发送{them}：{loai}")
                }
                ("spawnfn", Lang::Ko) => {
                    format!("`--workers > 1`에서는 `spawn` 클로저를 보낼 수 없습니다{them}: {loai}")
                }
                ("send", Lang::En) => format!("cannot `send` a not-Sendable value{them}: {loai}"),
                ("send", Lang::Ja) => format!("送信できない値を `send` できません{them}：{loai}"),
                ("send", Lang::Zh) => format!("无法 `send` 不可发送的值{them}：{loai}"),
                ("send", Lang::Ko) => {
                    format!("보낼 수 없는 값을 `send`할 수 없습니다{them}: {loai}")
                }
                ("send_timeout", Lang::En) => {
                    format!("cannot `send_timeout` a not-Sendable value{them}: {loai}")
                }
                ("send_timeout", Lang::Ja) => {
                    format!("送信できない値を `send_timeout` できません{them}：{loai}")
                }
                ("send_timeout", Lang::Zh) => {
                    format!("无法 `send_timeout` 不可发送的值{them}：{loai}")
                }
                ("send_timeout", Lang::Ko) => {
                    format!("보낼 수 없는 값을 `send_timeout`할 수 없습니다{them}: {loai}")
                }
                ("snapshot_sym", Lang::En) => {
                    format!("snapshot variable `{detail}` is not Sendable: {loai}")
                }
                ("snapshot_sym", Lang::Ja) => {
                    format!("スナップショット変数 `{detail}` は送信できません：{loai}")
                }
                ("snapshot_sym", Lang::Zh) => format!("快照变量 `{detail}` 不可发送：{loai}"),
                ("snapshot_sym", Lang::Ko) => {
                    format!("스냅샷 변수 `{detail}`을(를) 보낼 수 없습니다: {loai}")
                }
                ("snapshot_global", Lang::En) => {
                    format!("snapshot global {detail} is not Sendable: {loai}")
                }
                ("snapshot_global", Lang::Ja) => {
                    format!("スナップショット全域 {detail} は送信できません：{loai}")
                }
                ("snapshot_global", Lang::Zh) => format!("快照全局变量 {detail} 不可发送：{loai}"),
                ("snapshot_global", Lang::Ko) => {
                    format!("스냅샷 전역 {detail}을(를) 보낼 수 없습니다: {loai}")
                }
                ("arg", Lang::En) => format!("argument is not Sendable{them}: {loai}"),
                ("arg", Lang::Ja) => format!("引数は送信できません{them}：{loai}"),
                ("arg", Lang::Zh) => format!("参数不可发送{them}：{loai}"),
                ("arg", Lang::Ko) => format!("인수를 보낼 수 없습니다{them}: {loai}"),
                ("result", Lang::En) => format!("task result is not Sendable{them}: {loai}"),
                ("result", Lang::Ja) => format!("タスク結果は送信できません{them}：{loai}"),
                ("result", Lang::Zh) => format!("任务结果不可发送{them}：{loai}"),
                ("result", Lang::Ko) => format!("작업 결과를 보낼 수 없습니다{them}: {loai}"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::AssertFailed => {
            let (Some(kind), Some(detail)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            let suffix = if detail.is_empty() {
                String::new()
            } else {
                format!(": {detail}")
            };
            match (kind, lang) {
                ("assert", Lang::En) => format!("assertion failed{suffix}"),
                ("assert", Lang::Ja) => format!("アサーション失敗{suffix}"),
                ("assert", Lang::Zh) => format!("断言失败{suffix}"),
                ("assert", Lang::Ko) => format!("단언 실패{suffix}"),
                ("assert_err", Lang::En) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err failed{suffix}: expected Err, got Ok({shown})")
                }
                ("assert_err", Lang::Ja) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err 失敗{suffix}：Err を期待、Ok({shown}) を取得")
                }
                ("assert_err", Lang::Zh) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err 失败{suffix}：期望 Err，得到 Ok({shown})")
                }
                ("assert_err", Lang::Ko) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err 실패{suffix}: Err을 기대했지만 Ok({shown})을 받았습니다")
                }
                _ => return fallback.to_string(),
            }
        }
        MsgId::AssertDiff => super::msg_assert::render_assertdiff(args, lang, fallback),
        _ => fallback.to_string(),
    };
    s
}
