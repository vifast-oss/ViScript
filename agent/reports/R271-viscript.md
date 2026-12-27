<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R271: `v0.81.0` — kiến trúc & hiệu năng đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số

- **Round:** R271 (nối R270)
- **Mốc mã**: `[ST-00]` `VD-1186`/`ADR-112`, `QUEUE ST-1676..ST-1678`; `39040afec` (code); `59b7c0466` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.80-parse-0.81.md`, static web); `fb42aa2a9`, `da94f177a`, `da94f177af9dd70e3fadfc169a7c55e16c5402d6` (`ST-1678` chuẩn bị + chốt phát hành = tag `v0.81.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.81.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1186`/`VD-1187`): tag annotated `v0.81.0` object `6bf5bdeb801bda41fddf436366e19e6cb4510b55` trỏ `da94f177af9dd70e3fadfc169a7c55e16c5402d6`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `ddbf6c62605a92d8126a4fa210a8d98a4019b327dedf0b0955d9c947bf482dcd`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228020606` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `str_parse_nhanh` trong `eval_call` trả `Option` từ `parse::<i64>()`, `f64` hữu hạn, bool `true`/`false`, bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1676_str_parse_nhanh` trong `goi_ham_tests.rs`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.80.0` vs B=refactor, log `ab-parse.log` `fdaf32df…`): `strparse` `220 → 154 ms` (−30,00%, `360000`); `strmeta` `43 → 42 ms` (−2,33%, 1 ms); `strupplow` `50 → 51 ms` (+2,00%, 1 ms); `strtrims` `46 → 46 ms` (0,00%); `strpreds` `47 → 47 ms` (0,00%); `strascii` `45 → 46 ms` (+2,22%, 1 ms); `strstarts` `59 → 59 ms` (0,00%); `strends` `56 → 55 ms` (−1,79%, 1 ms); `strcontains` `95 → 99 ms` (+4,21%, 4 ms bimodal; rerun 0,00%); `listbench47` `110 → 110 ms` (0,00%); `showbench46` `364 → 370 ms` (+1,65%, 6 ms layout); `pushbench` `77 → 76 ms` (−1,30%, 1 ms); `setaddbench` `39 → 39 ms` (0,00%); `mapinsbench` `68 → 66 ms` (−2,94%, 2 ms); `opt-bench` `24 → 24 ms` (0,00%); `mapbench` `19 → 19 ms` (0,00%); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1676** (`VD-1186`, `ADR-112`): helper `str_parse_nhanh` cho `parse_int`/`parse_float`/`parse_bool` không đối số + test `st1676_str_parse_nhanh` (trong `goi_ham_tests.rs`); `vis-interp --lib` 27/27, clippy PASS.
- **ST-1677**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.80-parse-0.81.md`, static web feature `v0.81.0`; API giữ 665/35.
- **ST-1678**: bump `0.81.0`, cache `0.81.0+v081-2026-12-26-0.81-str-parse-fast-path` + khoá ghim `f23040d5d7a09a8e57dcb33ba3635b22d46f5c717d63a931145434280495c9fd`, Pre-Freeze trên `da94f177a`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `da94f177a`**: gate --fast PASS (`gate-tag.log` `70f0c5b7…`); clippy PASS (`e2cdefc5…`); vis-diff 100k `lech=0` (`a3b2af6d…`); workspace PASS (`8900bd4f…`); targets PASS (`a78c20d5…`); web-build PASS (`0b10052a…`: wasm 696bf5fa… thô 4.725.358 B → strip 4.001.929 B, gzip-9 1.392.980 B, search-index 3.552.639 B 299 tài liệu sha 3319f92c…); self-test PASS (`d0c79123…`).
- **3-OS full**: macOS `mps` PASS 5962/5962 (3 skipped), 219,8 s (`gate-macos-full.log` `8a704af8…`); Windows `psvn` PASS (`gate-windows-full.log` `d5b71a2f…`); Linux local.
- **Soak 10/10** PASS chạy sạch 1036 s (`soak-10.log` `9e8d87b0…`, `soak-10-stdout.log` `040a0768…`); fail1 dính flake `resp_bytes_nhi_phan_parity_hai_engine` ở gate-2 (`soak-10-fail1.log` `1a1895f3…`, isolated 3/3 `2fc92948…`), chạy lại sạch. **Fuzz ngắn** parser 60 s 7.608.506 ca / 171.952.696 token, lex 30 s 3.131.136 ca / 56.367.997 token, HTTP 60 s 18.244.443 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.81.0` object `6bf5bdeb801bda41fddf436366e19e6cb4510b55` trỏ `da94f177a`; 14 asset ký Ed25519 (`release-assets.log` `e0a8e011…`, `SHA256SUMS` `ddbf6c62605a92d8126a4fa210a8d98a4019b327dedf0b0955d9c947bf482dcd`, `channel-stable.json` `6d62fbb9…`, `.sig` `e0d31151…`); `sha256sum -c` PASS 13/13 (`release-check.log` `af6d3b5d…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T17:05:42Z` (`gh-release-create.log` `8b579fd0…`), tải lại verify 13/13 (`dl-verify.log` `af6d3b5d…`), E2E live `visup/vis 0.81.0` + `strparse` → `360000` (`live-release-e2e.log` `c681cf9f…`).
- **Web**: deploy `build-20261228020606` (`web-deploy.log` `718a5b7a…`), live check PASS (`web-live-check-0810.log` `b7e072ed…`): 5 ngữ home 200/23 chỗ `0.81.0`/0 chỗ `0.80.0`, reference 5 ngữ `ViScript 0.81.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `696bf5fa…`/search-index `3.552.639 B` sha `3319f92c…` khớp local, `/docs/nang-cap-0.80-parse-0.81` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.escape_html`, `str.parse_int`, …) hay args/named khác; tái chứng minh phụ dao động nhỏ ±1–2 ms/0,00% (`strupplow` +2,00% 1 ms, `strtrims` +2,08% 1 ms, `strpreds` −2,13% 1 ms, `listbench47` −1,80% 2 ms, `setaddbench` −2,44% 1 ms, `mapinsbench` −1,39% 1 ms) và `showbench46` −1,57% (6 ms layout) — báo cáo thật; non-goal `v0.80.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-112-str-case-fast-path.md`; `docs/vi/nang-cap-0.80-parse-0.81.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.81.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
