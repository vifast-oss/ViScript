<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R201: Sóng 0.11-4 — Ngôn ngữ SSR (bỏ lang-detect.js), GitHub link theo ngôn ngữ, admin timezone chọn máy chủ

- **Round:** R201 (nối R200)
- **Mốc mã:** `cfccbbdee` (`[ST-1289]` ngôn ngữ SSR data-driven, GitHub link theo ngữ, admin timezone nâng cấp) + `bff11fa59` (sửa kỳ vọng test cũ `VS0502` trong `vis-host-wasm`; chỉ test)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1289` **DONE** (gồm hậu kiểm phát hành + test fix `bff11fa59`); backlog `ST-1287`/`ST-1288` `BLOCKED` sau `1.0.0`; `v0.11.0` **đã push + phát hành GitHub Release `Latest` 14 asset + deploy web `build-20261218133646`** (`VD-948`/`VD-949`).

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
- **Hậu kiểm phát hành (`VD-948`)**: browser QA local bằng `agent-browser` PASS (`browser-web-v011-20261218.log` sha256 `539b1622…`: redirect server, chuyển ngữ, guide tour chạy code, playground WASM, admin timezone trình duyệt/máy chủ/auto, 5 ngữ không lỗi console); 3-OS native full PASS — macOS `mps` (log sha256 `917d57db…`, 5459 nextest + `vis-host-wasm` 19+13 + WASI 30/30), Windows `psvn` (log sha256 `b9446cf4…`, workspace + `host_conformance` + `vis-targets`) trên `bff11fa59`; `cargo clippy --workspace --all-targets -- -D warnings` PASS; `bin/vis-targets --wasm` PASS (sem 390/390, suite 30/30, conformance 404×2); release staging `vis 0.11.0` PASS + smoke; `vis-vscode-check` OK; `bin/vis-vscode-pack` blocked thiếu `node_modules/vscode-languageclient`; `bin/vis-soak` 10/10 vòng OK exit 0 (846s); fuzz parser 300s (`40.155.849` ca, 0 vi phạm) + lex 60s (`6.428.672` ca, 25/25 kind, 0 hỏng); `test/web-sync-check.py`/`vis-docs-check`/`vis-state-check`/`report-check --all` PASS.

## 4. Phát hành, tag & ràng buộc

- Tag annotated local `v0.11.0` được dời sang commit cuối (commit `[ST-00]` chứa R201/VD-948) sau khi gate + vis-diff chạy trên đúng commit đó; theo yêu cầu chủ dự án (`VD-948`) phiên chính push `main` + `v0.11.0` bằng push thường (không `--force`); không đụng tag `v0.1.0..v0.10.0`.
- **Đã có bằng chứng 3-OS native full + soak 10 vòng + fuzz parser 300s/lex 60s cho `0.11.0`; chưa chạy soak 24h / fuzz 8h** nên không tuyên bố hoàn tất bộ cổng phát hành đầy đủ.
- **Phát hành & deploy (`VD-949`)**: GitHub Release [`v0.11.0`](https://github.com/vifast-oss/ViScript/releases/tag/v0.11.0) `Latest`, 14 asset (4 archive + 4 visup net-sig/khoá nhúng + VSIX `viscript-0.11.0.vsix` sha256 `688a7525…` đóng trên `mps` + `install.sh`/`install.ps1` + `channel-stable.json` + `.sig` Ed25519 + `SHA256SUMS` sha256 `4ba0d426…`); tải lại 14 asset verify `sha256sum -c` 13/13 PASS; E2E cài live Linux `install.sh` → `visup 0.11.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.11.0`, `visup verify 0.11.0` 3 tệp, chạy `release e2e ok` PASS. Web deploy `build-20261218133646` container healthy; live 5 ngữ 200, guide SSR 200 có `#vis-languages`/`.lang-switch`, redirect server `/en/`/`/ko/`, reference `0.11.0`/461, wasm `a7cf1cec…` HTTP 200 sha khớp local, `/healthz` `{"ok":true}`.

## 5. Tệp thay đổi chính

- Code/static: `web/server/i18n/languages.json`, `web/server/lib/{i18n,ssr,admin,util}.vis`, `web/server/main.vis`, `web/server/static/{nav,i18n,app,repl,admin/timezone}.js`, `web/server/static/**/*.html`, `web/server/static/templates/guide.html`, `bin/vis-web-build`, `test/web-sync-check.py`; xoá `web/server/static/lang-detect.js`.
- Sổ/tài liệu: `VD-947`, `ST-1289`, `R201`, `ACTIVE/STATE/ROADMAP/BOI-CANH-NHANH`, `CHANGELOG`, `docs/vi/nang-cap-0.10-len-0.11.md`, `web/server/README.md`.

## 6. Việc tiếp theo

1. Đã push `main` + tag annotated `v0.11.0` (`aa3862e40`) và phát hành GitHub Release `Latest` 14 asset + deploy web `build-20261218133646` (`VD-948`/`VD-949`); không retag tag đã công bố.
2. Theo `VD-950` (Agent 0): **không vội `1.0.0`**, tiếp tục `0.x` với bản kế tiếp **`v0.12.0`** — kế hoạch tại [`KE-HOACH-0.12.0.md`](../KE-HOACH-0.12.0.md) (`0.12-0` TOCTOU fsio + flake/NIT LSP; `0.12-1` `path(x)`; `0.12-2` hiệu năng có đo; `0.12-3` web toàn bộ docs + DX `fmt`/LSP; `0.12-4` phát hành).
3. Giữ bất biến công khai; mọi thay đổi ngữ nghĩa/API cần Agent 0 chat-only handoff. `ST-1287` chuyển sang `0.12-3`; `ST-1288` giữ backlog sau `0.12.0`; soak 24h/fuzz 8h dài để dành cho mốc `1.0.0` (3-OS native full + soak 10 vòng + fuzz ngắn đã có cho `0.11.0`).
