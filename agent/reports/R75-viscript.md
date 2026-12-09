<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R75 — Báo cáo ViScript (Sóng 141 · `std.ini`)

- **Round:** R75
- **HEAD:** `79e6ba83`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-455a..b` trên `plan/std-ini2` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 141 thêm **`std.ini`** (2 hàm): `ini.parse`/`ini.encode` cho cấu hình `[section]` +
`key=value` kiểu cũ, biểu diễn phẳng `section.key`. API-STD 294 → **296**, module 24 → **25**.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho parse/encode/round-trip.

## 3. Thay đổi

- **`crates/vis-core/src/ini.rs`** (mới): parse (comment `;`/`#`, section, value trần/`'…'`/
  `"…"` + escape, trùng khoá last-wins, lỗi kèm dòng) và encode (global trước, section/khoá
  sắp xếp, quote khi cần, NUL/khoá sai ⇒ `Err`).
- **`dispatch/ini.rs`**, registry 2 hàng, `MODULES` 25, router, counts 296,
  `api_dong_bang` 3/3, `agent/API-STD.txt` regen 296/25.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps` sau 1 lần flake hạ tầng; `psvn` 4297/4297 @ `79e6ba83`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 296; `stdlib_ty` 296; `api_dong_bang` 3/3.

## 5. Ghi chú

- Lần đầu `gate --fast` đỏ `vd260_semantics3::if_let_some_van_chay_hai_engine` vì **tệp tạm
  biến mất** (`/tmp/vis-vd260-…`), không phải lỗi ngôn ngữ; chạy lại PASS. Cùng nhóm flake
  hạ tầng với `vd270_test_slowest` ở S140 — ghi nhận, không nới ngưỡng.
- INI không có kiểu/null/lồng sâu; dùng TOML nếu cần cấu trúc. Section **được** chứa `.`
  (`[a.b]`), khoá thì không, nên `section.key` là phẳng không nhập nhằng.

## 6. Việc tiếp theo

- **Sóng 142 (`plan/vi-du-etl`)**: 2 ví dụ ETL SQLite + log analyzer (regex captures),
  mở rộng `test/vi-du-smoke.sh` lên 24 ca; không đổi API.
