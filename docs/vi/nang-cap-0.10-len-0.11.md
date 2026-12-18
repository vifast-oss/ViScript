<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.10` lên `0.11.0`

`v0.11.0` (2026-12-18) là bản dọn tài liệu và tối ưu kiến trúc web sau `v0.10.0`: **không thêm, không xoá,
không đổi chữ ký** hàm `std.*` (`API-STD = 461` hàm / **29 module**), giữ `API-CODES = 59`,
`VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`),
`size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài mới. **Không có `vis migrate`**;
chỉ nhãn cache bytecode đổi sang `0.11.0+v011-2026-12-18-0.11-docs-en-cleanup` (cache cũ tự vô hiệu).

## 1. Chiến lược ngôn ngữ: tiếng Việt là gốc, giữ đủ 5 ngữ

- **Tiếng Việt là ngôn ngữ gốc/chuẩn** (`README.md`, `docs/README.md`, `docs/vi/`), phù hợp đội ngũ,
  code, test và người dùng hiện tại.
- **Tiếng Anh** có bản dịch lõi tại `docs/en/` và `README.en.md`.
- **Tiếng Nhật, Trung, Hàn** vẫn được duy trì: `docs/ja/`, `docs/zh/`, `docs/ko/` và
  `README.ja.md`, `README.zh.md`, `README.ko.md`.
- `docs/` được cấu trúc lại: `docs/vi/` chứa toàn bộ hướng dẫn tiếng Việt; `docs/en/`, `docs/ja/`,
  `docs/zh/`, `docs/ko/` chứa bộ lõi 4 tài liệu; `docs/archive/` chứa hướng dẫn nâng cấp cũ, runbook
  phát hành cũ và tài liệu truyền thông; đặc tả chuẩn tắc (`SPEC.md`, `SPEC-lex.md`,
  `COMPATIBILITY.md`, `VISUP.md`, ADR) nằm ở gốc `docs/`.
- `CHEAT-SHEET-ViScript.md` và mục lục `docs/README.md` giữ tiếng Việt là chuẩn.

## 2. Website mặc định tiếng Việt, giữ 5 ngữ

- `/` tiếp tục phục vụ **tiếng Việt**; `/en/`, `/ja/`, `/zh/`, `/ko/` giữ các bản tiếng Anh, Nhật,
  Trung, Hàn.
- Thứ tự đoán ngôn ngữ giữ nguyên (cookie > IP > trình duyệt), mặc định cuối là `vi`; chỉ trang
  tiếng Việt gốc tự chuyển theo ngôn ngữ trình duyệt/IP, URL ngôn ngữ tường minh không bị chuyển.
- `web/server/deploy/vis-web-deploy.sh` kiểm wasm bằng HTTP 200 + magic nhị phân `0061736d`.
- Dashboard `/admin` và `stats.csv` dùng múi giờ trình duyệt qua cookie `vis-tz` + `vis-tz-name` (IANA; JS `static/admin/timezone.js` tự đặt theo trình duyệt); thiếu/sai cookie thì fallback `ADMIN_TZ_OFFSET` (giờ). `/admin?tz=server` chọn tay múi giờ máy chủ, `/admin?tz=auto` trở lại theo trình duyệt. Dữ liệu ngày/giờ địa phương tính từ cột `ts` UTC; `export.csv` vẫn giữ `ts` UTC.
- **Ngôn ngữ SSR, không phụ thuộc JS**: nav, language switcher, `hreflang`, `canonical`, meta, nội dung guide và header `Content-Language` đều do SSR/server sinh; manifest `i18n/languages.json` còn chứa `githubUrl`, `countries`, nhãn menu. Đã bỏ `static/lang-detect.js` (chuyển hướng ngôn ngữ chỉ ở server theo cookie/IP/`Accept-Language`); JS chỉ nâng cấp switcher thành `<select>` và giữ labels.
- **Nút GitHub theo ngôn ngữ**: `/` trỏ repo gốc; `/en/`, `/ja/`, `/zh/`, `/ko/` trỏ `README.en|ja|zh|ko.md` trên GitHub theo `githubUrl` trong manifest (cả trang tĩnh lẫn guide SSR).

## 3. Tài liệu web một nguồn: Markdown `docs/` render động

- Nội dung các trang guide (`tour`, `getting-started`, `common-errors`) nằm duy nhất ở
  `docs/<lang>/guide/*.md` — dùng chung cho GitHub và website. Server đọc Markdown lúc chạy
  (`web/server/lib/{content,markdown,ssr}.vis`), render vào shell chung
  `web/server/static/templates/guide.html` và cache trong bộ nhớ theo URL.
- 15 tệp HTML nội dung tĩnh (`web/server/static/**/guide/{tour,getting-started,common-errors}.html`)
  đã bị xoá. Chỉ còn HTML cho layout/app: trang chủ, `playground`, `mini-game` và `reference`
  (trang tham chiếu sinh từ API); các trang này vẫn được SSR chèn i18n/code/JSON-LD.
- Chỉ thị ví dụ dùng cú pháp thân thiện GitHub: `<!-- vis:example id="..." -->` và
  `<!-- vis:embed title="..." -->`. Thiếu bản dịch thì server fallback về `vi`.
- Language switcher và nav trên trang động do SSR sinh từ manifest; build nhúng `vis-languages`
  (manifest client) + `vis-i18n` vào HTML tĩnh; `vis-web-build` sinh `dist/languages-client.json`.
  JS không tạo nội dung ngôn ngữ có thể index; toàn bộ link/hreflang/label nằm trong HTML đầu tiên.
- Danh sách ngôn ngữ và nhãn điều hướng nằm trong manifest
  `web/server/i18n/languages.json`; thêm ngôn ngữ tài liệu chỉ cần thêm `docs/<lang>/`,
  `web/server/i18n/<lang>.json` và một mục manifest — không sửa renderer. Build sinh
  `dist/languages.json` + `dist/i18n.json`; deploy đồng bộ thêm `docs/` (`DOCS_DIR=/app/docs`).
- `test/web-sync-check.py` kiểm 15 tài liệu Markdown nguồn, manifest, thứ tự 23 bài tour, việc
  đã xoá HTML nội dung tĩnh, liên kết nội bộ + route động và reference khớp 461 hàm `API-STD`.

## 4. Việc cần làm khi nâng cấp

1. Không cần sửa `vis.toml`, `vis.lock` hay mã nguồn `.vis`; chạy `vis check` / `vis test` như bình
   thường.
2. Cache bytecode tự vô hiệu do nhãn `PHIEN_BAN` mới; có thể chạy `vis cache --clear` nếu muốn giải
   phóng đĩa.
3. Cập nhật đường dẫn tài liệu nếu có bookmark: tài liệu Việt chuyển từ `docs/*.md` sang
   `docs/vi/*.md`; riêng 3 trang guide web (`getting-started`, `tour`, `common-errors`) nằm tại
   `docs/<lang>/guide/`; `docs/en/` trở lại là thư mục bản dịch lõi; `docs/README.md` là mục lục Việt.
4. Chẩn đoán compiler vẫn mặc định `vi`; chọn ngôn ngữ khác bằng `--lang en|ja|zh|ko`,
   `VIS_LANG=...` hoặc `[diagnostics] lang = "..."` trong `vis.toml`.

## 5. Phạm vi kiểm chứng của `0.11.0`

- Các cổng đã chạy trên local: `./vis-dev gate --fast`, `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`),
  clippy workspace, `bin/vis-targets`, WASI smoke, `bin/vis-web-build --apply`, `web-sync-check`,
  `docs-check`, `state-check`, `report-check --all`.
- **Chưa có bằng chứng 3-OS native / soak / fuzz dài cho `0.11.0`.** Không tuyên bố đã hoàn tất bộ
  cổng phát hành đầy đủ (Pre-Freeze 3-OS/soak/fuzz) khi chưa chạy các kiểm đó. Push remote là bước
  riêng, cần chủ dự án đồng ý sau khi xem báo cáo cuối.

## 6. Bất biến tiếng tới `1.0.0`

`v0.11.0` giữ nguyên bề mặt công khai đã đóng băng ở `v0.9.0`: `API-STD 461/29`, `API-CODES 59`,
`VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, mã thoát CLI,
ngữ nghĩa `Option`/`Result`/lỗi dữ liệu của stdlib, Module v2.1 + ba mức tầm nhìn và bundle `.visb`
v2. Chi tiết hợp đồng tại [`COMPATIBILITY.md`](../COMPATIBILITY.md).
