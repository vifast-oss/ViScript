<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R258: `v0.68.0` — kiến trúc & hiệu năng đường nhanh `set.has(k)` một đối số

- **Round:** R258 (nối R257)
- **Mốc mã**: `[ST-00]` `VD-1160`/`ADR-099`, `QUEUE ST-1637..ST-1639`; `1c892e678` (code); `e019c151f` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.67-len-0.68.md`, static web); `9c55b2fe3`, `2d1c76fb3`, `2d1c76fb39c36ec7754b2be6d88eec7293cd43d8` (`ST-1639` chuẩn bị + chốt phát hành = tag `v0.68.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.68.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1160`/`VD-1161`): tag annotated `v0.68.0` object `7e0a138e2863d4725bd548f961c54e9b79c2f372` trỏ `2d1c76fb39c36ec7754b2be6d88eec7293cd43d8`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `4fa328dd8f4baa49212bc835c2782bc3e3275000d7857364a52a42967e77b0d3`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227141506` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `#[inline(never)] set_has_nhanh`; `eval_call` receiver `Value::Set`, tên `has`, 1 đối số không named eval khoá đúng một lần trả `Bool`, fallback đường cũ — mirror VM; test mới có/không khoá; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.67.0` vs B=refactor, log `ab-sethas.log` `1a8ecadf…`): `sethasbench` `51 → 49 ms` (−3,92%, stdout `200000`); `listbench47` `110 → 110 ms` (0,00%, `731224000`); `showbench46` `365 → 360 ms` (−1,37%, nhiễu/layout, `29888890`); `opt-bench` `23 → 23 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1637** (`VD-1160`, `ADR-099`): code + test có/không khoá + đo A/B; `vis-interp --lib` 15/15, clippy PASS.
- **ST-1638**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.67-len-0.68.md`, static web feature `v0.68.0`; API giữ 665/35.
- **ST-1639**: bump `0.68.0`, cache `0.68.0+v068-2026-12-26-0.68-set-has-fast-path` + khoá ghim `d536e3568613d891036ee5362cb754b2b428620e1474155b26eea1e6334b6a0c`, Pre-Freeze trên `2d1c76fb3`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `2d1c76fb3`**: gate --fast PASS (`gate-tag.log` `b0a6d1d2…`); clippy PASS (`133a33fe…`); vis-diff 100k `lech=0` (`3fca84d8…`); workspace PASS (`586892af…`); targets PASS (`a78c20d5…`); web-build PASS (`226afe60…`: wasm 9c047a34… thô 4.727.224 B → strip 3.996.926 B, gzip-9 1.390.807 B, search-index 3.397.427 B 273 tài liệu sha cfc46751…); self-test PASS (`e8c4c06a…`).
- **3-OS full**: macOS `mps` PASS 5949/5949 (3 skipped), 224,9 s (`gate-macos-full.log` `8246125f…`); Windows `psvn` PASS (`gate-windows-full.log` `cfc75324…`); Linux local.
- **Soak 10/10** PASS 1015 s (`soak-10.log` `066a730c…`, `soak-10-stdout.log` `9322d1ef…`), không flake. **Fuzz ngắn** parser 60 s 7.723.924 ca / 174.554.647 token, lex 30 s 3.122.176 ca / 56.207.691 token, HTTP 60 s 18.431.804 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Minh bạch hạ tầng**: lần chạy cổng đầu gặp đĩa gốc đầy 100% (`workspace-test-diskfull.log`, shell dừng `No space left on device`, workspace rc=101, vài `.rc` rỗng); dọn `target/debug` ~42 GB rồi chạy lại toàn bộ local + macOS + Windows trên đúng commit — PASS.
- **Asset & Release**: tag `v0.68.0` object `7e0a138e2863d4725bd548f961c54e9b79c2f372` trỏ `2d1c76fb3`; 14 asset ký Ed25519 (`release-assets.log` `21ddcf32…`, `SHA256SUMS` `4fa328dd8f4baa49212bc835c2782bc3e3275000d7857364a52a42967e77b0d3`, `channel-stable.json` `2dbb1f09…`, `.sig` `8202c7b9…`); `sha256sum -c` PASS 13/13 (`release-check.log` `be2efa88…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T05:14:43Z` (`gh-release-create.log` `727fb36f…`), tải lại verify 13/13 (`dl-verify.log` `be2efa88…`), E2E live `visup/vis 0.68.0` + `sethasbench` → `200000`, `showbench46` → `29888890` (`live-release-e2e.log` `faf74d94…`).
- **Web**: deploy `build-20261227141506` (`web-deploy.log` `a7da960b…`), live check PASS (`web-live-check-0680.log` `da4935f2…`): 5 ngữ home 200/23 chỗ `0.68.0`/0 chỗ `0.67.0`, reference 5 ngữ `ViScript 0.68.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `9c047a34…`/search-index `3.397.427 B` sha `cfc46751…` khớp local, `/docs/nang-cap-0.67-len-0.68` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `set.has` với số đối số/named khác hay phương thức khác; mức cải thiện `sethasbench` nhỏ (−3,92%, báo cáo trung thực); `showbench46` −1,37% do nhiễu/layout; chưa cache literal; non-goal `v0.67.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-099-set-has-fast-path.md`; `docs/vi/nang-cap-0.67-len-0.68.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.68.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
