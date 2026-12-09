<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R72 — Báo cáo ViScript (Sóng 138 · ví dụ `vi-du/`)

- **Round:** R72
- **HEAD:** `47abddfb`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-452a..b` trên `plan/vi-du-moi` — không đổi API, VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 138 thêm **3 ví dụ chạy được** cho các API mới và một smoke script 2 engine:

- `vi-du/args-log.vis` — `args.parse`/`args.help` + `log.*` + `env.get`;
- `vi-du/toml-config.vis` — `toml.decode` + `json.merge_patch` (RFC 7386) + `json.encode_pretty`;
- `vi-du/tsv-report.vis` — `csv.parse_with("\t")` + `csv.encode_with("\t")`;
- `test/vi-du-smoke.sh` — 16 ca (2 engine × 8) kiểm stdout/stderr/mã thoát.

## 2. Kết quả A/B

Không đo hiệu năng (không đổi mã). Smoke **16/16 PASS** trên `ps` và `psvn`.

## 3. Thay đổi

- 3 tệp `.vis` mới trong `vi-du/`, 1 script smoke `test/vi-du-smoke.sh`.
- README §Ví dụ liệt kê thêm 3 tệp.
- Không thêm `docs/COOKBOOK.md`: cổng `doc-examples` khoá `BLOCK_COUNT = 31`; thêm tệp docs
  có fence `vis` sẽ đổi số khối (cần Agent 0 duyệt ngưỡng).

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** (`ps` + `psvn` @ `47abddfb`, 4287/4287).
- `test/vi-du-smoke.sh`: **16/16 PASS** trên cả hai engine, cả `ps` và `psvn`.
- Các cổng nặng (`clippy`, workspace test, vis-diff, WASI, bench) giữ kết quả S137 vì
  sóng này **không đổi mã** (chỉ thêm `.vis` + shell + README).

## 5. Ghi chú

- `main -> int` không ánh xạ mã thoát (VD-444); smoke chỉ kỳ vọng exit `0` và kiểm nội dung.
- `log` ghi stderr nên smoke kiểm riêng stdout/stderr.

## 6. Việc tiếp theo

- **Sóng 139 (`plan/std-regex-captures`)**: `regex.captures`/`captures_all` (nhóm bắt,
  unmatched `None`), API-STD 291/24.
