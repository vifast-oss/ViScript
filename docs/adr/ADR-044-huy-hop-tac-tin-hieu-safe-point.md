<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-044 — Huỷ hợp tác tại safe point khi có tín hiệu dừng mềm

- **Trạng thái**: `ACCEPTED` (2026-12-20, `ST-1438`, `VD-1034` theo `VD-1014`).
- **Căn cứ**: `KE-HOACH-0.15.0.md` `0.15-2C` (signal hook cấp cancellation, không block scheduler); `ST-1436`/`ADR-043` (hook tín hiệu đặt cờ `vis_core::signal::da_yeu_cau_dung`).

## Quyết định

1. **Safe point mỗi 1024 bước** dùng chung interp ↔ VM qua `vis_runtime::worker::worker_tick`:
   - Trước đây `worker_tick` kiểm deadline/cờ huỷ worker; bổ sung kiểm `vis_core::signal::da_yeu_cau_dung()` (cờ chỉ được đặt khi `http.serve`/`serve_once` đang chạy nhận `SIGINT`/`SIGTERM`/Ctrl-C, nên chương trình thường không bị ảnh hưởng).
   - Khi cờ bật ⇒ trả `Abort::Trap` mã `VS0501` + mẫu `t0558` ("tác vụ bị huỷ") tại safe point; interp gọi `worker_tick` ở mỗi câu lệnh/biểu thức, VM gọi ở đường chuẩn qua `budget_charge`.
   - VM `exec_fast_loop::preflight` rời vòng fast tại biên 1024 bước khi cờ bật (chỉ 1 atomic load ở biên, 0 overhead ngoài biên) để `exec_raw` chạy safe point; `exec_raw` kiểm cờ tại `steps % 1024 == 0` cho cả đường có/không `budget_fast_ok`.
2. **Hệ quả HTTP**: handler đang chạy vòng lặp dài bị trap tại safe point ⇒ `http.serve` trả `500` cho request đang xử lý (log stderr như handler trap) rồi drain sạch và thoát `0`; không chờ hết hạn drain 5 s hay VM safety fuel. Handler hoàn tất trước safe point vẫn trả đáp bình thường.
3. **Không đổi**: `API-STD = 594/35`, `API-CODES = 59`, `VBC1 VERSION = 2`, cache, `Value` 32B, 0 `unsafe`; không thêm dependency. Mã `t0558` và câu chẩn đoán 5 ngữ tái dùng nguyên trạng.

## Hệ quả & kiểm chứng

- `net_pkg_it/http_signal.rs::st1438_tin_hieu_huy_handler_vong_lap_dai` PASS cả interp ≡ VM: server đang chạy `/spin` vòng lặp không thoát, gửi `SIGTERM` ⇒ client nhận `500`, server thoát `0` < 2 s.
- Giới hạn: safe point là đồng bộ trong cùng luồng (không preempt callback native/host đang chặn); blocking pool cho `fs`/DNS/sqlite/proc vẫn là hạng mục riêng.
