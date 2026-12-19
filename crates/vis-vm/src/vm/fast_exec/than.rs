// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — preflight/commit/FastLoopExit tách cơ cấu từ `fast_exec.rs` (giữ `#[inline(always)]`).
use super::*;

/// Kiểm tra nhanh `safety_fuel`, `deadline` và `budget_remaining` trước khi chạy `FastOp`.
/// Trả `false` ⇒ đồng bộ `fr.pc` và rơi về đường chuẩn `Th::exec`.
#[inline(always)]
pub(crate) fn preflight(vm: &Vm<'_>, steps_n: usize, w: u32) -> bool {
    let next_steps = vm.steps + steps_n;
    if next_steps > vm.safety_fuel {
        return false;
    }
    if vm.deadline.is_some() && ((vm.steps >> 12) != (next_steps >> 12) || (vm.steps & 0xFFF) == 0)
    {
        return false;
    }
    // **ST-1438**: khi có tín hiệu dừng mềm, rời vòng fast tại biên 1024 bước để `exec_raw`
    // chạy safe point `worker_tick`/trap huỷ (0 extra atomic load ngoài biên).
    if (vm.steps >> 10) != (next_steps >> 10) && vis_core::signal::da_yeu_cau_dung() {
        return false;
    }
    if w != 0 && (w as i64) > vm.budget_remaining {
        return false;
    }
    true
}

#[inline(always)]
pub(crate) fn commit(vm: &mut Vm<'_>, steps_n: usize, w: u32) {
    vm.steps += steps_n;
    if w != 0 {
        vm.budget_remaining -= w as i64;
        vm.budget_used += w as i64;
    }
}

#[inline(always)]
pub(crate) fn track_dinh(vm: &mut Vm<'_>, st_len: usize, st_base: usize) {
    let d = st_len.saturating_sub(st_base);
    if d > vm.dinh {
        vm.dinh = d;
    }
}

/// Kết quả thoát khỏi vòng lặp nhanh `exec_fast_loop`.
pub(crate) enum FastLoopExit {
    /// Hàm gốc (`frames` rỗng) đã `Return` giá trị cuối.
    ReturnRoot(Value),
    /// **ST-860**: lỗi/trap phát sinh giữa FastOp (callback stream) — truyền thẳng lên
    /// `Th::exec`, không chạy lại hiệu ứng phụ.
    Trap(vis_core::trap::Abort),
    /// Rơi về vòng lặp chuẩn `Th::exec` (đã đồng bộ `fr.pc`).
    Fallback,
}
