# 2026-12-14 — Web 5 ngữ: markdown runtime, bỏ `vi-du/`, deploy live

## Đã xong

- Markdown runtime: `web/server/lib/markdown.vis`, `lib/content.vis`; SSR thay `<main>` từ
  `web/content/<lang>/guide/<slug>.md`, fallback HTML khi thiếu tệp.
- 15 trang tài liệu 5 ngữ đọc markdown: tour, getting-started/bat-dau-nhanh,
  common-errors/loi-thuong-gap. `reference`/`tra-cuu` và `mini-game` giữ HTML vì bộ lọc
  `data-*` và canvas WASM.
- Chuyển 77 tệp `vi-du/` sang `web/content/examples/`; runner `test/examples-smoke.sh`
  (256/256 PASS), gate gọi đúng tên mới.
- Sửa `csv-join.vis`: `return 0` sau nhánh thành công; `csv-join-smoke.sh` kiểm đúng
  mã thoát 0/1/2, 22/22 PASS trên interp và VM.
- Dọn ghi chú `vi-du/...` trong web content, examples JSON và index 5 ngữ.

## Cổng và deploy

- `./vis-dev gate --fast`: PASS.
- `vis-web-build --apply`: PASS, wasm gzip 1.679.633 B.
- Deploy `web/server/deploy/vis-web-deploy.sh --apply`: build `build-20261214152133`,
  container healthy, rollback ghi ở output deploy.
- Live: 24 URL 5 ngữ 200; tour 20 embed SSR, common-errors 9, getting-started 2; footer
  "Tra cứu & Thư viện chuẩn" đã bỏ; i18n 108 khóa × 5; 91 link nội bộ 0 gãy; 109 link
  ngoài đều `target="_blank" rel="noopener"`; mini-game trả "Kết quả WASM thật"; manifest
  `application/manifest+json`; release v0.5.0 tải được, **không** tạo tag `v0.5.1`.

## Chưa làm

- Chuyển `reference`/`mini-game` sang markdown chỉ khi có directive có kiểm soát cho
  `data-*`/canvas; hiện giữ HTML là chủ ý.
- Chưa tag/release mới; chờ xác nhận của chủ dự án.
