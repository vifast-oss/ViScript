<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-381c — Rà 4 tiêu chí thoát `VD-289` (VD-424 §3 / VD-419 §4)

- **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st381c`, nhánh `plan/st381c`.
- **Nền & HEAD**: nền `main` `166e55b8` theo brief; HEAD thực lấy bằng `git rev-parse HEAD` =
  `2b79b257fe98c7a9a8d3a8154afa9e9a2df50521` (đã gồm 4 merge Sóng 69 + `[ST-00] VD-423`).
  **KHÔNG** gõ hash cứng, **KHÔNG** đuổi HEAD (`VD-419 §2.3`).
- **Phạm vi**: chỉ tệp journal này. **0 dòng** `crates/`, `bin/`, `test/`. Không merge, không push,
  không tag, **không tự mở `ST-309`**.
- **Căn cứ**: `VD-419 §4` (định nghĩa 4 tiêu chí thoát), `VD-424 §3` (giao rà soát), `VD-422`
  (chốt Sóng 68), `VD-423` (chốt Sóng 69), `VD-307` (3-OS lịch sử), `SO-NO.md §8`.

## 1. Bảng 4 tiêu chí

| # | Tiêu chí | Trạng thái | Bằng chứng / trích dẫn |
|---|---|---|---|
| 1 | `SO-NO.md §8` giữ **`0 mở`** | **ĐẠT** | `SO-NO.md §8`: tổng **215** = **0 mở** / **195 đóng** / **16 VS3** / **3 không làm** / **1 điều hướng** (`#141`). Có từ VD-403 (`#31`/`#150` đóng) và giữ nguyên qua VD-422/423. |
| 2 | **≥2 sóng liên tiếp đạt ≥3/4 luồng mã thật** (`VD-419 §2.4`) | **ĐẠT** | **Sóng 68** `VD-422`: 3/4 — (a) automation `cargo doc -D warnings` vào `bin/vis-dev` (negative-control bắt link hỏng), (b) VM `CallBuiltin` pre-resolved dispatch (gate 3974, +1 test, diff `lech=0`), (c) worker-reuse HOLD **có measurement thật** (5,39×/6,77×, không phải VS3-HOLD), (d) `SPEC.md §12` đồng bộ. **Sóng 69** `VD-423`: **4/4** — (a) `int()`/`float()`, (b) pattern `Shape.Circle(r)`, (c) LSP completion sau `.`, (d) `R40` report; 3 FIX thật, baseline 3974 → 3989. |
| 3 | **Gate / clippy / rustdoc sạch trên 3 OS** | **CHƯA ĐỦ** (mới 1/3 trên mã hiện hành) | **`ps` (Linux)**: gate fresh `/home/ps/vislogs/final-s69/gate-fresh.log` — `--- fmt: OK`, `--- clippy: OK`, `--- rustdoc: OK`, **3989 passed / 4 skipped**, `GATE_RC=0`. Sóng 68 cùng sạch (`final-s68/gate-fresh.log`, 3974, `--- rustdoc: OK`). **`psvn` (Windows) / `mps` (macOS)**: chỉ có bằng chứng **lịch sử VD-307** — Windows `vis-gate-windows --full` PASS @ `0dc9207a`, macOS `vis-gate-macos --full` PASS @ `12cf227c` (cùng mã nguồn, khác docs-only). Đó **không phải `H_code` hiện hành** của Sóng 68/69. Theo brief, **không tự chạy lại** khi không có máy; `ST-381b` đang làm 1 chu kỳ đa nền nhưng **chưa có journal/log kết quả** (mới có log dò `ssh` `st381b-{psvn,mps}-check-*.log`, không phải bằng chung gate). |
| 4 | **Bench không hồi quy** | **CHƯA ĐỦ** (không có hồi quy xác nhận, nhưng thiếu A/B sạch) | Sóng 68 / `ST-379b`: vi mô đúng điểm nóng `CallBuiltin` — `std.str.upper` 200k **74 → 64 ms (−13,5 %)**, `str(42)` **49 → 46 ms (−6,1 %)**; nhưng `bin/vis-bench` 5 mẫu chính thức **lẫn nhiễu tải** (`opt-bench` 44→38, `mapbench` 42→**+5**, `listbench` 16→**+3**, `writebench` 3→3) ⇒ journal kết luận **"không khẳng định cải thiện"**, cũng **không ghi nhận hồi quy có kiểm soát**. `vis-diff 100k lech=0`. `ST-379c` worker reuse HOLD (5,39×/6,77× > mục tiêu 1,8×) là **gap hiệu năng đã biết**, không phải hồi quy do sửa. **`ST-381a`** (bench A/B toàn diện `bin/vis-bench` release so nền trước Sóng 68) **chưa có journal/log** ⇒ chưa có số sạch để chốt tiêu chí này. |

## 2. Kết luận đề xuất gửi A0

**CHƯA ĐỦ 4/4** — mới đạt trọn vẹn **2/4** (tiêu chí 1 và 2). Tiêu chí 3 và 4 chỉ có bằng chứng
một phần, nằm ở các luồng khác của Sóng 70 đang chạy song song.

- Giữ nguyên **`ST-309` = `BLOCKED`**, **không tag** `v0.6.0` / `v1.0.0-rc1`, **không** tuyên bố thoát
  `VD-289` ở thời điểm này.
- Chờ **(`ST-381a`** nộp bench A/B sạch + **`ST-381b`** nộp log 1 chu kỳ `ps`/`psvn`/`mps` + WASI
  trên **cùng `H_code`)**, rồi **`ST-381d`** lập hồ sơ Go/No-Go trình A0/người dùng chốt.
- Khi đó đối chiếu lại đủ 4 điều kiện `VD-419 §4` (trong đó điều (4) là Sóng 70 Pre-Freeze 3-OS +
  WASI xanh trên cùng `H_code`) mới đủ cơ sở đề xuất mở lại `ST-309`.
- **Lưu ý về diễn giải**: `VD-419 §4` điều (2) yêu cầu Sóng 68 + 69 `DONE` với `vis-diff 100k
  lech=0`, rustdoc trong `bin/vis-dev`, `SPEC.md §12` đồng bộ — đã có (`VD-422/423`); điều (3) `R40`
  PASS `check_report.py --all` — đã có (**38 báo cáo / 620 hàng**, xác minh lại ở mục 3). Các điều
  này **đạt**; điểm nghẽn còn lại nằm ở điều (4) / tiêu chí 3-OS và bench.

## 3. Cổng đã chạy (lát docs-only)

| Lệnh | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` | **OK** (`--- rules: OK`, rc 0) | `/home/ps/vislogs/st381c-rules.log` |
| `python3 test/report/check_report.py --all` | **PASS (38 báo cáo, 620 hàng QUEUE phủ đủ)**, rc 0 | `/home/ps/vislogs/st381c-check-report.log` |
| `git diff --check` | **OK** (rc 0, không có whitespace error; working tree chỉ có 1 tệp journal mới) | `/home/ps/vislogs/st381c-git-diff-check.log` |

Không chạy soak/fuzz/3× full gate (`VD-289` chế độ phát triển kiến trúc), không tự khởi động lại
máy `psvn`/`mps`. Disk tại thời điểm rà: **17 G trống** (> ngưỡng dừng 5 G).

## 4. Bất biến

- 0 tệp `crates/`, `bin/`, `test/` bị đổi; 0 merge/push; 0 tag.
- KHÔNG tự chuyển `ST-309` khỏi `BLOCKED`; chỉ đề xuất A0.
- Mọi hash dẫn trong tệp là hash **lịch sử** được trích từ nguồn sự thật (`VD-307`, `VD-422`,
  `VD-423`) hoặc lấy từ `git rev-parse` thật; không đuổi hash HEAD theo `VD-419 §2.3`.
