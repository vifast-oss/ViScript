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

## 3. Thành phần web trùng lặp đã bỏ

- Xoá pipeline Markdown runtime trùng lặp (`web/server/lib/markdown.vis`,
  `web/server/lib/content.vis`, `web/server/markdown-smoke.vis`) và 15 tệp
  `web/server/static/content/<lang>/guide/*.md`. Nội dung 5 ngữ đã nằm trực tiếp trong HTML tĩnh;
  SSR chỉ chèn code bài học, JSON-LD và chuỗi i18n.
- `test/web-sync-check.py` kiểm trực tiếp HTML tĩnh 5 ngữ (meta, thứ tự 23 bài, liên kết nội bộ,
  reference khớp 461 hàm `API-STD`).

## 4. Việc cần làm khi nâng cấp

1. Không cần sửa `vis.toml`, `vis.lock` hay mã nguồn `.vis`; chạy `vis check` / `vis test` như bình
   thường.
2. Cache bytecode tự vô hiệu do nhãn `PHIEN_BAN` mới; có thể chạy `vis cache --clear` nếu muốn giải
   phóng đĩa.
3. Cập nhật đường dẫn tài liệu nếu có bookmark: tài liệu Việt chuyển từ `docs/*.md` sang
   `docs/vi/*.md`; `docs/en/` trở lại là thư mục bản dịch lõi; `docs/README.md` là mục lục Việt.
4. Chẩn đoán compiler vẫn mặc định `vi`; chọn ngôn ngữ khác bằng `--lang en|ja|zh|ko`,
   `VIS_LANG=...` hoặc `[diagnostics] lang = "..."` trong `vis.toml`.

## 5. Bất biến tiếng tới `1.0.0`

`v0.11.0` giữ nguyên bề mặt công khai đã đóng băng ở `v0.9.0`: `API-STD 461/29`, `API-CODES 59`,
`VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, mã thoát CLI,
ngữ nghĩa `Option`/`Result`/lỗi dữ liệu của stdlib, Module v2.1 + ba mức tầm nhìn và bundle `.visb`
v2. Chi tiết hợp đồng tại [`COMPATIBILITY.md`](../COMPATIBILITY.md).
