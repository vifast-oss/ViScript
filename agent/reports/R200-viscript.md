<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R200: Sóng 0.11-2 — Tài liệu web một nguồn, quy trình Agent 0/2, admin timezone và chốt Q1–Q4

- **Round:** R200 (nối R199)
- **Mốc mã:** `3e45408d3` (website render động từ `docs/<lang>/guide/`), `96d9b3d09` (tinh gọn quy trình Agent 0/2 + dọn tài liệu), `60b63f084` (`[ST-1286]` admin theo múi giờ trình duyệt)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1284`/`ST-1285`/`ST-1286` **DONE**; backlog `ST-1287`/`ST-1288` `BLOCKED` sau `1.0.0`; `v0.11.0` local (chưa push); `blocked: []` trong báo cáo này.

## 1. Bối cảnh & phạm vi

Tiếp nối `VD-942`/`VD-943`/`VD-944`: chủ dự án yêu cầu Markdown trong `docs/` là nguồn duy nhất cho GitHub + website, bỏ HTML nội dung tĩnh trùng lặp, tinh gọn quy trình còn **Agent 0 + Agent 2** (Agent 1 nghỉ), bàn giao chat-only một tệp, đánh giá `antigravity-planner` và bổ sung admin dashboard theo múi giờ trình duyệt. Bất biến giữ nguyên: `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo mới, `R8 ≤ 40`, không `vis migrate`.

## 2. Kết quả

- **`ST-1284` (`3e45408d3`)** — 3 guide web (`tour`, `getting-started`, `common-errors`) chuyển sang Markdown duy nhất `docs/<lang>/guide/*.md` (5 ngữ); server render động bằng `web/server/lib/{content,markdown,ssr}.vis` vào shell `web/server/static/templates/guide.html`, cache theo URL, fallback `vi`, viết lại liên kết docs → route web/GitHub; 15 HTML nội dung tĩnh đã xoá; manifest `web/server/i18n/languages.json`; build sinh `dist/languages.json` + `dist/i18n.json`; deploy chép `docs/` (`DOCS_DIR=/app/docs`); `test/web-sync-check.py` kiểm 15 Markdown + template + links + reference 461 hàm.
- **`ST-1285` (`96d9b3d09`)** — tinh gọn `AGENTS.md`, `agent/README.md`, `ACTIVE`/`STATE`/`ROADMAP`; thêm `agent/BOI-CANH-NHANH.md` + `agent/MAU-BAN-GIAO-A0.md`; archive 9 tài liệu lịch sử (bàn giao, ACTIVE/ROADMAP dài, web v0.5, kế hoạch v0.5, VS3, audit đường dẫn); ghi `VD-944`; cập nhật skill `agent0-handoff`/`antigravity-planner` (bỏ mặc định/fallback ngầm).
- **`ST-1286` (`60b63f084`)** — admin dashboard theo múi giờ trình duyệt (`VD-946`): `static/admin/timezone.js` đặt cookie `vis-tz` (phút lệch UTC); `/admin` và `stats.csv` dùng SQLite `strftime` trên cột `ts` UTC, hiển thị `UTC±HH:MM` và giờ lượt gần nhất theo múi giờ người xem, fallback `ADMIN_TZ_OFFSET`; `export.csv` giữ UTC.
- **`VD-945` (Agent 0 chốt 2026-12-18)** — Q1 A có điều kiện: `git ls-remote --tags origin 'refs/tags/v0.11.0'` rỗng, chủ dự án xác nhận chưa từng chia sẻ; dời tag annotated local `v0.11.0` sang commit cuối sau gate + vis-diff trên đúng commit cuối. Q2 A: bỏ vai Agent 0 của `antigravity-planner`; Agent 0 chỉ chat-only handoff, `agy` chỉ tham vấn khi gọi rõ và ghi model `hydrogen-*`. Q3 A: giữ 3 guide web; mở rộng docs sau `1.0.0` (`ST-1287`). Q4 A: giữ sổ lớn cho máy kiểm, chỉ đọc đuôi/tra ID; tách lịch sử + tooling sau `1.0.0` (`ST-1288`).

## 3. Bằng chứng cổng

- `vis test web/server/lib`: **14/14 PASS** (gồm `nhan_tz_va_mod_tz`, `tz_tu_cookie_va_gioi_han`, renderer/content/i18n/ssr).
- `vis check web/server/main.vis`: **PASS**.
- Server smoke: route `/guide/*` và bản dịch 5 ngữ trả 200, tour 23 bài, common-errors 9 embed, redirect ngôn ngữ; admin login + cookie `vis-tz=420` hiển thị `UTC+07:00`, `-240` hiển thị `UTC-04:00`, `330` cho `stats.csv` 200; `/admin/timezone.js` 200; `/admin` hiển thị `Hôm nay = 1` cho hit vừa ghi.
- `bin/vis-web-build --apply`: **PASS** (wasm `a7cf1cec…`, gzip-9 `2.013.263 B`, 5 ngữ × 108 khoá, 29 bài, node check + link nội bộ + i18n đa ngữ PASS; `node --check` gồm `admin/timezone.js`).
- `test/web-sync-check.py`, `vis-docs-check`, `vis-state-check`, `report-check --all`: **PASS**.
- `./vis-dev gate --fast`: **PASS**; `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** — chạy trên đúng commit cuối trước khi dời tag local `v0.11.0`; log/hash ghi ở báo cáo bàn giao cuối.

## 4. Phát hành, tag & ràng buộc

- Tag annotated local `v0.11.0` được dời sang commit cuối đợt tinh gọn (commit `[ST-00]` chứa báo cáo này) sau khi xác nhận điều kiện Q1; **chưa push remote** (push là bước riêng, chờ chủ dự án xem báo cáo cuối và đồng ý rõ ràng). Không retag `v0.1.0..v0.10.0`.
- **Chưa có bằng chứng 3-OS native / soak / fuzz dài cho `0.11.0`**; chỉ có cổng local + `vis-diff` 100k. Không tuyên bố đã hoàn tất bộ cổng phát hành đầy đủ.

## 5. Tệp gỡ tham chiếu mặc định agy/neon cho Agent 0

- `AGENTS.md`, `agent/KE-HOACH-PHAT-HANH-VA-TOI-UU.md`, `agent/MAU-BAN-GIAO-A0.md`, `agent/BOI-CANH-NHANH.md` (active docs).
- `~/.agents/skills/antigravity-planner/scripts/consult.sh` (bắt buộc `AGY_PLAN_MODEL`, không mặc định), `~/.agents/skills/antigravity-planner/SKILL.md` (chỉ tham vấn phụ, không phải Agent 0), `~/.agents/skills/agent0-handoff/SKILL.md` + `references/TEMPLATE.md` (chat-only handoff).
- Lịch sử trong `agent/archive/`, `agent/reports/R19x`, `VD-929` giữ nguyên theo quy ước bảo toàn lịch sử; `VD-945` là mốc thay thế có hiệu lực.

## 6. Việc tiếp theo

1. Chủ dự án xem báo cáo cuối (hash commit cuối, tag target, gate/vis-diff, ls-remote, danh sách tệp gỡ agy/neon); quyết định push riêng.
2. Giữ bất biến công khai tiến tới `1.0.0`; mọi thay đổi ngữ nghĩa/API cần Agent 0 chat-only handoff.
3. Chỉ mở `ST-1287`/`ST-1288` sau `1.0.0`; trước phát hành đầy đủ phải có bằng chứng 3-OS native/soak/fuzz dài.
