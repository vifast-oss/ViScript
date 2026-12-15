<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R183: `ST-882` — Phát hành `v0.7.0` (đóng gói 3-OS + VSIX, 13 asset `visup-channel2`, tag annotated + GitHub Release Latest, smoke 3 máy, web 5 ngữ)

- **Round:** R183 (nối R182)
- **HEAD nghiệm thu / `FROZEN_SHA`:** `568efd4b6a8b7beeab78b504e958b834a2c1dfa1` (`[ST-00]` chốt ST-881/R182); mã `H_code`: `311a18e93f04796c69b0e8a6d3eab42d09b8250c`; commit chốt R183/VD-912 kế sau.
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-882` **DONE**; tag annotated `v0.7.0` (peel `568efd4b`) + GitHub Release **Latest** 13 asset; 3-OS gates, soak/fuzz, chữ ký Ed25519, smoke 3 máy và web deploy **PASS**. `v0.6.0` thôi Latest (không retag/xoá lịch sử).

## 1. Chuẩn bị & cổng tại `FROZEN_SHA` `568efd4b`

- **Nền:** `ST-881` DONE (`R182`/`VD-911`, code `311a18e9` gồm `625b9918` + docs `e3a859fc`): bump `0.6.0→0.7.0`, `PHIEN_BAN = 0.7.0+v070-2026-12-15-pubpkg-modulev2-ecosystemv2`, `COMPATIBILITY`/`CHANGELOG`, tài liệu/web 5 ngữ, rà soát Module v2.1, vá cổng 3-OS/WASI và vá `bin/vis-soak` trap dọn TMPDIR read-only.
- **`FROZEN_SHA`:** commit `[ST-00]` `568efd4b6a8b7beeab78b504e958b834a2c1dfa1`, cây sạch; dùng chung cho build 3-OS, VSIX, Web; tag `v0.7.0` trỏ đúng commit này.
- **Cổng 3-OS tại `H_code` `311a18e9`:** `ps` `./vis-dev gate --fast` PASS (`/tmp/opencode/gate881-h.log`); `mps` `bin/vis-gate-macos --full` PASS (`4992 tests run: 4992 passed, 3 skipped`; WASI suite 30/30; examples 268/268; doc-python 334 khối OK; `/tmp/opencode/gate-macos-full-881h.out`); `psvn` `bin/vis-gate-windows --full` PASS (`4935 passed/0 failed/4 ignored`; host_conformance PASS; vis-targets phủ 100% 24 crate; core PASS=49 EXPECTED_RED=0 FAIL=0; sqlite PASS=48 EXPECTED_RED=1 FAIL=0; `/tmp/opencode/gate-windows-full-881h.out`).
- **Soak/fuzz:** `bin/vis-soak` **10/10 vòng OK, exit 0** (`723s`: gate `--fast`×3 + `vis-diff 100k`×3 + host-suite×2 + cache-khong-che×2; `/tmp/opencode/soak881-clean.log`); fuzz parser 300s seed `20261215` (27.104.680 ca, 612.637.873 token, 0 vi phạm) + lần 60s mặc định 0 vi phạm. Ghi trung thực: thời lượng thực tế ngắn hơn lý thuyết 24h/8h như R182.
- **`step3-extra.sh` tại `FROZEN_SHA` (`STEP3_RC=0`):** `cargo clippy --workspace --all-targets -- -D warnings` PASS + `cargo clippy -p vis-up --features net-sig --all-targets -- -D warnings` PASS; `vis-docs-check` OK (`975 liên kết / 166 tệp`); `vis-state-check` OK; `VIS_DIFF_N=100000 ./bin/vis-diff` **lech=0** (`DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=80.7 toc_do=1240/s seed=3523158054`; dài 2000 seed `20261115` lech=0); `vis-targets --wasm` PASS (`sem 390/390`, `suite 30`, `conformance 404×2`, `core PASS=49`, `sqlite PASS=47 EXPECTED_RED=2 FAIL=0`); `vis-vscode-check` OK (`viscript v0.7.0`); `vis-release --dry-run` PASS (`/home/ps/vislogs/release-v0.7.0/step3-extra.log`).
- **Ed25519/chữ ký:** `cargo test -p vis-pkg --features pkg-sig --test sig_it` **7/7 PASS**; `cargo test -p vis-up --features net-sig --test visup_it` **50/50 PASS**; `bin/vis-release-assets --self-test` PASS (13 asset, `visup-channel2`, 4 host).

## 2. Build 4 host + VSIX + 13 asset + chữ ký

| Host / gói | Tệp phát hành | Dung lượng | SHA-256 | Phiên bản in ra |
|---|---|---:|---|---|
| Linux x64 | `vis-0.7.0-x86_64-unknown-linux-gnu.tar.gz` | 8.110.192 | `9cd951d42fae30303460b8d68f6919be2c1bb97a65897d486481a19fec21ae8d` | `vis 0.7.0` / `visup 0.7.0 (+net-sig)` |
| macOS arm64 | `vis-0.7.0-aarch64-apple-darwin.tar.gz` | 7.228.922 | `e16adb7545a554d5fa88cfc89b8fc336435c6ee9911da6910ae850856cf1951e` | `vis 0.7.0` / `visup 0.7.0 (+net-sig)` |
| macOS x64 (cross) | `vis-0.7.0-x86_64-apple-darwin.tar.gz` | 7.798.717 | `7fd33fd8fc12bd4fc18abb4445e3a2c3f5ed671c19c7d394fa6b1048f44c7bf5` | `vis 0.7.0` / `visup 0.7.0 (+net-sig)` |
| Windows x64 | `vis-0.7.0-x86_64-pc-windows-msvc.zip` | 7.813.140 | `f5143c1c236221ce8d52efcea7fca93923a3faea0d52616cb2b224c5ff88864c` | `vis 0.7.0` / `visup 0.7.0 (+net-sig)` |
| VS Code | `viscript-0.7.0.vsix` | 479.794 | `6a5e057b46893a941b23a1c51c8906d4a0304683281d22bc1008ff343f932a69` | `--verify` OK |

- Build bằng `bin/vis-release --with-visup` trên `ps` (Linux), `mps` (macOS arm64 + cross x64 + VSIX `--verify`), `psvn` (Windows); log `/home/ps/vislogs/release-v0.7.0/build-{linux,macos,windows}.log`; cả 4 host `vis-release: PASS (SHA256SUMS verified)`, `visup` `+net-sig`, archive tái lập và stage đúng `FROZEN_SHA`.
- `bin/vis-release-assets --stage ... --vsix ... --out assets --force --url-base https://github.com/vifast-oss/ViScript/releases/download/v0.7.0` sinh đủ **13 asset** (4 archive + 4 visup + VSIX + `install.sh` + `install.ps1` + `channel-stable.json` + `SHA256SUMS`); `sha256sum -c SHA256SUMS` **12/12 OK**; `channel-stable.json` đúng `visup-channel2`, `version=0.7.0`, `date=2026-12-15`, đủ 4 target và sha256 vis/visup khớp file (`CHANNEL2_SHA_OK`); `visup` shas: arm64 `599b3b34…`, x64 apple `e7a77603…`, windows `8018ee9d…`, linux `ad3eec89…`.

## 3. Tag annotated + GitHub Release Latest

- Tag annotated `v0.7.0` tại `FROZEN_SHA` (tag object `efff10349977bb6e0cd5a77857ea004902df276d`, peel `568efd4b6a8b7beeab78b504e958b834a2c1dfa1`); `git push origin v0.7.0`; `git ls-remote` remote khớp tag và peel.
- `gh release create v0.7.0 --latest -F notes.md` + tải 13 asset → GitHub Release **Latest** (`gh api repos/vifast-oss/ViScript/releases/latest`: `tag_name=v0.7.0`, `draft=false`, `prerelease=false`, `assets=13`).
- Hậu kiểm tải lại từ GitHub: `gh release download v0.7.0 -D ...` đủ 13 tệp; `sha256sum -c SHA256SUMS` **12/12 OK**; `channel-stable.json` trong asset phát hành đúng 4 target; ghi chú Release `notes.md` nêu rõ breaking 0-legacy.

## 4. Smoke thật 3 máy

- **Linux x64 (`ps`, `smoke-linux.sh`):** **PASS** (`SMOKE_LINUX_RC=0`, `/home/ps/vislogs/release-v0.7.0/smoke-linux.log`): cài từ `releases/latest/download/install.sh`; `visup 0.7.0 (+net-sig)` + `doctor` (`VIS_HOME`, `net_sig:true`, toolchain) + `update stable`/`default stable`; `vis 0.7.0`; `pkg keygen` Ed25519 → `publish --sign-key` → `add --registry-key` (Sparse Index) + `add --path` + `add github:alice/urlkit@v0.2.0`; `vis run` → `path-ok/url-ok/7`; `vis test` TAP `ok 1 - smoke_test` (`pub(pkg)` cùng gói + `pub use` công khai); `vis bench`; khoá cổng entry ra `VS0301`; `vis bundle` 12 tệp + `bundle --verify` + chạy `.visb` ngoại tuyến với `VIS_HOME` sạch ra đúng 3 dòng; auto-sync sparse `42` + lock; tải lại 13 asset `SHA256SUMS` 12/12 + `channel-stable` 4 target.
- **macOS arm64 + Rosetta x86_64 (`mps`, `smoke-macos.sh` qua `bin/vis-remote` để lấy mã thoát thật):** **PASS** (`SMOKE_MACOS_RC=0`, `/home/ps/vislogs/release-v0.7.0/smoke-macos.log`): `ARM64 SMOKE PASS` + `ROSETTA SMOKE PASS` + `=== MACOS SMOKE PASS ===`; cả hai kiến trúc chạy trọn chuỗi (cài Latest, doctor/update/default, gói path/url/sparse, run/test/bench/VS0301, bundle 12 tệp + offline, auto-sync `42`). `VERIFY_ASSETS=0` trên mac vì token `gh` trên `mps` hết hạn; việc tải lại 13 asset được kiểm ở Linux + Windows và bản tải trực tiếp trên `ps`; installer mac vẫn tải artifact từ Release Latest.
- **Windows x64 (`psvn`, `smoke-windows.ps1` qua `bin/vis-remote`):** **PASS** (`SMOKE_WINDOWS_RC=0`, `/home/ps/vislogs/release-v0.7.0/smoke-windows.out`): `WINDOWS SMOKE PASS: vis 0.7.0` + `WINDOWS ASSETS 13/13 OK (SHA256 12/12, channel-stable visup-channel2 4 target)`; chuỗi cài Latest, doctor/update/default, keygen/publish/add, path/url/sparse, run/test/bench, VS0301, bundle/offline, auto-sync đều xanh.
- **Minh bạch lỗi kịch bản smoke (ngoài repo, không phải lỗi artifact/sản phẩm):** lần chạy đầu đỏ do 3 lỗi script smoke trong `/home/ps/vislogs/release-v0.7.0/`: `smoke-body.sh` gọi shim `vis` với `VIS_HOME` sạch (shim cần toolchain trong `VIS_HOME`) → chuyển sang gọi trực tiếp binary toolchain cho test offline/auto-sync; `smoke-windows.ps1` truyền đường dẫn tương đối cho `[System.IO.File]::WriteAllText` (lệch CWD PowerShell/.NET) → chuẩn hoá đường dẫn tuyệt đối; `smoke-body.sh`/`bin` dọn thư mục store read-only bằng `rm -rf` dưới `set -e` → thêm `xoa_tmp` (`chmod -R u+w` trước khi xoá); `ssh mps@mps` trả mã 0 kể cả khi lệnh xa lỗi → dùng `bin/vis-remote` đọc mã thoát thật. Đã sửa 3 script (không sửa repo/tag/asset phát hành) và chạy lại cả 3 máy sạch; ngoài ra log installer có một dòng HTTP 404 manifest kênh ngay lúc Release vừa tạo (CDN trễ), sau đó cài online `0.7.0` và `visup update stable` đều thành công.

## 5. Web 5 ngữ (`bin/vis-web-build --apply` + deploy)

- `bin/vis-web-build --apply` tại `FROZEN_SHA` **PASS** (`WEB_BUILD_RC=0`, `/home/ps/vislogs/release-v0.7.0/web-build.log`): wasm sha256 `d74405d1078fc7badef8a4f9bf1a920d82f879287aa8e24223e8c9533f61db51`, thô `6.252.204 B`, gzip-9 `1.856.481 B` (đóng gói `1.856.480 B` ≤ ngân sách `2.097.152 B`); `examples.json` 29 bài; i18n 5 ngôn ngữ × 108 khóa; `node --check` mọi JS, kiểm link nội bộ, kiểm đa ngôn ngữ `dist` và `sha256sum -c SHA256SUMS` đều PASS; `web/dist` có 10 tệp nhắc `v0.7.0` (5 trang chủ + 5 reference), 0 cú pháp cũ `use std.`/`std.x.y`.
- Deploy `VIS_BIN=/home/ps/ViScript/target/release/vis web/server/deploy/vis-web-deploy.sh --apply` **PASS** (`WEB_DEPLOY_RC=0`, `/home/ps/vislogs/release-v0.7.0/web-deploy.log`): build `build-20261215185757`, container `healthy`; live kiểm 200: `/`, `/en/`, `/ja/`, `/zh/`, `/ko/` đều chứa `v0.7.0` + `457`; 5 trang `/guide/reference` đều 200 chứa `457` + `0.7.0`; `/healthz` 200 `{"ok":true}`; wasm live `/assets/vis-wasm-run-d74405d1.wasm` 200 đúng `6.252.204 B`; `/admin` 303.

## 6. Bất biến, sổ & bước kế

- **Bất biến:** 0 `unsafe`, 0 dependency Cargo ngoài mới, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 457/29`, `API-CODES = 59`, `R8 = 37/40`, R1-mềm **0 mục**, max `src/` 995 dòng (`crates/vis-types/src/tyck/expr/goi.rs`), `QUEUE = 1421`; không hồi quy benchmark > 2% (không chạm VM/runtime đợt phát hành).
- **Sổ & tài liệu:** `VD-912`, `agent/reports/R183-viscript.{md,json,json.license}`, cập nhật `QUEUE` (`ST-882` DONE), `ACTIVE/STATE/ROADMAP/KE-HOACH/DECISIONS-INDEX`; journal `agent/JOURNAL/2026-12-15-v0.7.0-release.md`; dọn worktree tạm `/tmp/opencode/wt-docs-v070`; không tạo nhánh dài ngày.
- **Bước kế:** `v0.7.0` là bản phát hành chính thức mới nhất; không tự mở sóng phát triển/tối ưu mới hay nhảy `v1.0.0` cho tới khi Agent 0/chủ dự án duyệt hậu phát hành.
