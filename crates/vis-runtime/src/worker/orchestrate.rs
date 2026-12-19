// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-317b (§4)** — orchestration worker **dùng chung** interp ↔ VM.
//!
//! Trước đây `vis-interp/src/rt/exec.rs` và `vis-vm/src/vm/worker.rs` giữ hai bản gần sao của
//! cùng một máy trạng thái: áp outcome vào proxy + cache `Task`, flush output đúng một lần
//! (`VS0509` ghi chéo / `VS0506` huỷ), rút outcome từ `OutcomeBoard`. Tệp này là **một nguồn**
//! cho các mảnh thuần engine-agnostic; runner thân (cây HIR vs module VBC1), snapshot globals và
//! chỗ ghi stdout vẫn thuộc từng engine.
//!
//! Hành vi không đổi: cùng message/mã lỗi, cùng thứ tự áp outcome, flush đúng một lần.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use vis_core::trap::{Abort, Trap};
use vis_core::value::{Task, TrangThai, Value};
use vis_syntax::Span;

use crate::codes::TASK_ERR;
use crate::rt::exec_state::TaskProxy;
use crate::worker::{OutcomeBoard, TaskErr, TaskId, TaskOutcome};

/// **Sóng 171 (VD-569)** — safe point huỷ hợp tác dùng chung interp ↔ VM: kiểm mỗi 1024 bước,
/// ưu tiên deadline rồi cờ huỷ; `None` khi runtime thường (không deadline/cờ).
#[inline]
pub fn worker_tick(
    steps: usize,
    cancel: Option<&AtomicBool>,
    deadline: Option<Instant>,
    span: Span,
) -> Option<Abort> {
    if steps & 1023 != 0 {
        return None;
    }
    // **ST-1438 (0.15-2C/VD-1034)**: tín hiệu OS đặt cờ dừng mềm (khi HTTP server đang chạy)
    // ⇒ trap huỷ tại safe point để handler dài không giữ event loop/drain vô hạn.
    if vis_core::signal::da_yeu_cau_dung() {
        return Some(Abort::Trap(Trap::mau(crate::codes::RT, "t0558", span, &[])));
    }
    if let Some(d) = deadline {
        if Instant::now() >= d {
            return Some(Abort::Trap(Trap::mau(crate::codes::RT, "t0558", span, &[])));
        }
    }
    let c = cancel?;
    if c.load(Ordering::Acquire) {
        Some(Abort::Trap(Trap::mau(crate::codes::RT, "t0558", span, &[])))
    } else {
        None
    }
}

/// Mã **VS0509** — ghi chéo worker (ST-290 cấp, ST-292 dùng).
pub fn ma_ghi_cheo() -> &'static vis_diag::Code {
    crate::codes::CROSS
}

/// Trap từ lỗi chuỗi của worker: **luôn** bọc `VS0506`, giữ mã gốc trong message (kể cả
/// `VS0510`) — cùng hợp đồng task-error với W=1.
pub fn loi_task(task: &Task, m: TaskErr) -> Trap {
    // **ST-1233 Tier-2**: lỗi kết quả không Sendable giữ mã ngoài `VS0506` + câu legacy
    // nguyên văn (`Vi`), nhưng gắn mẫu `NotSendable[result]` để bản dịch giữ loại giá trị.
    if let TaskErr::Budget { remaining, legacy } = &m {
        return Trap::new(
            TASK_ERR,
            format!("tác vụ `{}` lỗi: {legacy}", task.ten),
            task.span,
        )
        .dich(
            vis_diag::MsgId::BudgetExceeded,
            ["worker".to_string(), "0".to_string(), remaining.to_string()],
        );
    }
    if let TaskErr::NotSendable { kind, legacy } = &m {
        return Trap::new(
            TASK_ERR,
            format!("tác vụ `{}` lỗi: {legacy}", task.ten),
            task.span,
        )
        .dich(
            vis_diag::MsgId::NotSendable,
            [
                kind.token().to_string(),
                "result".to_string(),
                task.ten.clone(),
            ],
        );
    }
    let m = m.to_string();
    // `m` thường có dạng `VSxxxx: chi tiết`; tách mã gốc cho mẫu MsgId, giữ nguyên chuỗi gốc.
    let (ma_goc, chi_tiet) = match m.split_once(':') {
        Some((d, rest)) if d.trim().starts_with("VS") && d.trim().len() == 6 => {
            (d.trim().to_string(), rest.trim().to_string())
        }
        _ => ("VS0506".to_string(), m.clone()),
    };
    Trap::new(
        TASK_ERR,
        format!("tác vụ `{}` lỗi: {m}", task.ten),
        task.span,
    )
    .dich(
        vis_diag::MsgId::TaskFailed,
        [task.ten.clone(), ma_goc, chi_tiet],
    )
}

/// Áp một outcome vào proxy + cache `Task`; **không** flush output.
///
/// Trả `(task.id của main, kết quả)` để engine gọi `Scheduler::frame_task_done` theo scheduler
/// của mình (interp giữ `Scheduler` trong `ExecState`, VM giữ `Rc<RefCell<Scheduler>>`).
pub fn ap_dung_outcome(p: &mut TaskProxy, o: TaskOutcome) -> (u32, Result<Value, Trap>) {
    p.done = true;
    p.output = o.output.clone();
    p.dirty = o.dirty.clone();
    p.cancelled = o.cancelled;
    let ket = match o.result {
        Ok(sv) => Ok(sv.to_value()),
        Err(m) => Err(loi_task(&p.task, m)),
    };
    *p.task.kq.borrow_mut() = Some(ket.clone());
    p.task.trang_thai.set(TrangThai::Xong);
    (p.task.id, ket)
}

/// **ST-844b2** — outcome của task **bị scope huỷ**: flush output nhưng **không** surface
/// `VS0506`, đánh `Huy` và để `kq = None` (final join coi như đã dọn, không bịa lỗi huỷ).
pub fn ap_dung_huy(p: &mut TaskProxy, o: TaskOutcome) -> (u32, Result<Value, Trap>) {
    p.done = true;
    p.output = o.output;
    p.dirty.clear();
    p.cancelled = false;
    p.task.trang_thai.set(TrangThai::Huy);
    (p.task.id, Ok(Value::Unit))
}

/// **ST-844c3 (audit B3/B4)** — outcome của task bị người dùng `cancel()`/trigger huỷ:
/// giữ cờ `cancelled` (final join surface `VS0506`) và **không** ghi cache `Ok`, để `await`
/// task `Huy` trap thay vì trả `()`.
pub fn ap_dung_user_cancel(p: &mut TaskProxy, o: TaskOutcome) -> (u32, Result<Value, Trap>) {
    p.done = true;
    p.output = o.output;
    p.dirty.clear();
    p.cancelled = true;
    p.task.trang_thai.set(TrangThai::Huy);
    (
        p.task.id,
        Err(Trap::mau(TASK_ERR, "t0558", p.task.span, &[])),
    )
}

/// Lấy (và đánh dấu đã lấy) output của proxy **đúng một lần**.
///
/// `None` nếu proxy đã flush trước đó. `Some((output, None))` khi sạch; `Some((output, Some(trap)))`
/// khi `dirty` (`VS0509`) hoặc `cancelled` (`VS0506`) — engine tự append `output` rồi trả trap.
pub fn flush_proxy(p: &mut TaskProxy, span: Span) -> Option<(String, Option<Trap>)> {
    if p.flushed {
        return None;
    }
    p.flushed = true;
    let output = std::mem::take(&mut p.output);
    let dirty = std::mem::take(&mut p.dirty);
    let cancelled = p.cancelled;
    let ten = p.task.ten.clone();
    let loi = if !dirty.is_empty() {
        let bien = dirty.join(", ");
        Some(
            Trap::new(
                ma_ghi_cheo(),
                format!("ghi chéo worker (W>1): biến {bien} (task `{ten}`)"),
                span,
            )
            .dich(vis_diag::MsgId::CrossWorkerWrite, [bien, ten.clone()]),
        )
    } else if cancelled {
        Some(Trap::mau(TASK_ERR, "t0558", span, &[]))
    } else {
        None
    };
    Some((output, loi))
}

/// Áp outcome (nếu có) rồi flush proxy — dùng chung cho `final_join` hai engine.
///
/// Không đụng stdout: trả `Some((output, Option<Trap>))` để engine tự ghi output của mình.
///
/// **ST-318a (#204)**: nếu outcome mang `Err(..)` (lỗi thân task mà **không ai await**), trap
/// `VS0506` đã cache trong `task.kq` được trả kèm — cùng message/mã/span như đường frame
/// (`frame_final_join` quét `kq`). Trap `dirty` (`VS0509`)/`cancelled` của `flush_proxy` vẫn
/// **thắng** để giữ thứ tự cũ; proxy đã flush (đã await) không bị báo lại.
pub fn ap_va_flush(p: &mut TaskProxy, o: Option<TaskOutcome>) -> Option<(String, Option<Trap>)> {
    let mut loi_ket = None;
    if let Some(o) = o {
        if !p.done {
            let (_, ket) = ap_dung_outcome(p, o);
            loi_ket = ket.err();
        }
    }
    if loi_ket.is_none() {
        loi_ket = match p.task.kq.borrow().as_ref() {
            Some(Err(t)) => Some(t.clone()),
            _ => None,
        };
    }
    let span = p.task.span;
    let (output, loi) = flush_proxy(p, span)?;
    Some((output, loi.or(loi_ket)))
}

/// Rút outcome đã sẵn sàng từ `OutcomeBoard`; `block` ⇒ chờ tối đa **50 ms** (như P4 cũ).
///
/// Không giữ borrow `RefCell` của engine khi chờ — caller lấy `ids` trước rồi gọi hàm này.
pub fn rut_outcome(board: &OutcomeBoard, ids: &[TaskId], block: bool) -> Vec<TaskOutcome> {
    if ids.is_empty() {
        return Vec::new();
    }
    let mut outs = Vec::new();
    if block {
        if let Ok((_, o)) = board.wait_any_timeout(ids, Duration::from_millis(50)) {
            outs.push(o);
        }
    }
    for id in ids {
        if let Some(o) = board.try_take(*id) {
            outs.push(o);
        }
    }
    outs
}

/// **ST-317b** — pump **một nguồn** cho hai engine: rút outcome rồi gọi `ap` cho từng cái.
///
/// `board`/`ids` lấy **trước** khi gọi (không giữ borrow `RefCell` của engine qua 50 ms chờ);
/// closure `ap` của engine tự báo scheduler/`frame_task_done`.
pub fn pump<F: FnMut(TaskOutcome)>(
    board: &OutcomeBoard,
    ids: &[TaskId],
    block: bool,
    mut ap: F,
) -> usize {
    let outs = rut_outcome(board, ids, block);
    let n = outs.len();
    for o in outs {
        ap(o);
    }
    n
}

#[cfg(test)]
mod s171_tests {
    use super::*;

    #[test]
    fn tick_chi_kiem_moi_1024_buoc_va_thu_tu_deadline_cancel() {
        let huy = AtomicBool::new(true);
        assert!(
            worker_tick(1, Some(&huy), None, Span::default()).is_none(),
            "chưa tới mốc 1024 bước thì không kiểm"
        );
        let a = worker_tick(1024, Some(&huy), None, Span::default()).expect("phải huỷ");
        match a {
            Abort::Trap(t) => assert!(t.msg.contains("tác vụ bị huỷ"), "{:?}", t.msg),
            other => panic!("phải Trap: {other:?}"),
        }
        let khong = AtomicBool::new(false);
        assert!(worker_tick(0, Some(&khong), None, Span::default()).is_none());
        assert!(worker_tick(0, None, None, Span::default()).is_none());

        let qua_khu = Instant::now() - Duration::from_secs(1);
        assert!(
            worker_tick(0, None, Some(qua_khu), Span::default()).is_some(),
            "deadline quá khứ phải huỷ dù không có cờ"
        );
    }
}
