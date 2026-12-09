<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R81 — Báo cáo ViScript (Sóng 147 · `math.gcd/lcm/is_prime`)

- **Round:** R81
- **HEAD:** `3f8b0c2b`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-461a..b` trên `plan/std-math-int` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 147 thêm 3 hàm số học nguyên: `math.gcd`, `math.lcm` (qua `unsigned_abs` + `u128`,
tràn ⇒ trap `VS0501`) và `math.is_prime` (Miller–Rabin **tất định** 12 cơ số, đúng mọi
`u64`). API-STD 304 → **307**, module 26 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. 5 unit core (gcd dấu/0, lcm tràn, Mersenne 2^61-1, 3 hợp số giả nguyên
tố mạnh) + 2 test CLI parity interp ≡ VM; vis-diff 100k lech=0.

## 3. Thay đổi

- **`vis-core/src/mathint.rs`** (mới): `gcd_u64`, `gcd`, `lcm`, `pow_mod`, `is_prime` + test.
- **`dispatch/math.rs`**: 3 nhánh; lỗi miền/tràn ⇒ trap `VS0501`.
- Registry/router/counts 307; `agent/API-STD.txt` regen 307/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4322/4322** @ `3f8b0c2b`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 307; `stdlib_ty` 307; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **24/24 PASS**.

## 5. Ghi chú

- Clippy 1.100 bắt `n % p == 0`; đổi sang `is_multiple_of` — bài học áp dụng cho mọi vòng.
- `is_prime` không xác suất: 12 cơ số đầu đủ cho toàn miền `u64` (đã kiểm bằng hợp số giả
  nguyên tố mạnh đã biết).

## 6. Việc tiếp theo

- **Sóng 148 (`plan/vi-du-version-math`)**: 2 ví dụ `version-gate.vis` + `bao-cao-so.vis`,
  smoke 24 → 32 ca; không đổi API.
