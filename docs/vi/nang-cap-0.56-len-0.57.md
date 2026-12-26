<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.56.0` lên `v0.57.0` (bản phát hành 2026-12-26) — guard `worker_tick` inline + `worker_tick_cham`

> **Trạng thái**: **bản phát hành `v0.57.0`** (2026-12-26, `VD-1138`, `ST-1604`..`ST-1606`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.57.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.56.0`. Bản trước là `v0.56.0` (2026-12-26, `VD-1056`/`VD-1136`/`VD-1137`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Guard `steps & 1023` inline cho `Interp::worker_tick`** (`crates/vis-interp/src/interp/worker.rs`): wrapper `#[inline]` trả `None` ngay khi `self.steps & 1023 != 0`; chỉ mốc 1.024 bước gọi `worker_tick_cham(span)` (`#[inline(never)]`) chứa nguyên lời gọi `vis_runtime::worker::worker_tick` (tín hiệu dừng, deadline, cancel). Guard này giống hệt guard đầu của `vis_runtime::worker::worker_tick` nên loại 1023/1024 lời gọi hàm vô ích mà không đổi mốc bước hay hành vi huỷ/deadline/tín hiệu.
- Giữ nguyên semantics/VM/mốc `steps`; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 11 cặp xen kẽ A=baseline `v0.56.0` vs B=refactor; log `/home/ps/vislogs/release-v0.57.0/ab-workertick.log`.
- `listbench47` (stdout `731224000`): **`130 → 128 ms` (−1,54%)**; `showbench46` (stdout `29888890`): **`501 → 477 ms` (−4,79%)**; `opt-bench` (stdout `38995450`): **`27 → 26 ms` (−3,70%)**; `mapbench` (stdout `15737616`): **`25 → 25 ms` (0,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; không tối ưu thêm nhánh cancel/deadline; chưa cache literal; chưa mở rộng đường nhanh khác; các non-goal `v0.56.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1604`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; workspace/cli_it PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.57.0`.
