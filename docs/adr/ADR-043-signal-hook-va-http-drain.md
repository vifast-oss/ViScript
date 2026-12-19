<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-043 — Hook tín hiệu OS (`SIGINT`/`SIGTERM`/Ctrl-C) cho `http.serve` drain

- **Trạng thái**: `ACCEPTED` (2026-12-20, `ST-1436`, `VD-1032` theo `VD-1014`).
- **Căn cứ**: `KE-HOACH-0.15.0.md` `0.15-2C` (signal hook cấp cancellation), `ST-1434` (graceful drain qua `X-Vis-Shutdown`), `ADR-020`.

## Quyết định

1. **Cờ dùng chung `vis-core::signal`** (không phụ thuộc OS, WASM vẫn biên dịch): `yeu_cau_dung()`/`da_yeu_cau_dung()` (yêu cầu dừng mềm), `dat_http_dang_chay()`/`http_dang_chay()` (có `http.serve` đang chạy), `dat_lai()` (dọn sau khi server trả về).
2. **Watcher native `vis-host-native::signal`** (chỉ bật khi feature `http2`, ngoài wasm32 — `vis-cli` default bật):
   - Thread riêng `vis-signal` chạy tokio runtime một luồng (`rt` + `signal`), đăng ký xong stream tín hiệu rồi mới báo sẵn sàng cho `cai_dat()` (không đua lúc khởi động).
   - Unix: `SIGINT` → mã `130`, `SIGTERM` → mã `143`; Windows: `Ctrl-C` → `130`.
   - `vis_core::signal::http_dang_chay()` bật: tín hiệu đầu đặt cờ dừng mềm ⇒ `http_server` đi vào cùng đường drain `ST-1434` (ngừng accept, đóng keep-alive nhàn rỗi, hoàn tất request đang xử lý tối đa 5 s, trả `Ok(())`, thoát `0`); tín hiệu lần hai thoát ngay theo mã tín hiệu (drain cưỡng bức).
   - Không có HTTP server đang chạy: thoát ngay `130`/`143` như hành vi shell thông thường.
   - Core build không bật feature `http2` giữ nguyên hành vi tín hiệu mặc định của OS (không kéo tokio).
3. **Dependency**: bật feature `rt` + `signal` của `tokio = 1.54.1` đã có trong workspace; Cargo.lock thêm transitive `signal-hook-registry 1.4.8` (cùng `errno` đã có). Đây là ngoại lệ dependency thứ hai sau `regex-lite`, có ADR; 0 `unsafe` trong mã dự án (tokio/signal-hook-registry xử lý syscall nội bộ như các dependency sẵn có).
4. **Không đổi**: `API-STD = 594/35`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, `VIS_PLUGIN_ABI_V3 = 3`, cache; không `vis migrate`.

## Hệ quả & kiểm chứng

- `http.serve` nhận `SIGINT`/`SIGTERM`/Ctrl-C để drain thay vì bị kill thô; tín hiệu lần hai vẫn buộc dừng. Giới hạn: Windows mới hook `Ctrl-C` (chưa `Ctrl-Break`/`Ctrl-Close`); chưa có API ngôn ngữ cho `timeout`/`abort`/`scope` huỷ theo tín hiệu (hạng mục blocking pool/cancellation rộng hơn vẫn mở).
- Test Unix `net_pkg_it/http_signal.rs` 3/3 (SIGINT/SIGTERM drain giữ `/slow` + parity interp≡VM; tín hiệu lần hai thoát `143`; script không HTTP thoát `130`/`143`).
