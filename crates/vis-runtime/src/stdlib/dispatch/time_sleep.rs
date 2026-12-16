// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 121 (VD-518)** — `time.sleep_ms`; **ST-843 (ADR-021)** mở timer hợp tác trong frame.
//!
//! Ngoài frame: `thread::sleep` như cũ. Trong frame: `ms = 0` trả ngay; `ms > 0` đăng ký timer
//! tổng hợp qua `Scheduler::frame_reactor_sleep`, trả `Abort::Pending` để scheduler chạy task
//! khác — **không** block luồng. Validate âm/trần trước cả hai đường.

use std::time::Duration;

use super::super::*;

/// Trần 24 giờ — đủ cho script thực dụng, chặn tràn/treo vô hạn do lỗi gõ.
use vis_core::limits::SLEEP_MAX_MS as MAX_SLEEP_MS;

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
                if ms == 0 {
                    return Ok(Value::ok(Value::Unit));
                }
                return host.sched().borrow_mut().frame_reactor_sleep(ms, span);
            }
            if ms > 0 {
                std::thread::sleep(Duration::from_millis(ms as u64));
            }
            Ok(Value::ok(Value::Unit))
        }
        _ => unreachable!("dispatch::time_sleep::goi chỉ nhận StdId::TimeSleepMs"),
    }
}
