<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R166: Phát hành `v0.5.1` (web 5 ngữ, URL sạch, admin)

- **Round:** R166 (nối R165)
- **HEAD nền:** `c48c9904` (`[ST-839]` fixture `CARGO=true`; tag annotated `v0.5.1`)
- **Ngày:** 2026-12-14
- **Trạng thái:** `v0.5.1` DONE, GitHub Release **Latest**, 13 asset, smoke 3 máy PASS; `VD-874`

## 1. Chuẩn bị phát hành

- Bump `0.5.0 -> 0.5.1` cho workspace, `vis-host-wasm`, `editors/vscode/package.json`;
  cập nhật `Cargo.lock` + lock wasm.
- Nhãn cache `0.5.1+v051-2026-12-14-web-admin-cleanurls` (ghim `6928b3b6…`); cache
  `0.5.0` tự vô hiệu; VBC1/ABI/API không đổi.
- Đồng bộ `CHANGELOG` (mục `0.5.1`), 5 README + CHEAT-SHEET, `docs/COMPATIBILITY`,
  `docs/SPEC`, docs hiện hành 5 ngữ, web 5 ngữ (link tải/tag `v0.5.1`), editor README.
- Sửa thanh ngôn ngữ README bằng HTML trong khối `<p>` để GitHub render đúng; xác
  minh trực tiếp trên trang GitHub.

## 2. Nội dung bản vá

- Markdown runtime 15 trang guide 5 ngữ; i18n JSON 108 khóa/ngữ; bỏ footer tra cứu
  ở guide, mini-game giữ link playground.
- Gom HTML/CSS/JS + brand/vendor/guide + 4 ngữ + content/examples vào
  `web/server/static`; slug VI tiếng Anh (`getting-started`, `common-errors`,
  `reference`); URL sạch, server `301` cho `.html`/`/index.html`/slug cũ, `/en` -> `/en/`.
- Admin: favicon, percent-decode form (mật khẩu có `!`), chặn open-redirect `next`,
  CSV RFC 4180 + chống formula injection, rate-limit 6/600 giây; live
  `build-20261214160401` đã kiểm 200.

## 3. Cổng tại HEAD đóng băng

- `./vis-dev gate --fast`: PASS (`c48c9904`).
- `bin/vis-gate-macos --full`: PASS (`c48c9904`, nextest 4885 ca + wasm suite).
- `bin/vis-gate-windows --full`: PASS (`c48c9904`, clippy/test/host-conformance/targets).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: lệch 0.
- `./bin/vis-targets --wasm`: 390/390 PASS.
- `cargo clippy -p vis-up --features net-sig --all-targets -- -D warnings`: PASS.
- `./bin/vis-web-build --apply`: PASS, 5 ngữ × 108 khóa, wasm gzip trong ngân sách.
- **Lỗi portability phát hiện và sửa** (`ST-839`): fixture `run_fixtures.sh` hardcode
  `/bin/true`, không có trên macOS; đổi sang `CARGO=true` để cổng macOS chạy được.

## 4. Build 4 host + VSIX

| Host | Archive | `vis --version` | `visup --version` |
|---|---|---|---|
| Linux x64 | `vis-0.5.1-x86_64-unknown-linux-gnu.tar.gz` | `vis 0.5.1` | `visup 0.5.1` |
| macOS arm64 | `vis-0.5.1-aarch64-apple-darwin.tar.gz` | `vis 0.5.1` | `visup 0.5.1` |
| macOS x64 (cross) | `vis-0.5.1-x86_64-apple-darwin.tar.gz` | `vis 0.5.1` | `visup 0.5.1` |
| Windows x64 | `vis-0.5.1-x86_64-pc-windows-msvc.zip` | `vis 0.5.1` | `visup 0.5.1` |

- VSIX `viscript-0.5.1.vsix` (mps, `--verify`).
- Channel `stable` version `0.5.1`, date `2026-12-14`, đủ 4 target.

## 5. Tag + Release

- Tag annotated `v0.5.1` tại `c48c9904`; peel remote khớp `c48c9904`.
- GitHub Release Latest, 13 asset (4 archive + 4 visup + VSIX + 2 installer +
  channel + SHA256SUMS), `sha256sum -c` 12/12 trong `SHA256SUMS`.
- Hậu kiểm: `releases/latest` = `v0.5.1`, `draft=false`, `prerelease=false`, `assets=13`.

## 6. Smoke sống

- **Linux**: installer Latest + `visup update/default stable`; `vis 0.5.1`; interp
  `print(1)=1`, VM `print(2)=2`; `visup 0.5.1`.
- **macOS arm64 + Rosetta x86_64**: hai nhà riêng; update/default qua HTTPS thật;
  version + interp/VM đúng; tải lại 13 asset, `shasum -a 256 -c` 12/12.
- **Windows x64**: installer Latest + update/default; `vis 0.5.1`; interp/VM đúng;
  tải lại 13 asset qua HTTPS, hash 12/12.
- `update stable` qua HTTPS ở cả 3 máy là bằng chứng `net-sig` thật.

## 7. Tồn đọng

- Không có blocker phát hành. Bước tiếp theo: **Pha 3 hiệu năng `ST-842..846`** theo
  [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md).
- `docs/phat-hanh-v0.5.0.md` giữ làm runbook lịch sử; `v0.5.0` không bị rewrite/xoá.
