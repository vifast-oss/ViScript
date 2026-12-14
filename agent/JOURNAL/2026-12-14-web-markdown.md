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

## Admin (bổ sung cuối ngày)

- Đặt `ADMIN_PASSWORD` mới trong `/opt/viscript-web/.env` (chmod 600; không ghi giá trị
  vào repo) và recreate container; đăng nhập live 303 -> `/admin` 200, cookie
  `HttpOnly; SameSite=Lax; Secure`, sai cookie 303.
- Vá `phan_tich_form` sang `url.parse_query`: mật khẩu có `!` (`%21`) trước đây luôn sai;
  thêm 2 test trong `web/server/lib/util.vis` (2/2 PASS).
- Vá `next` POST qua `next_an_toan` (chặn `//` và `\\`); logout hủy cookie; rate-limit
  6 lần/600 giây (lần 7 trả 429, đã thấy trên live).
- Admin/login có favicon SVG + PNG 192 + apple-touch-icon; CSV bọc RFC 4180 và chặn
  formula injection; live export 316 hàng.
- Deploy `build-20261214154553`; gate --fast PASS.
