<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R79 — Báo cáo ViScript (Sóng 145 · `str.parse_bool` + `str.to_fixed`)

- **Round:** R79
- **HEAD:** `382051f5`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-459a..b` trên `plan/std-str-parse` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 145 bổ sung 2 tiện ích `std.str`: `parse_bool` (chỉ đúng `true`/`false`) và `to_fixed`
(định dạng `f64` với `n` chữ số thập phân, `n ∈ 0..=17`). API-STD 300 → **302**, module 25
giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: 2 test (6 ca parse_bool + 7 ca to_fixed, gồm
`-0.0`, `NaN`, `inf`, `n` ngoài miền); vis-diff 100k lech=0.

## 3. Thay đổi

- **`stdlib/str/parse.rs`**: module `parsebool` + `tofixed` kèm unit test; `to_fixed` trả
  `Err` dữ liệu khi `n` ngoài `0..=17`, làm tròn nhị phân, giữ dấu `-0.0`.
- **dispatch/registry/router**: 2 nhánh; `Ty::OptBool`/`Ty::ResultStrErr` tái dùng.
- `agent/API-STD.txt` regen 302/25.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4307/4307** @ `382051f5`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 302; `stdlib_ty` 302; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **24/24 PASS**.

## 5. Ghi chú

- Clippy chặn hằng `3.14159` trong test (`approx_constant`); đổi sang `12.3456` — bài học:
  tránh literal gần `π`/`e` trong fixture số thực.
- `parse_bool` cố ý **không** nhận `1`/`0`/`yes`/`on` để không phụ thuộc locale.

## 6. Việc tiếp theo

- **Sóng 146 (`plan/std-semver`)**: module `std.semver` (`is_valid`, `compare` SemVer 2.0.0),
  API-STD 304/26.
