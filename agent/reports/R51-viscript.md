<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R51 — Báo cáo ViScript (Sóng 117 · `std.math` + `std.base64`)

- **Round:** R51
- **HEAD:** `0fe581da`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-431a..b` trên `plan/std-math` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 117 mở Chặng 1 của lộ trình thực dụng bằng hai thư viện **thuần, 0 host, 0 dep**:
`std.math` (26 hàm `f64`/`i64`) và `std.base64` (6 hàm, bảng chuẩn + URL-safe). Đây là
nhóm API ROI cao nhất sau Sóng 116 vì không cần thêm trait `Host`, không chạm frame
async, không có rủi ro blocking/cancel — khác `std.env`/`std.io`/`std.proc` phải thiết
kế host trait và wiring interp/VM/CLI trước.

Kết quả: `API-STD` 176 → **208 hàm**, `MODULES` 11 → **13**; registry, `stdid_tests`,
`api_dong_bang`, `stdlib_ty` và CLI parity interp≡VM đều xanh. Không đổi bytecode,
không đổi `Value`, không đổi hành vi chương trình cũ.

## 2. Kết quả A/B

Sóng này **không đo hiệu năng** (thư viện thuần, không chạm đường nóng FastOp/VM).
Bộ 11 bài của Sóng 116 giữ nguyên kỳ vọng; `cargo test --workspace` PASS xác nhận
không hồi quy ngữ nghĩa. Bất biến `size_of::<Value>() == 32` và `VBC1 VERSION = 2`
không đổi.

## 3. Thay đổi

- **`ST-431a` — `std.math`**: `abs`, `abs_int`, `min`, `max`, `clamp`, `floor`, `ceil`,
  `round`, `trunc`, `sqrt`, `pow`, `exp`, `ln`, `log10`, `log2`, `sin`, `cos`, `tan`,
  `asin`, `acos`, `atan2`, `hypot`, `is_nan`, `is_inf`, `pi`, `e`. Miền IEEE trả
  `NaN`/`±inf` thay vì trap; `abs_int(i64::MIN)` trap `VS0501`; `clamp` không panic
  khi `lo > hi` (khác `f64::clamp`).
- **`ST-431b` — `std.base64`**: `encode`/`encode_url` (`list[int] -> str`),
  `decode`/`decode_url` (`str -> Result[list[int], Error]`), `encode_str`/`decode_str`
  (UTF-8). Bảng chuẩn có padding; URL-safe (`-_`) không padding. `decode*` trả `Err`
  cho dữ liệu sai, không trap; `encode*` trap `VS0501` nếu byte ngoài `0..=255`.
- **Hạ tầng**: thêm `Ty::ListInt`; `dispatch/math.rs`, `dispatch/base64.rs`;
  `MODULES` 13; `agent/API-STD.txt` +26/+6 dòng; cập nhật `stdlib_ty` (208),
  `api_dong_bang`, `stdid_tests` (208), SPEC/COMPATIBILITY/README/CHEAT-SHEET.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 66,3 s).
- `./bin/vis-targets --wasm`: **PASS**.
- `fuzz_mutate` + `worker_leak_it`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case.
- `psvn` Windows gate: **PASS** (`vis-remote-exit=0`).

## 5. Ghi chú

- Bài học: nhóm API thuần (không host) cho ROI cao, ít rủi ro và dễ khoá hợp đồng
  bằng unit + parity; nên làm trước nhóm chạm OS.
- `std.env`/`std.io`/`std.proc` vẫn cần `EnvHost`/`IoHost`/`ProcHost` + wiring ba tầng;
  `proc.run` blocking và `time.sleep_ms` cần thiết kế timeout/cancel/frame trước.
- `Ty::ListInt` là biến kiểu mới đầu tiên sau `ListStr`; mọi match `Ty` vét cạn đã
  cập nhật (`helper.rs`, `api_dong_bang.rs`, `stdlib_ty.rs`).

## 6. Việc tiếp theo

- **Sóng 118 `plan/std-sys-a`**: `std.env` (`get`/`has`/`vars`/`os`/`arch`/`home_dir`/
  `temp_dir`) + `std.io` (`eprint`/`eprintln`/`is_tty`) qua trait host mới; thiếu host
  hoặc WASI trả `VS0604`.
- **Sóng 118b `plan/std-sys-b`**: `read_stdin`/`read_line`, `std.proc`, `time.sleep_ms`
  sau khi chốt thiết kế timeout/cancel/frame.
