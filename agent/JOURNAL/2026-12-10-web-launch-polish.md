<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký web polish + bộ ảnh/bài đăng 0.3.0 (2026-12-10)

> **Cập nhật 2026-12-10 20:22**: v0.4.0 đã phát hành và web đã deploy lại
> (wasm `a383a919`, 20 bài/318 hàm). Xem `2026-12-10-web-mobile-040.md`; phần
> “bản web đang chạy 0.3.0” bên dưới chỉ đúng tại thời điểm viết.

## Phạm vi
- Làm mượt web 0.3.0 trước khi đăng giới thiệu: nút sao chép, mobile, SEO/OG, lazy WASM,
  ảnh quảng bá và bộ bài đăng Facebook/group.
- Không sửa phần nhập bàn phím (`plan/web-stdin-input`) của agent khác. Nhánh đó đã được
  merge vào `main` ở `8e3f8577`; bản web **đang chạy** vẫn là artifact 0.3.0 (19 bài/317 hàm)
  để khớp bài đăng, chờ 0.4.0 phát hành sẽ deploy lại từ tag.

## Commit trên `main`
- `ce22f7a1` sửa benchmark `json_roundtrip` (`json.encode` trả `Result`), self-test 11/11.
- `75e4e908` web: icon sao chép trong khối lệnh, lazy WASM, mobile, SEO/OG, ảnh quảng bá.
- `34e9bcb5` tài liệu: bộ bài đăng Facebook/group.
- `44e7db39` thêm ảnh cài đặt đa nền tảng + sidecar SPDX cho dist.
- `3f2e6669` thu nhỏ icon sao chép (30 px desktop / 35 px mobile, vùng chạm 43 px).
- `ba12936a` bỏ dòng SPDX/Copyright ở đầu mã mẫu khi hiển thị cho người học.
- `8e3f8577` merge nhánh nhập bàn phím của agent khác (không deploy lên web ở lượt này).

## Artifact web đang chạy
- Nguồn: `3f2e6669` + cùng thay đổi `stripLicenseHeader` của `ba12936a` (áp trên cây trước merge input).
- `web/dist` build bằng `bin/vis-web-build --apply`:
  - wasm `vis-wasm-run-2ce500e2.wasm` (sha256 `2ce500e2cd04c4748579fb20e5546cc61ecb2dd4470fe7c4a2f2e66ce169d403`),
  - gzip-9 `1.476.410 B` (< 2 MiB), 19 bài, `SHA256SUMS` tự verify.
- Deploy: `/opt/viscript-web` trên `jp`, các lượt `20261210185242`, `20261210185434`,
  `20261210185906`, cuối cùng `20261210190448` (bản 0.3.0 19 bài).
- Rollback lượt cuối:
  `ssh root@100.104.111.17 "cd /opt/viscript-web && mv dist dist.bad-20261210190448 && mv dist.bak-20261210190448 dist && docker compose up -d --build"`

## Thay đổi chính
- Nút sao chép mọi khối mã thành icon ở góc trên phải khung; desktop 30×30, mobile 35×35
  (vùng chạm 43×43), không còn nút chữ “Sao chép” dưới khối.
- Lazy khởi tạo WASM worker ở playground/REPL, prewarm khi chạm; hero dùng template nội tuyến
  (không fetch `examples.json`).
- Mobile: nav một hàng cuộn, danh sách bài thành chip ngang, editor lên gần màn hình đầu,
  hero facts 2×2; kiểm 393 px không tràn ngang.
- SEO/social: meta description, canonical, OG/Twitter, ảnh OG 1200×630, `robots.txt`,
  `sitemap.xml`; nginx `no-cache` cho HTML, gzip XML; `tra-cuu.html` `noindex`.
- Bỏ dòng SPDX/Copyright ở đầu mã mẫu khi hiển thị (Bài 1 chỉ còn `print(...)`).
- `bin/vis-web-build` sinh sidecar `.license` cho `.json`/`.txt` trong dist (luật R3).
- Ảnh: `web/brand/og-viscript.png`, `web/brand/fb-viscript-1080x1350.png`,
  `web/brand/fb-viscript-cai-dat-1080x1350.png` (bản 2× 2160×2700); bản sao ở `resources/brand/`.
- Bài đăng: `docs/launch/BAI-DANG-FACEBOOK.{md,txt}`, `BAI-DANG-GROUP.txt` (không URL),
  `COMMENT-DAU.txt`, `COMMENT-DAU-GROUP.txt`.

## Nghiệm thu
- `./vis-dev gate --fast`: PASS, `vi-du-smoke: 94/94 PASS` (cây `main` sau merge input).
- `./bin/vis-bench-compare --self-test`: PASS 11 case.
- Live `https://viscript.vifast.org`:
  - `/healthz` 200; `playground.json` trỏ wasm `2ce500e2`; ảnh OG/ảnh quảng bá 200.
  - Tour 19 widget, Bài 1 sạch SPDX, chạy ra `Xin chào, ViScript!`.
  - Playground `?lesson=xin-chao` chạy `exit: 0`; REPL `print(40 + 2)` ra `42`.
  - Mini-game chạy thật, ra “Chưa về đích, điểm 1 sau 4 bước.”.
  - Mobile 393 px và desktop 1440 px không tràn ngang; icon sao chép 35/30 px, bấm đổi `copied`.
