<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-086 — Chụp trạng thái ngân sách vào `Interp` để bỏ `charge` khi ngân sách tắt (`v0.55.0`)

- **Trạng thái:** chấp nhận (`VD-1134`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-runtime/src/rt/fee.rs`, `crates/vis-interp/src/interp.rs`, `crates/vis-interp/src/frame/core.rs`, `ST-1598`..`ST-1600`

## 1. Bối cảnh

`Interp::charge` được gọi ở mọi nút biểu thức, câu lệnh, vòng lặp và lệnh gán. Khi ngân sách tắt (`--unlimited-budget`/mặc định tắt theo phiên), mỗi lần gọi vẫn vào `fee::charge` và truy cập thread-local `BUDGET_ON` dù kết quả luôn `None`.

## 2. Quyết định

- Thêm `fee::budget_enabled()` (`#[inline]`) đọc `BUDGET_ON`; `Interp` chụp `budget_on` lúc `Interp::new` (sau `bat_dau_phien`, trước khi chạy; worker lease vẫn đi nhánh `worker_budget` riêng).
- `Interp::charge`: nếu `!self.budget_on && self.worker_budget.is_none()` trả `None` ngay, không gọi `fee::charge`/thread-local.
- 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `129 → 126 ms` (**−2,33%**); `showbench46` `532 → 518 ms` (**−2,63%**); `opt-bench`/`mapbench` 0,00%. stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.55.0/ab-budgetflag.log`.

## 4. Hệ quả

- Bỏ chi phí thread-local trên mọi `charge` khi tắt ngân sách; khi bật ngân sách (test-hook/CLI) hoặc worker lease hành vi giữ nguyên. Tài liệu: upgrade guide `docs/vi/nang-cap-0.54-len-0.55.md` (ST-1599).
