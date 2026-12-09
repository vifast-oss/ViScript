<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R87 — Báo cáo ViScript (Sóng 153 · `map.invert`)

- **Round:** R87
- **HEAD:** `8686e83b`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-467a..b` trên `plan/std-map-invert` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 153 thêm `map.invert` (giá trị → khoá): giá trị trùng ⇒ **khoá cuối thắng**, giữ vị trí
xuất hiện đầu; khoá/giá trị bất kỳ. API-STD 313 → **314**, module 26 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: trùng giá trị last-wins, map chuỗi, rỗng, khoá
`int`; vis-diff 100k lech=0.

## 3. Thay đổi

- **`dispatch/map.rs`**: nhánh đọc, quét tuyến tính với `eq` cấu trúc; `VisMap` giữ vị trí.
- Registry/router/counts 314; `agent/API-STD.txt` regen 314/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn 4331/4331).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 314; `stdlib_ty` 314; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **44/44 PASS**.

## 5. Ghi chú

- `map.invert` không đảm bảo đơn ánh: nhiều khoá cùng giá trị ⇒ chỉ còn **một** khoá (cuối)
  trong map kết quả — đã tài liệu hoá và test.
- Không dùng `VisMap` trực tiếp vì cần giữ đúng vị trí xuất hiện đầu của giá trị.

## 6. Việc tiếp theo

- **Sóng 154 (`plan/std-list-reduce`)**: `list.reduce` (fold trái, lambda 2 tham số,
  `Ty::Fn2`), API-STD 315/26.
