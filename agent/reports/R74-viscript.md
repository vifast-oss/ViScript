<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R74 — Báo cáo ViScript (Sóng 140 · `env.get_or`/`require`/`parse`)

- **Round:** R74
- **HEAD:** `d700a719`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-454a..b` trên `plan/std-env-utils` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 140 bổ sung tiện ích `std.env`: `get_or` (mặc định), `require` (thiếu ⇒ `Err`) và
`parse` đọc **`.env`** thuần Rust (comment `#`, `export`, quote đơn/kép + escape, khoá trùng
last-wins, lỗi kèm số dòng). API-STD 291 → **294**, module 24 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho cả 3 hàm.

## 3. Thay đổi

- **`crates/vis-core/src/env.rs`** (mới): `parse_dotenv` trả cặp theo thứ tự xuất hiện;
  value trần bỏ comment ` #…`, `'…'` nguyên văn, `"…"` escape `\\ \" \n \r \t`.
- **`dispatch/env.rs`**: 3 nhánh; `get_or`/`require` qua `EnvHost` (thiếu host ⇒ `VS0604`),
  `require` thiếu biến ⇒ `Err(Error)` dữ liệu.
- **Wiring**: registry 3 hàng, router, `stdid_tests` 294, `stdlib_ty` 294, `api_dong_bang` 3/3,
  `agent/API-STD.txt` regen 294/24.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` 4293/4293 @ `d700a719`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: lần đầu **1 ca flake** `vd270_test_slowest` dưới tải đồng thời
  (đơn vị `cham` 579 us, không chẩn đoán `VS?`); **targeted 3× PASS + workspace test đơn PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 294; `stdlib_ty` 294; `api_dong_bang` 3/3.

## 5. Ghi chú

- `env.parse` **không** ghi vào môi trường tiến trình (thuần); người dùng tự chọn biến cần dùng.
- `get` vẫn trả `None` cho biến rỗng? Không — biến rỗng trả `Some("")`; `get_or` chỉ dùng
  default khi **thiếu** biến.

## 6. Việc tiếp theo

- **Sóng 141 (`plan/std-ini`)**: `ini.parse`/`ini.encode` (INI thuần, phẳng `section.key`),
  API-STD 296/25.
