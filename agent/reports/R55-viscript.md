<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R55 — Báo cáo ViScript (Sóng 121 · `time.sleep_ms` + `io.read_stdin`)

- **Round:** R55
- **HEAD:** `c93342de`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-435a..b` trên `plan/std-time-io` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 121 thêm hai hàm thực dụng cho scripting: `time.sleep_ms` **sync-only** và
`io.read_stdin`. Cả hai **không** dùng `thread::sleep`/đọc stdin trong frame async:
khi `sched.frame.enabled` bật, trả `Err` dữ liệu rõ ràng để scheduler không bị chặn.
`std.proc` đầy đủ và timer động async được hoãn sang sóng riêng (xem `VD-518`).

## 2. Kết quả A/B

Không đo hiệu năng (2 hàm không nằm trên đường nóng). `vis-diff 100k lech=0` xác nhận
hai engine tương đương; 1 ca CLI bơm cùng stdin cho interp và VM, so **từng byte**
stdout.

## 3. Thay đổi

- **`std.time.sleep_ms(ms)`**:
  - `0..=86_400_000` ms (trần 24 h); âm/vượt trần ⇒ `Err(Error)` dữ liệu, không trap.
  - `0` trả `Ok(())` ngay; frame async ⇒ `Err` “không fallback blocking”.
  - Dispatch mới `dispatch/time_sleep.rs`; route riêng trong `stdlib.rs`.
- **`std.io.read_stdin()`**:
  - `IoHost` thêm default `read_stdin` (host cũ/mock không phải sửa) + native override.
  - Đọc tới EOF, cap **8 MiB**, UTF-8 **lossy**; lỗi đọc ⇒ `Err` dữ liệu.
  - Thiếu host/WASI ⇒ `VS0604`; frame async ⇒ `Err` dữ liệu.
- **Test**: unit `st420a_tests` (sleep 0/20 ms biên lỏng, âm/trần, frame Err; stdin mock,
  host lỗi, thiếu host); CLI parity `stdlib_it/time_io.rs`; `host_parity` 78 → **79**
  (`time.sleep_ms` có lời gọi thật).

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 66,3 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI conformance 400×2, 0 hỏng).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS lượt 1** (exit 0).

## 5. Ghi chú

- `time.sleep_ms` **không** nhận hủy/deadline; script async muốn chờ phải dùng cơ chế
  scheduler hiện có. Đây là giới hạn có chủ đích, không phải bug im lặng.
- `io.read_stdin` đọc **toàn bộ** stdin tới EOF, không phải từng dòng; script pipeline
  nên kiểm `s == ""` để nhận biết EOF. Cap 8 MiB tính theo **byte** trước khi giải mã.
- `thread::sleep` chỉ chạy khi frame tắt (đường sync); worker async `>1` không mang host
  nên `io.read_stdin` trả `VS0604` như `std.env`/`std.io` cũ.

## 6. Việc tiếp theo

- **Sóng 122 `plan/std-url`**: `url.encode`, `url.decode`, `url.parse_query`,
  `url.build_query` — thuần Rust, không host, không dep mới; test biên UTF-8/`%` hỏng.
- Sau đó cân nhắc `std.csv` (RFC 4180) và `std.proc` MVP biểu thức (`ExecOut`), rồi mốc
  **`v0.2.0`**.
