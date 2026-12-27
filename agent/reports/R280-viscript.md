<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R280: `v0.90.0` — kiến trúc & hiệu năng mở rộng đường nhanh `bytes` cho so khớp/affix và hoa-thường ASCII

- **Round:** R280 (nối R279)
- **Mốc mã**: `[ST-00]` `VD-1204`/`ADR-121`, `QUEUE ST-1703..ST-1705`; `75f5fb6dd` (code); `7db143a38` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.89-baffix-0.90.md`, static web); `6eaf9de03`, `6ae37edfd`, `3192b1712` (`ST-1705` chuẩn bị + chốt phát hành = tag `v0.90.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.90.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1204`/`VD-1205`): tag annotated `v0.90.0` object `0020d3af07c90081fc061c209d7c81790fd8e2b2` trỏ `6ae37edfd6c5c1c58033328449228821efbac44b`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `ef19c58bed42c15b122ff649213728df0ba8246ce2d782eb3bfac7bd2d1fd817`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228085808` + live check PASS.

## 1. Bối cảnh & phạm vi

- `bytes_contains_nhanh` thêm `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`; `coll_nhanh` thêm `bytes.to_ascii_lowercase`/`to_ascii_uppercase`; eval arg một lần, đúng semantics stdlib; test `st1703_bytes_affix_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.89.0` vs B=`v0.90.0`, log `ab-baffix.log` `3bcb6331…`): `bytesaffix` `293 → 148 ms` (−49,49%, `2900000`); `strreplace` `56 → 54 ms` (−3,57%, 2 ms); `collops` `66 → 69 ms` (+4,55%, 3 ms); `strmisc` `95 → 97 ms` (+2,11%, 2 ms); `strsplit` `179 → 176 ms` (−1,68%, 3 ms); `strlookup` `222 → 225 ms` (+1,35%, 3 ms); `listmap` `171 → 173 ms` (+1,17%, 2 ms); `bytesidx` `112 → 113 ms` (+0,89%, 1 ms); `bytesops` 0,00%; `strparse` `151 → 149 ms` (−1,32%, 2 ms); `strmeta` 0,00%; `strupplow` `53 → 52 ms` (−1,89%, 1 ms); `strtrims` `46 → 45 ms` (−2,17%, 1 ms); `strpreds`/`strascii`/`strstarts` 0,00%; `strends` `55 → 54 ms` (−1,82%, 1 ms); `strcontains` 0,00%; `listbench47` `107 → 106 ms` (−0,93%, 1 ms); `showbench46` `360 → 356 ms` (−1,11%, 4 ms layout); `pushbench` `78 → 79 ms` (+1,28%, 1 ms); `setaddbench` 0,00%; `mapinsbench` `67 → 69 ms` (+2,99%, 2 ms); `opt-bench` `24 → 23 ms` (−4,17%, 1 ms); `mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1703** (`VD-1204`, `ADR-121`): code/test `st1703_bytes_affix_nhanh`; `vis-interp --lib` 36/36, clippy `-D warnings` PASS.
- **ST-1704**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.89-baffix-0.90.md`, static web feature `v0.90.0`; API giữ 665/35.
- **ST-1705**: bump `0.90.0`, cache `0.90.0+v090-2026-12-26-0.90-bytes-affix-case-fast-path` + khoá `c7922664bb195df80d9471d429b19ec9b2b38c32da5af4c3ecada07b294fbfdd`, Pre-Freeze trên `6ae37edfd`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `6ae37edfd`**: gate --fast PASS (`gate-tag.log` `90c2a240…`); clippy PASS (`e24d746e…`); vis-diff 100k `lech=0` (`f52967fa…`); workspace PASS 6005 test-result/0 failed (`1b5ac4f4…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.748.109 B` → strip `4.017.747 B`, gzip-9 `1.398.262 B`, search-index `3.677.088 B` 317 tài liệu (`fc25542a…`); self-test asset PASS (`ddec3d88…`).
- **3-OS full**: macOS `mps` PASS 5971/5971 (2 slow, 3 skipped), tests 215,0 s (`gate-macos-full.log` `caa241e4…`); Windows `psvn` PASS (`gate-windows-full.log` `bf5dae00…`), không flake; Linux local.
- **Soak 10/10** PASS 1009 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `fd98c004…`, `soak-10-stdout.log` `a2d119c3…`). **Fuzz ngắn** parser 60 s 7.727.817 ca / 174.643.024 token, lex 30 s 3.150.336 ca / 56.715.501 token, HTTP 60 s 18.574.108 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.90.0` object `0020d3af07c90081fc061c209d7c81790fd8e2b2` trỏ `6ae37edfd`; 14 asset ký Ed25519 (`release-assets.log` `0c560383…`, `SHA256SUMS` `ef19c58bed42c15b122ff649213728df0ba8246ce2d782eb3bfac7bd2d1fd817`, `channel-stable.json` `b8d99a2a…`, `.sig` `34617235…`); `sha256sum -c` PASS 13/13; `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T23:57:41Z`; tải lại 14 asset verify 13/13 (`dl-verify.log` `c4a1c0aa…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.90.0`, `bytesaffix.vis` → `2900000` 153 ms (`live-release-e2e.log` `84be23b8…`).
- **Web**: deploy `build-20261228085808` (`web-deploy.log` `f12c0343…`), live check PASS (`web-live-check-0900.log` `10e27a14…`): 5 ngữ home 200/23 chỗ `0.90.0`/0 chỗ `0.89.0`, reference 5 ngữ `ViScript 0.90.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `c7e62e31…` 4.017.747 B và search-index `3.677.088 B` sha `9f52087e…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `bytes.split*`/`replace*`/`trim*`, `str.replace_n`/`splitn`/`repeat`, `map.remove`/`merge`, `list.sort`/`unique`/`dedup`/`flatten`, … hay args/named khác; tái chứng minh phụ dao động ±1–4 ms/0,00% (`strreplace` −3,57% 2 ms, `collops` +4,55% 3 ms, `strmisc` +2,11% 2 ms, `strsplit` −1,68% 3 ms, `strlookup` +1,35% 3 ms, `listmap` +1,17% 2 ms, `bytesidx` +0,89% 1 ms, `strparse` −1,32% 2 ms, `strupplow` −1,89% 1 ms, `strtrims` −2,17% 1 ms, `strends` −1,82% 1 ms, `listbench47` −0,93% 1 ms, `showbench46` −1,11% 4 ms layout, `pushbench` +1,28% 1 ms, `mapinsbench` +2,99% 2 ms, `opt-bench` −4,17% 1 ms) — báo cáo thật; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_bytes.rs`; `crates/vis-interp/src/interp/goi_ham_coll.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-121-bytes-affix-case-fast-path.md`; `docs/vi/nang-cap-0.89-baffix-0.90.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
