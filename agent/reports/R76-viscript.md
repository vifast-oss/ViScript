<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R76 — Báo cáo ViScript (Sóng 142 · ví dụ ETL SQLite + log analyzer)

- **Round:** R76
- **HEAD:** `66d08730`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-456a..b` trên `plan/vi-du-etl` — không đổi API, VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 142 thêm 2 ví dụ end-to-end dùng API dữ liệu mới: `vi-du/etl-sqlite.vis` (CSV → SQLite
in-memory → GROUP BY) và `vi-du/log-analyzer.vis` (`regex.captures` + `map` đếm level/status).
`test/vi-du-smoke.sh` mở rộng 16 → **24 ca** (2 engine × 12).

## 2. Kết quả A/B

Không đo hiệu năng. Smoke 24/24 PASS trên `ps` và `psvn` (interp ≡ VM).

## 3. Thay đổi

- **`vi-du/etl-sqlite.vis`**: CSV nhúng → `sqlite.open(":memory:")` → `CREATE`/`INSERT` tham
  số hoá (`SqlValue.Integer/Text`) → `SELECT ... GROUP BY` → `match SqlValue.*`; in tổng theo
  khu vực, đóng handle và in dòng kết thúc.
- **`vi-du/log-analyzer.vis`**: `regex.captures` bóc level/status/ms; `map[str,int]` +
  `map.get_or`; đếm lỗi ≥ 500; tổng ms.
- **`test/vi-du-smoke.sh`**: +8 ca (2 engine × 4), tổng 24; kiểm stdout/mã thoát.
- **`README.md`**: liệt kê 2 ví dụ mới.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps @ `09b786aa`; psvn **4297/4297** @ `66d08730`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- Smoke `test/vi-du-smoke.sh`: **24/24 PASS** (ps + psvn).

## 5. Ghi chú

- Lần chạy `gate --fast` đầu tiên trên `ps` bị nhiễu do phiên chính chuyển nhánh song song
  (rustdoc đọc trạng thái đang sửa); cổng được chạy lại sạch tại HEAD tích hợp `09b786aa`.
  Bài học: không sửa cây làm việc khi cổng đang chạy.
- Ví dụ không thêm API/module; `API-STD` giữ 296/25 ở sóng này.

## 6. Việc tiếp theo

- **Sóng 143 (`plan/std-proc-with`)**: `proc.run_with` (cwd + env), API-STD 297/25.
