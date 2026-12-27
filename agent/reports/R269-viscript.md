<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R269: `v0.79.0` — kiến trúc & hiệu năng đường nhanh `str.upper`/`str.lower` không đối số

- **Round:** R269 (nối R268)
- **Mốc mã**: `[ST-00]` `VD-1182`/`ADR-110`, `QUEUE ST-1670..ST-1672`; `dd5d9e88c` (code); `31dab47a6` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.78-upper-0.79.md`, static web); `2c9ef00b2`, `02cdac2f8`, `02cdac2f87f0f8f3d2a44d2e961862b15e49c49d` (`ST-1672` chuẩn bị + chốt phát hành = tag `v0.79.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.79.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1182`/`VD-1183`): tag annotated `v0.79.0` object `29a13b3648bad616bd962c8a518bb33296261c45` trỏ `02cdac2f87f0f8f3d2a44d2e961862b15e49c49d`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `bbf7ed37dd532c27dbf5715e15b66418a8938dc79276d024eabd8e5270b91052`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228002657` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `str_case_nhanh` trong `eval_call` dùng Unicode `to_uppercase`/`to_lowercase`, vượt `STR_MAX_BYTES` rơi `builtin::method` giữ nguyên trap, bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1670_str_case_nhanh` trong `goi_ham_tests.rs`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.78.0` vs B=refactor, log `ab-upper.log` `2e295671…`): `strupplow` `56 → 50 ms` (−10,71%, `3300000`); `strtrims` `47 → 46 ms` (−2,13%, 1 ms); `strpreds` `43 → 43 ms` (0,00%); `strascii` `45 → 45 ms` (0,00%); `strstarts` `54 → 55 ms` (+1,85%, 1 ms); `strends` `54 → 54 ms` (0,00%); `strcontains` `95 → 94 ms` (−1,05%, 1 ms); `listbench47` `108 → 108 ms` (0,00%); `showbench46` `365 → 359 ms` (−1,64%, 6 ms layout); `pushbench` `76 → 76 ms` (0,00%); `setaddbench` `38 → 38 ms` (0,00%); `mapinsbench` `66 → 68 ms` (+3,03%, 2 ms); `opt-bench` `23 → 24 ms` (+4,35%, 1 ms); `mapbench` `21 → 21 ms` (0,00%); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1670** (`VD-1182`, `ADR-110`): helper `str_case_nhanh` cho `upper`/`lower` không đối số + test `st1670_str_case_nhanh` (trong `goi_ham_tests.rs`); `vis-interp --lib` 25/25, clippy PASS.
- **ST-1671**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.78-upper-0.79.md`, static web feature `v0.79.0`; API giữ 665/35.
- **ST-1672**: bump `0.79.0`, cache `0.79.0+v079-2026-12-26-0.79-str-case-fast-path` + khoá ghim `4c15fde8887f979e164f573b9d08f7643d215ef2d786fe5c6275df5126e3d8dc`, Pre-Freeze trên `02cdac2f8`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `02cdac2f8`**: gate --fast PASS (`gate-tag.log` `e28f4668…`); clippy PASS (`95352fdb…`); vis-diff 100k `lech=0` (`5fc274ba…`); workspace PASS sau flake st1296 fail1 (`4049036c…`, fail1 `c682dffa…`, isolated `7c40cf83…`); targets PASS (`a78c20d5…`); web-build PASS (`9b018f63…`: wasm 29766e1a… thô 4.721.817 B → strip 3.996.748 B, gzip-9 1.391.229 B, search-index 3.532.245 B 295 tài liệu sha 7539423a…); self-test PASS (`a93f8499…`).
- **3-OS full**: macOS `mps` PASS 5960/5960 (3 skipped), 226,8 s (`gate-macos-full.log` `04f8f9f8…`); Windows `psvn` PASS (`gate-windows-full.log` `dc155045…`); Linux local.
- **Soak 10/10** PASS chạy sạch 1037 s (`soak-10.log` `9de59061…`, `soak-10-stdout.log` `195aaeab…`), sau fail1 dính flake `st1296` ở gate-3 (`soak-10-fail1.log` `5e1ca507…`, isolated 3/3 `47cfb1fd…`, chạy lại sạch). **Fuzz ngắn** parser 60 s 7.497.031 ca / 169.434.359 token, lex 30 s 3.081.728 ca / 55.479.962 token, HTTP 60 s 17.899.708 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.79.0` object `29a13b3648bad616bd962c8a518bb33296261c45` trỏ `02cdac2f8`; 14 asset ký Ed25519 (`release-assets.log` `da506f23…`, `SHA256SUMS` `bbf7ed37dd532c27dbf5715e15b66418a8938dc79276d024eabd8e5270b91052`, `channel-stable.json` `070ac744…`, `.sig` `6b65dee5…`); `sha256sum -c` PASS 13/13 (`release-check.log` `b099d6b4…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T15:26:38Z` (`gh-release-create.log` `d3010ab8…`), tải lại verify 13/13 (`dl-verify.log` `b099d6b4…`), E2E live `visup/vis 0.79.0` + `strupplow` → `3300000` (`live-release-e2e.log` `b2ded7f7…`).
- **Web**: deploy `build-20261228002657` (`web-deploy.log` `5d722b39…`), live check PASS (`web-live-check-0790.log` `557468eb…`): 5 ngữ home 200/23 chỗ `0.79.0`/0 chỗ `0.78.0`, reference 5 ngữ `ViScript 0.79.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `29766e1a…`/search-index `3.532.245 B` sha `7539423a…` khớp local, `/docs/nang-cap-0.78-upper-0.79` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.title`, `bytes.trim`, …) hay args/named khác; cải thiện `strupplow` khiêm tốn −10,71% (6 ms) vì kết quả `upper`/`lower` vẫn phải cấp phát `String` như stdlib; `strtrims` −2,13% (1 ms), `strstarts` +1,85% (1 ms), `strcontains` −1,05% (1 ms), `showbench46` −1,64% (6 ms layout), `mapinsbench` +3,03% (2 ms), `opt-bench` +4,35% (1 ms) báo cáo thật; non-goal `v0.78.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-110-str-case-fast-path.md`; `docs/vi/nang-cap-0.78-upper-0.79.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.79.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
