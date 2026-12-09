// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 121 (VD-518)** — `time.sleep_ms` **sync-only**.
//!
//! Không có timer động production cho frame async; gọi trong frame ⇒ `Err(Error)` rõ ràng,
//! **không** fallback `thread::sleep` để scheduler không bị chặn. Validate âm/trần trước khi
//! đổi sang `Duration`.

use std::time::Duration;

use super::super::*;

/// Trần 24 giờ — đủ cho script thực dụng, chặn tràn/treo vô hạn do lỗi gõ.
const MAX_SLEEP_MS: i64 = 86_400_000;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::TimeSleepMs => {
            let ms = so(name, &args[0], 0, span)?;
            if ms < 0 {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: thời lượng âm ({ms})"),
                    None,
                )));
            }
            if ms > MAX_SLEEP_MS {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {ms} ms vượt trần {MAX_SLEEP_MS}"),
                    None,
                )));
            }
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            if ms > 0 {
                std::thread::sleep(Duration::from_millis(ms as u64));
            }
            Ok(Value::ok(Value::Unit))
        }
        _ => unreachable!("dispatch::time_sleep::goi chỉ nhận StdId::TimeSleepMs"),
    }
}
