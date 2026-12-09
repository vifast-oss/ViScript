<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R69 — Báo cáo ViScript (Sóng 135 · `std.log`)

- **Round:** R69
- **HEAD:** `329e8f30`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-449a..b` trên `plan/std-log` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 135 thêm **`std.log`** (5 hàm): `debug/info/warn/error(msg)` và
`with_fields(level,msg,fields)`. Lọc theo `VIS_LOG_LEVEL` (`debug|info|warn|error|off`,
mặc định `info`, giá trị lạ ⇒ `Err`), định dạng `VIS_LOG_FORMAT=text|json`, ghi **stderr**
qua `IoHost`, **không timestamp** (tất định interp ≡ VM). API-STD 280 → **285**, module 23 → **24**.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity 3 kịch bản (text, `VIS_LOG_LEVEL=error`,
JSON) và cả nhánh env sai.

## 3. Thay đổi

- **`crates/vis-core/src/log.rs`** (mới): `Level`, `parse_level`, `nguong`, `enabled`,
  `dung_json`, `text_line`, `json_line`; text `[level] msg k=v` (fields sắp khoá, value
  quote khi cần), JSON một dòng `{"level","msg","fields"}`; escape dùng chung
  `vis_core::json::esc`.
- **`dispatch/log.rs`**: đọc env mỗi lần gọi, lọc trước khi cần `IoHost`; thiếu host ⇒
  `VS0604`; lỗi ghi ⇒ `Err(Error)`; `with_fields` kiểm từng cặp `str -> str` và từ chối
  level `off`.
- **Wiring**: registry 5 hàng, `MODULES` 24, router, `stdid_tests` 285, `stdlib_ty` 285,
  `api_dong_bang` 3/3, `agent/API-STD.txt` regen 285/24.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` 4282/4282 @ `329e8f30`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 285; `stdlib_ty` 285; `api_dong_bang` 3/3.

## 5. Ghi chú

- `std.log` cần `EnvHost` + `IoHost`; WASI hiện chưa có `IoHost` ⇒ `VS0604` (giống
  `std.io.eprint`), không fallback im lặng.
- Không có timestamp/global state/cache env: đổi env giữa các lần gọi có hiệu lực ngay và
  không phá parity.
- `--strict-caps` giữ nguyên hành vi như `std.io.eprint` (không thêm cap mới).

## 6. Việc tiếp theo

- **Sóng 136 (`plan/std-json-patch`)**: `json.pointer` (RFC 6901) + `json.merge_patch`
  (RFC 7386), API-STD 287/24.
