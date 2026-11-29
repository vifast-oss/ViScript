<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-380d — nộp `R40-viscript.{md,json,.json.license}` — **620/620 hàng QUEUE phủ đủ**

Agent 2 (Builder) · **2026-11-29** · Sóng 69 / `VD-419` §3 / `VD-422` · lane **docs/report**,
disjoint với a/b/c · worktree `/home/ps/viswt/st380d`, nhánh `plan/st380d`, nền `main` lấy bằng
`git rev-parse --short HEAD` (**không gõ hash cứng vào docs** — `VD-419` §2.3). **Không** đụng repo
chính, **không** merge/push/tag, **không** sửa `QUEUE.md`/`DECISIONS.md`/`SO-NO.md`/
`ACTIVE.md`/`STATE.md`/`ROADMAP.md`, **không tự đóng nợ**.

## 1. Kết quả

| Kiểm | Kết quả |
|---|---|
| Phạm vi | **620/620 hàng `QUEUE.md`** (R39 = 386 + Sóng 60–68 → 616 + 4 hàng `ST-380a..d` → 620) |
| Nền / baseline | HEAD hiện hành của `main` (`git rev-parse`); gate **3974/3974** (`VD-422`) |
| Sổ | **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** — giữ nguyên |
| `check_report.py --all` | **PASS (38 báo cáo, 620 hàng QUEUE phủ đủ)** — 37 cũ + R40 |
| `./vis-dev rules` | `--- rules: OK` (R1..R10) |
| `git diff --check` | sạch, exit 0 |
| Đĩa | `/home/ps` **14 G** > ngưỡng dừng **5 G** |

## 2. Cách làm

- Đọc `R39-viscript.*` làm mẫu; sinh `R40-viscript.json` từ `git show HEAD:agent/QUEUE.md` theo đúng
  logic `test/report/gen_report_json.py` (11 khoá, status = chuẩn hoá raw, kèm trường `queue` khi
  lệch raw, `blocked[]` đúng `ST-309`). 4 hàng Sóng 69 giữ `READY` nguyên trạng tại nền — A0 chốt
  `DONE` riêng. `head` = SHA đầy đủ từ `git rev-parse HEAD`; docs không hardcode hash.
- `R40-viscript.md` ghi rõ: nền HEAD, baseline **3974/3974**, sổ **0/195/16/3/1**, bảng fix thật
  Sóng 60–69 (`VD-405`…`VD-422`), cổng định kỳ `VD-289`, luật `VD-419` (cấm VS3-HOLD lặp / rustdoc
  tay / HEAD-chase; ≥3/4 luồng mã thật) và 4 tiêu chí thoát `VD-289`.
- `.json.license` mang `SPDX-License-Identifier: MIT OR Apache-2.0` như các vòng trước.

## 3. Log & bàn giao

Log: `/home/ps/vislogs/st380d-check-report.log`, `/home/ps/vislogs/st380d-rules.log`,
`/home/ps/vislogs/st380d-diff-check.log`.

Commit `[ST-380d] report: R40-viscript` gồm 4 tệp (md, json, json.license, journal này).
**Không** merge/push/tag; `ST-309` giữ **BLOCKED**; R38/R39 giữ nguyên lịch sử; việc chốt
`ST-380d → DONE` và đóng Sóng 69 thuộc A0.
