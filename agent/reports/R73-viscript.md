<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R73 — Báo cáo ViScript (Sóng 139 · `regex.captures`/`captures_all`)

- **Round:** R73
- **HEAD:** `4d93ddbd`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-453a..b` trên `plan/std-regex-captures` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 139 bổ sung **nhóm bắt** cho `std.regex`: `regex.captures` (khớp đầu, `list[str?]`) và
`regex.captures_all` (mọi khớp, `list[list[str?]]`). Nhóm 0 = toàn khớp; nhóm không tham gia
⇒ `None`; không khớp ⇒ list rỗng; mẫu hỏng ⇒ `Err`. API-STD 289 → **291**, module 24 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho captures.

## 3. Thay đổi

- **`dispatch/regex.rs`**: helper `nhom` (0..n, `Some`/`None`), 2 nhánh; mẫu hỏng vào nhóm
  `Err` như các hàm khác.
- **Ty mới**: `ResultListOptStrErr`, `ResultListListOptStrErr` (render `sang_type`/`ten`/
  `api_dong_bang`; `kiem_sig` xếp kiểu trả).
- **Wiring**: registry 2 hàng, router, counts 291; `agent/API-STD.txt` regen 291/24.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` 4289/4289 @ `4d93ddbd`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 291; `stdlib_ty` 291; `api_dong_bang` 3/3.

## 5. Ghi chú

- `captures` không khớp trả `Ok([])` (không phải `None`) để kiểu trả không phải `Option` lồng.
- `regex-lite` không hỗ trợ lookaround/backreference; nhóm thường đủ dùng.

## 6. Việc tiếp theo

- **Sóng 140 (`plan/std-env-utils`)**: `env.get_or`/`env.require`/`env.parse` (.env), API-STD 294/24.
