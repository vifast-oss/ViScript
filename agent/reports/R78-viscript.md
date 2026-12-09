<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R78 — Báo cáo ViScript (Sóng 144 · `list.frequency`/`group_by`/`partition`)

- **Round:** R78
- **HEAD:** `2488255c`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-458a..b` trên `plan/std-list-analytics` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 144 thêm 3 hàm thống kê nhóm cho `std.list`: `frequency` (đếm theo `==` cấu trúc),
`group_by(xs, fn(T)->str)` (gom nhóm giữ thứ tự), `partition(xs, fn(T)->bool)` (chia
`[đúng, sai]`). API-STD 297 → **300**, module 25 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: 8 ca thành công (kể cả rỗng/không khớp/toàn
khớp) + 2 ca trap `VS0501` (khoá `int`, hàm lọc trả `int`); vis-diff 100k lech=0.

## 3. Thay đổi

- **`dispatch/list.rs`**: 3 nhánh dùng `host.call_1`; giữ thứ tự xuất hiện đầu; `group_by`
  gọi `f` đúng một lần/phần tử, khoá phải `str`; `partition` đòi `bool`.
- **`Ty::FnStr`/`Ty::FnBool`**: tyck bỏ qua kiểu trả của lambda (như `FnKhoa`), runtime kiểm;
  `api_dong_bang` render `fn(T) -> str` / `fn(T) -> bool`.
- Registry/router/counts 300; `agent/API-STD.txt` regen 300/25.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4301/4301** @ `2488255c`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 300; `stdlib_ty` 300; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **24/24 PASS**.

## 5. Ghi chú

- `frequency` với `NaN`: mỗi `NaN` là entry riêng (đúng hợp đồng `VisMap` Q1 `VD-291`).
- `group_by` **không** tự ép khoá `int` sang `str`; báo `VS0501` kèm giá trị thật để tránh
  nhóm sai âm thầm.

## 6. Việc tiếp theo

- **Sóng 145 (`plan/std-str-parse`)**: `str.parse_bool` + `str.to_fixed`, API-STD 302/25.
