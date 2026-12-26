<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-079 — Fast-path ngân sách tắt + `#[inline]` `charge` cho interpreter (`v0.48.0`)

- **Trạng thái:** chấp nhận (`VD-1120`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-runtime/src/rt/fee.rs`, `crates/vis-interp/src/frame/core.rs`, `ST-1577`..`ST-1579`

## 1. Bối cảnh

Hồ sơ `perf` (bản release debug symbol) sau `v0.47.0` cho thấy chi phí `charge` ngân sách ngữ nghĩa vẫn chiếm ~15–17% self-time interpreter trên `listbench` với `--unlimited-budget`: mỗi biểu thức/câu lệnh gọi `Interp::charge` → `fee::charge` → `BUDGET.with(RefCell::borrow_mut)` dù ngân sách đang tắt (`Budget.enabled == false`), tốn TLS + borrow + call overhead. Ngân sách mặc định 40M vẫn cần giữ nguyên ngữ nghĩa khi bật.

## 2. Quyết định

- Thêm `thread_local! static BUDGET_ON: Cell<bool>` trong `vis-runtime::rt::fee` làm bản sao nhanh của `Budget.enabled`, đồng bộ tại mọi điểm đổi trạng thái (`bat_dau_phien` nhánh unlimited/reset, `tat_ngan_sach_phien_for_test`, `enable_for_test`, `disable_for_test`, `enable_measure_for_test`).
- `fee::charge` kiểm `BUDGET_ON` trước: tắt ⇒ trả `None` ngay không `borrow_mut`; bật ⇒ giữ nguyên 100% luật ngân sách/quota/trace. Thêm `#[inline]` cho `fee::charge` và `Interp::charge`.
- Không đổi API/ABI/format (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`); hành vi trap/char/trace/quota giữ nguyên.

## 3. Đo A/B (binary release, `taskset -c 2`, 5 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): median `220 → 189 ms` (**−14,09%**); `showbench46` (stdout `29888890`): `671 → 582 ms` (**−13,26%**); `opt-bench` (stdout `38995450`): `39 → 34 ms` (**−12,82%**).
- Kiểm thêm 3 cặp ngân sách mặc định (không `--unlimited-budget`): `listbench47` `227 → 225 ms` (−0,88%), `showbench46` `667 → 660 ms` (−1,05%) — không hồi quy; không tuyên bố mạnh hơn nhiễu. Log `/home/ps/vislogs/release-v0.48.0/ab-charge-fast.log`.

## 4. Hệ quả

- Đường ngân sách tắt rẻ hơn rõ rệt cho interpreter/worker test và `--unlimited-budget`; đường ngân sách bật giữ nguyên semantics (kiểm thêm một Cell flag). Tài liệu: upgrade guide `docs/vi/nang-cap-0.47-len-0.48.md` (ST-1578).
