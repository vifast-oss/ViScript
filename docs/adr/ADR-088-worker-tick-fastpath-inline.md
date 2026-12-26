<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-088 — Guard `steps & 1023` inline cho `worker_tick` + `worker_tick_cham` `#[inline(never)]` (`v0.57.0`)

- **Trạng thái:** chấp nhận (`VD-1138`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/worker.rs`, `ST-1604`..`ST-1606`

## 1. Bối cảnh

`exec_stmt` và `vao_expr` gọi `Interp::worker_tick` mỗi câu lệnh/biểu thức; wrapper gọi `vis_runtime::worker::worker_tick`, nơi chỉ kiểm `steps & 1023 != 0` rồi trả `None`. Phần lớn 1023/1024 lần gọi là lời gọi hàm vô ích dù không có worker/cancel/deadline.

## 2. Quyết định

- `Interp::worker_tick` thành wrapper `#[inline]`: nếu `self.steps & 1023 != 0` trả `None` ngay; chỉ mốc 1.024 gọi `worker_tick_cham` (`#[inline(never)]`) chứa nguyên lời gọi `vis_runtime::worker::worker_tick` (tín hiệu dừng, deadline, cancel). Giữ nguyên mốc `steps` và thứ tự gọi; 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `130 → 128 ms` (**−1,54%**); `showbench46` `501 → 477 ms` (**−4,79%**); `opt-bench` `27 → 26 ms` (**−3,70%**); `mapbench` `25 → 25 ms` (**0,00%**). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.57.0/ab-workertick.log`.

## 4. Hệ quả

- Guard 1023/1024 lời gọi bị loại tại call-site; safe point thật giữ nguyên qua `worker_tick_cham`. Tài liệu: `docs/vi/nang-cap-0.56-len-0.57.md` (ST-1605).
