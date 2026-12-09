<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R71 — Báo cáo ViScript (Sóng 137 · `csv.parse_with`/`csv.encode_with`)

- **Round:** R71
- **HEAD:** `4b29cd6f`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-451a..b` trên `plan/std-csv-delim` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 137 mở rộng `std.csv` với **delimiter tuỳ chỉnh** (TSV/`;`): `csv.parse_with(s, delim)`
và `csv.encode_with(rows, delim)`; `csv.parse`/`csv.encode` giữ nguyên dấu phẩy. Delimiter
phải đúng một ký tự (không `"`/CR/LF/NUL), sai ⇒ `Err(Error)` dữ liệu. API-STD 287 → **289**,
module 24 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho TSV/`;` + lỗi delimiter.

## 3. Thay đổi

- **`dispatch/csv.rs`**: `parse_with`/`encode_with` nhận `char`; `parse`/`encode` gọi với `,`;
  helper `ky_tu` (validate delimiter) và `hang` (chuẩn hoá `list[list[str]]`).
- **Wiring**: registry 2 hàng, router, `stdid_tests` 289, `stdlib_ty` 289, `api_dong_bang` 3/3,
  `agent/API-STD.txt` regen 289/24.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` 4287/4287 @ `4b29cd6f`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 289; `stdlib_ty` 289; `api_dong_bang` 3/3.

## 5. Ghi chú

- `encode_with` trả `Result[str, Error]` (khác `encode` trả `str`) vì delimiter có thể sai;
  đây là API mới, không phá tương thích.
- `parse_with("a,b", ";")` coi cả dòng là **một** field (đúng nghĩa delimiter khác).

## 6. Việc tiếp theo

- **Sóng 138 (`plan/vi-du-moi`)**: 3 ví dụ `vi-du/` (args+log, TOML+merge_patch, TSV) +
  `test/vi-du-smoke.sh` 16/16 trên cả hai engine; không đổi API.
