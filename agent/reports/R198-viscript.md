<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R198: Sóng 0.11-0 — Tài liệu ưu tiên tiếng Anh, tối ưu kiến trúc web, phát hành `v0.11.0`

- **Round:** R198 (nối R197)
- **Mốc mã:** `07d749fa` (`[ST-1274]` web English-first + bỏ pipeline Markdown trùng lặp + bump 0.11.0); `[ST-00]` `b4d3c078` tài liệu ưu tiên tiếng Anh + đồng bộ phát hành
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1274`..`ST-1279` **DONE**; `v0.11.0` phát hành local (tag annotated `v0.11.0`); `blocked: []`.

## 1. Bối cảnh & phạm vi

Theo yêu cầu chủ dự án (vai trò A0 + A2), mở sóng `0.11-0` theo `VD-940`: dọn dẹp tài liệu, tổ chức
lại tài liệu đa ngôn ngữ theo hướng ưu tiên tiếng Anh, tối ưu kiến trúc web và loại bỏ thành phần
dư thừa để tạo bản phát hành `0.11.0`. Không thay đổi bề mặt công khai: `API-STD = 461/29`,
`API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 4`,
`Value 32B`, 0 `unsafe`, 0 dep Cargo mới, không `vis migrate`. Chẩn đoán compiler vẫn mặc định
`vi` để tương thích `0.x`; English-first áp cho tài liệu công khai, README, website và bản dịch.

## 2. Kết quả

- **`ST-1276` (`[ST-00]` `b4d3c078`)** — `README.md` gốc chuyển thành English, bản Việt là
  `README.vi.md`, bỏ `README.en.md` trùng lặp; `docs/README.md` thành mục lục English; bộ lõi tiếng
  Anh (`getting-started`, `cli`, `tour`, `stdlib-overview`) lên thẳng `docs/`; bản dịch vào
  `docs/vi/`, `docs/ja/`, `docs/zh/`, `docs/ko/`; bỏ `docs/en/`; thêm `docs/vi/tour.md`, viết lại
  toàn bộ liên kết; cập nhật `docs-check`, `state-check`, `readme-examples`, fixtures `doc-examples`
  (48 khối, 11 fixture mới cho tour/stdlib overview).
- **`ST-1274` (`07d749fa`)** — website English-first: `/` English, `/vi/` tiếng Việt, `/ja/`,
  `/zh/`, `/ko/` giữ nguyên, `/en/...` chuyển 301 về gốc; cập nhật canonical/hreflang/og:url/
  sitemap/nav/lang-detect (mặc định cuối `en`), `tools/lang-detect.vis` (9/9), server
  `i18n.vis`/`util.vis`/`tracking.vis`/`ssr.vis`/`main.vis`; chỉ trang mặc định tự chuyển ngôn ngữ
  theo IP/trình duyệt; deploy check wasm kiểm magic nhị phân `0061736d` + HTTP 200.
- **`ST-1275` (`07d749fa`)** — bỏ pipeline Markdown runtime trùng lặp: xoá `lib/markdown.vis`,
  `lib/content.vis`, `markdown-smoke.vis` và 15 tệp `static/content/<lang>/guide/*.md` (388 dòng
  server + 15 tệp nội dung trùng); `ssr.vis` chỉ còn chèn code bài học + JSON-LD + i18n;
  `test/web-sync-check.py` kiểm trực tiếp HTML tĩnh 5 ngữ (meta, thứ tự 23 bài, liên kết nội bộ,
  reference khớp 461 hàm `API-STD`).
- **`ST-1277` (`07d749fa`)** — bump workspace/wasm/VS Code/web `0.11.0`; `PHIEN_BAN =
  0.11.0+v011-2026-12-18-0.11-docs-en-cleanup`; khoá cache mới
  `37b605fd8bcb3a2436c56018cde5d1ca32e9892221a5d010e9d20cca3441c509` (giữ `assert_ne` khoá 0.9/0.10);
  cập nhật `st289_version`/`version_workspace`.
- **`ST-1278` (`[ST-00]` `b4d3c078`)** — đồng bộ `CHANGELOG.md` `v0.11.0`, `docs/COMPATIBILITY.md`
  §1/§4.4, `docs/SPEC.md`, `docs/VISUP.md`, README/docs/web 5 ngữ, VS Code README; thêm
  `docs/nang-cap-0.10-len-0.11.md`.
- **`ST-1279`** — Pre-Freeze local + phát hành `v0.11.0` (bằng chứng dưới §3), tag annotated local
  `v0.11.0`; không retag `v0.1.0..v0.10.0`.

## 3. Bằng chứng cổng

- `./bin/vis-docs-check`: **PASS** (1336 liên kết / 173 tệp).
- `python3 test/web-sync-check.py`: **PASS** (HTML/meta/23 bài/liên kết/reference 461 hàm 5 ngữ).
- `python3 test/doc-examples/doc_examples.py`: **PASS** (48 khối fixture khớp; `BLOCK_COUNT = 48`).
- `python3 test/readme-examples.py`: **PASS** 55/55 khối README (5 ngữ) + CHEAT-SHEET.
- `bash test/fixtures/run_fixtures.sh`: **PASS** 71/71.
- `./vis test --no-strict-caps web/server/lib`: **PASS** 11/11.
- `./vis check web/server/main.vis`: **PASS**.
- `./bin/vis-web-build --apply`: **PASS** (`wasm a7cf1cec…`, gzip-9 2.013.263 B ≤ 2 MiB,
  i18n 5 ngữ × 108 khoá, 29 bài, link nội bộ đạt, `node --check` đạt).
- `./vis-dev gate --fast`: **PASS** (`EXIT=0`, `/home/ps/vislogs/gate-v011.log`, sha256
  `2e319fa6c0a8be07859ee11bb2d012e0cd882882e9bd3a0f294f3248809b683f`; doc-examples 48 khối,
  readme-examples 55/55, L0 test OK, examples-smoke OK, web-lessons 145/145).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (100000 chương trình, 94611 chạy, 80,4s;
  `/home/ps/vislogs/visdiff-v011.log`, sha256 `0baf14aaa066c304258414bf283cd46d4bb56cf1c8626a38d783e15c811835f7`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`EXIT=0`,
  `/home/ps/vislogs/clippy-v011.log`, sha256 `afe1f5ae45c47c7f6c5fe61eab26073aee958ccac5f19bf05e3f9269cc2dcbb1`).
- `bin/vis-targets`: **PASS** (`EXIT=0`, `/home/ps/vislogs/targets-v011.log`, sha256
  `3d0379364aa6b0e8632ba9f5e568f8d083b97f0588a19e487e997cf6b0dfb91a`).
- WASI: `bin/vis-wasm-suite --build --runtime node` **30/30** (`EXIT=0`,
  `/home/ps/vislogs/wasi-suite-v011.log`, sha256 `d6e359bd82a813966b3c143c1552ca0060347eb646d38e773e67c1d524f0b9bf`);
  `bin/vis-wasm-sem --runtime node` **390/390, coverage 100%** (`EXIT=0`,
  `/home/ps/vislogs/wasi-sem-v011.log`, sha256 `3df4ce362cae5e755afe2e0f60b98bebc71bbfdf718ba49462b3c4086a4812a9`).
- `bin/vis-web-build --apply` lại sau cổng: **PASS** (`EXIT=0`,
  `/home/ps/vislogs/web-build-v011.log`, sha256 `1807ff49491f358479bd6a81a35a18f32890f993c3dad672e767bffd30804e46`).
- Hạn chế trung thực: không chạy 3-OS native/soak/fuzz dài trong phiên này (chế độ phát triển kiến
  trúc `VD-289`), nên chưa đủ điều kiện phát hành công khai/push theo quy trình; tag `v0.11.0` là
  tag annotated local và không push remote.

## 4. Phát hành, tag & kiểm chứng

- Tag annotated local `v0.11.0` trên commit chốt phát hành; giữ lịch sử `v0.10.0` và các tag cũ,
  không retag. `vis --version` = `vis 0.11.0`; `visup --version` = `visup 0.11.0`.
- `web/dist` build lại đúng bố cục mới: `/` English, `/vi/` tiếng Việt, `/ja/`, `/zh/`, `/ko/`.
- Không push remote trong phiên này (chờ chủ dự án/đẩy theo quy trình `AGENTS.md` §3); không tuyên
  bố tạo GitHub Release/asset nếu không thực hiện.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`API-STD = 461/29`, `API-CODES = 59`, R8 `37/40`, max `src/` 883 dòng (`vis-up/src/self_cmd.rs`),
`1677` hàng QUEUE (cuối `ST-1279` DONE), `VD-01..VD-941` (930 mục), tag local `v0.11.0`.
Báo cáo `R198-viscript.{md,json}` + license, journal `2026-12-18-v0.11.0-release.md`.

## 6. Còn lại & bước kế

- Tiếp tục dịch dần các hướng dẫn dài tiếng Việt trong `docs/` sang tiếng Anh khi có nguồn biên
  dịch/soát; giữ bản dịch `vi/ja/zh/ko` đồng bộ.
- Các nợ cũ ngoài phạm vi 0.11.0 vẫn mở: MEDIUM TOCTOU symlink đọc fsio (ghi nợ từ `v0.10.0`),
  NIT top-level HIR LSP, VSIX pack/verify cần `vscode-languageclient` node_modules.
- Đích kế tiếp: `1.0.0` khi có kế hoạch/duyệt A0 tiếp theo; giữ nguyên hợp đồng công khai đã đóng băng.

> **Cập nhật sau đó (`VD-942`/`VD-943`, `R199`)**: chủ dự án chốt chiến lược **tiếng Việt-first, giữ đủ 5 ngữ**; bản phát hành cuối `v0.11.0` được triển khai lại với `docs/vi|en|ja|zh|ko` + `docs/archive`, website `/` tiếng Việt; tag local `v0.11.0` được dời sang commit cuối của `R199` (chưa push). Báo cáo này giữ làm mốc lịch sử Sóng 0.11-0.
