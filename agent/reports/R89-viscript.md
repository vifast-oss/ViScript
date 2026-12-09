<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R89 — Báo cáo ViScript (Sóng 155 · ví dụ tổng hợp)

- **Round:** R89
- **HEAD:** `7171a951`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-469a..b` trên `plan/vi-du-tong-hop` — không đổi API, VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 155 thêm `vi-du/tong-hop.vis`: `list.reduce` tính tổng/ghép nhãn, `list.sort_desc` xếp
giảm dần, `map.invert` đảo mã vùng. Smoke 44 → **48 ca** (2 engine × 24).

## 2. Kết quả A/B

Không đo hiệu năng. Smoke 48/48 PASS trên `ps` và `psvn` (interp ≡ VM).

## 3. Thay đổi

- **`vi-du/tong-hop.vis`**: 4 dòng kết quả tất định (tổng 305, giảm dần, đảo mã, nhãn).
- **`test/vi-du-smoke.sh`**: +4 ca (2 engine × 2), tổng 48.
- **`README.md`**: liệt kê ví dụ mới.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn 4332/4332).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- Smoke `test/vi-du-smoke.sh`: **48/48 PASS** (ps + psvn).

## 5. Ghi chú

- Ví dụ không thêm API/module; `API-STD` giữ 315/26.
- `map.invert` trong ví dụ cho thấy chiều "mã → tên" sau khi đảo.

## 6. Việc tiếp theo

- **Sóng 156 (`plan/std-map-filter`)**: `map.filter` (lambda 2 tham số trả `bool`,
  `Ty::Fn2Bool`), API-STD 316/26.
