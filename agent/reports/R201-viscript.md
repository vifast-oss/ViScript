<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R201: Sóng 0.11-4 — Ngôn ngữ SSR (bỏ lang-detect.js), GitHub link theo ngôn ngữ, admin timezone chọn máy chủ

- **Round:** R201 (nối R200)
- **Mốc mã:** `cfccbbdee` (`[ST-1289]` ngôn ngữ SSR data-driven, GitHub link theo ngữ, admin timezone nâng cấp)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1289` **DONE**; backlog `ST-1287`/`ST-1288` `BLOCKED` sau `1.0.0`; `v0.11.0` local (chưa push).

## 1. Bối cảnh & phạm vi

Theo yêu cầu chủ dự án nâng cấp các phần hợp lý, giữ SEO tốt và giảm phụ thuộc JS: chuyển toàn bộ phần ngôn ngữ có thể index (nav, language switcher, hreflang, meta, `Content-Language`, GitHub URL theo ngôn ngữ) sang SSR/server; dữ liệu ngôn ngữ lấy từ một manifest `web/server/i18n/languages.json`; bổ sung tên múi giờ IANA + nút chọn múi giờ máy chủ/trình duyệt cho admin. Bất biến giữ nguyên: `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dep Cargo mới, `R8 ≤ 40`, không `vis migrate`.

## 2. Kết quả

- **Manifest ngôn ngữ mở rộng**: `web/server/i18n/languages.json` thêm `githubUrl`, `countries`, `menuOpen`, `menuClose`, `langBanner`, `langBannerClose`; `vis-web-build` kiểm trường bắt buộc, sinh `dist/languages.json` + `dist/languages-client.json` + `dist/i18n.json`, nhúng `vis-languages`/`vis-i18n` vào HTML tĩnh.
- **SSR ngôn ngữ**: `lib/i18n.vis` nạp manifest client; `lib/ssr.vis` chèn manifest i18n/languages cho trang động; mọi trang trả `Content-Language`; guide SSR đã có nav/language switcher/hreflang/canonical/nội dung; trang tĩnh có `.lang-switch` + hreflang SSR đầy đủ. `i18n.js`/`nav.js` đọc manifest (không hardcode 5 ngôn ngữ); `nav.js` chỉ nâng cấp switcher SSR thành `<select>`, không tự sinh link ngôn ngữ.
- **Bỏ JS chuyển hướng ngôn ngữ**: xoá `web/server/static/lang-detect.js` và mọi thẻ `<script>` nạp nó; chuyển hướng ngôn ngữ chỉ ở server (`vis-lang` cookie > IP `CF-IPCountry`/`X-Country-Code` > `Accept-Language` > `vi`). `tools/lang-detect.vis` giữ làm tài liệu quy tắc + test.
- **GitHub link theo ngôn ngữ**: `/` giữ repo gốc; `/en/`, `/ja/`, `/zh/`, `/ko/` trỏ `README.en|ja|zh|ko.md` theo `githubUrl` manifest, áp dụng cả trang tĩnh lẫn guide SSR (`%%GITHUB_URL%%`).
- **Admin timezone**: `admin/timezone.js` ghi `vis-tz` + `vis-tz-name` (IANA); server kiểm/lọc tên; `/admin` hiển thị `UTC±HH:MM · tên (trình duyệt)` hoặc `(máy chủ)`; `/admin?tz=server` đặt chế độ máy chủ, `/admin?tz=auto` quay lại trình duyệt; `stats.csv` dùng cùng múi giờ; `export.csv` giữ UTC.
- **Kiểm thử**: `test/web-sync-check.py` kiểm manifest fields, `githubUrl` tồn tại, nút GitHub từng ngữ, `%%LANG_SWITCH%%`/`%%GITHUB_URL%%`, mọi trang tĩnh có `.lang-switch` SSR, không còn `lang-detect.js`/hardcode 5 ngôn ngữ; `vis test web/server/lib` 14/14 (gồm test tz cookie/tên); `vis-web-build --apply` PASS.

## 3. Bằng chứng cổng

- `vis test web/server/lib`: **14/14 PASS**; `vis check web/server/main.vis`: **PASS**; `vis-web-build --apply`: **PASS** (5 ngữ × 108 khóa, manifest client 5 ngữ, node check + link nội bộ + i18n PASS).
- Server smoke: redirect `/` theo `Accept-Language: en` → `/en/`, `CF-IPCountry: KR` → `/ko/`; `/en/guide/tour` có `Content-Language: en`, `vis-languages`, `vis-i18n`, `.lang-switch`, GitHub `README.en.md`, không còn `lang-detect.js`; `/en/playground` tương tự; admin cookie `vis-tz=420; vis-tz-name=Asia%2FHo_Chi_Minh` hiển thị đúng, `?tz=server`/`?tz=auto` đặt/xóa cookie đúng.
- `test/web-sync-check.py`, `vis-docs-check`, `vis-state-check`, `report-check --all`: **PASS**.
- `./vis-dev gate --fast`: **PASS**; `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** — chạy trên đúng commit cuối trước khi dời tag local `v0.11.0` (log/hash trong báo cáo bàn giao cuối).

## 4. Phát hành, tag & ràng buộc

- Tag annotated local `v0.11.0` được dời lại sang commit cuối đợt nâng cấp (commit `[ST-00]` chứa R201/VD-947) sau khi gate + vis-diff chạy trên đúng commit đó; **chưa push remote**; không đụng tag `v0.1.0..v0.10.0`.
- **Chưa có bằng chứng 3-OS native / soak / fuzz dài cho `0.11.0`**; chỉ có cổng local + `vis-diff 100k`; không tuyên bố đã hoàn tất bộ cổng phát hành đầy đủ.

## 5. Tệp thay đổi chính

- Code/static: `web/server/i18n/languages.json`, `web/server/lib/{i18n,ssr,admin,util}.vis`, `web/server/main.vis`, `web/server/static/{nav,i18n,app,repl,admin/timezone}.js`, `web/server/static/**/*.html`, `web/server/static/templates/guide.html`, `bin/vis-web-build`, `test/web-sync-check.py`; xoá `web/server/static/lang-detect.js`.
- Sổ/tài liệu: `VD-947`, `ST-1289`, `R201`, `ACTIVE/STATE/ROADMAP/BOI-CANH-NHANH`, `CHANGELOG`, `docs/vi/nang-cap-0.10-len-0.11.md`, `web/server/README.md`.

## 6. Việc tiếp theo

1. Chủ dự án xem báo cáo cuối (hash commit cuối, tag target, gate/vis-diff, ls-remote); quyết định push riêng.
2. Giữ bất biến công khai tới `1.0.0`; mọi thay đổi ngữ nghĩa/API cần Agent 0 chat-only handoff.
3. `ST-1287`/`ST-1288` chỉ mở sau `1.0.0`; trước phát hành đầy đủ phải có 3-OS native/soak/fuzz dài.
