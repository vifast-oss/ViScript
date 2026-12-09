<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R83 — Báo cáo ViScript (Sóng 149 · `list.sort_desc`/`sort_by_desc`)

- **Round:** R83
- **HEAD:** `474683e8`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-463a..b` trên `plan/std-list-sort-desc` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 149 thêm 2 hàm sắp xếp **giảm dần ổn định**: `list.sort_desc` (theo `cmp_value`) và
`list.sort_by_desc` (khoá `int|str`, dùng chung lõi `sap_xep_theo_khoa(desc=true)`).
API-STD 307 → **309**, module 26 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: int/str/1 phần tử/rỗng, ổn định theo khoá
(`i=1` trước `i=2`), trap `NaN`; vis-diff 100k lech=0.

## 3. Thay đổi

- **`dispatch/list.rs`**: gộp `ListSort|ListSortDesc`, đảo hai vế `cmp_value`; thêm nhánh
  `ListSortByDesc` gọi lõi có sẵn với `desc=true`; thông điệp trap dùng `{name}`.
- Registry/router/counts 309; `agent/API-STD.txt` regen 309/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4324/4324** @ `474683e8`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 309; `stdlib_ty` 309; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **36/36 PASS**.

## 5. Ghi chú

- Giảm dần bằng cách đảo comparator (không `reverse`) nên **giữ ổn định** cho phần tử bằng
  nhau; đây là lý do không dùng `sort().reverse()`.
- `sort_by_desc` tái dùng đúng lõi shell `sort_by(desc=true)` — không có hai hiện thực.

## 6. Việc tiếp theo

- **Sóng 150 (`plan/std-fs-json`)**: `fs.read_json`/`fs.write_json` (JSON compact, strict),
  API-STD 311/26.
