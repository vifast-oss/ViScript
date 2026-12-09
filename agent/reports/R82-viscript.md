<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R82 — Báo cáo ViScript (Sóng 148 · ví dụ SemVer + báo cáo số)

- **Round:** R82
- **HEAD:** `a5eb73c9`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-462a..b` trên `plan/vi-du-version-math` — không đổi API, VBC1,
  `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 148 thêm 2 ví dụ end-to-end: `vi-du/version-gate.vis` (SemVer gate với prerelease/
build/chuỗi sai) và `vi-du/bao-cao-so.vis` (`group_by` + `frequency` + `gcd/lcm/is_prime` +
`to_fixed`). `test/vi-du-smoke.sh` mở rộng 24 → **36 ca** (2 engine × 18).

## 2. Kết quả A/B

Không đo hiệu năng. Smoke 36/36 PASS trên `ps` và `psvn` (interp ≡ VM).

## 3. Thay đổi

- **`vi-du/version-gate.vis`**: kiểm 5 phiên bản với mốc `1.4.0`, in đạt/cũ/không hợp lệ;
  chứng minh build bị bỏ qua; in `2/3` bằng `to_fixed`.
- **`vi-du/bao-cao-so.vis`**: `group_by` theo chỉ số, tổng theo nhóm, `frequency`, gcd/lcm,
  kiểm nguyên tố, `to_fixed`.
- **`test/vi-du-smoke.sh`**: +12 ca (2 engine × 6), tổng 36.
- **`README.md`**: liệt kê 2 ví dụ.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4322/4322** @ `a5eb73c9`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: lần đầu **flop hạ tầng** (linker `Bus error` khi `/tmp` tmpfs đầy 79%); dọn 3,1G cache `vs3-*` rồi chạy lại **PASS** (90 nhóm test).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- Smoke `test/vi-du-smoke.sh`: **36/36 PASS** (ps + psvn).

## 5. Ghi chú

- Ví dụ không thêm API/module; `API-STD` giữ 307/26 ở sóng này.
- `version-gate` cố ý trộn `1.10.0-rc.1` (đạt vì core 1.10 > 1.4) và `01.0.0` (sai cú pháp).

## 6. Việc tiếp theo

- **Sóng 149 (`plan/std-list-sort-desc`)**: `list.sort_desc`/`sort_by_desc` (ổn định),
  API-STD 309/26.
