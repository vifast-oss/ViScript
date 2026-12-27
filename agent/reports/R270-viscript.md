<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R270: `v0.80.0` — kiến trúc & hiệu năng đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số

- **Round:** R270 (nối R269)
- **Mốc mã**: `[ST-00]` `VD-1184`/`ADR-111`, `QUEUE ST-1673..ST-1675`; `23af9f5ad` (code); `405382a9a` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.79-meta-0.80.md`, static web); `f8e1c54ac`, `1da0c0628`, `1da0c0628907403bc219ab4e5c843da4600cb18f` (`ST-1675` chuẩn bị + chốt phát hành = tag `v0.80.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.80.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1184`/`VD-1185`): tag annotated `v0.80.0` object `9aa9ecf1a285f73084423c80f30a2dff5adfebbb` trỏ `1da0c0628907403bc219ab4e5c843da4600cb18f`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `a5e31affc5e286d8ef0dc5d9011a8bf7d708ec572ad6133f9b1e47565d3a39b7`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228011330` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `str_meta_nhanh` trong `eval_call` trả `s.len()`/`s.chars().count()`/`s.chars().rev().collect()`, bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1673_str_meta_nhanh` trong `goi_ham_tests.rs`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.79.0` vs B=refactor, log `ab-meta.log` `176ba38c…`): `strmeta` `130 → 43 ms` (−66,92%, `2400000`); `strupplow` `50 → 51 ms` (+2,00%, 1 ms); `strtrims` `48 → 49 ms` (+2,08%, 1 ms); `strpreds` `47 → 46 ms` (−2,13%, 1 ms); `strascii` `45 → 45 ms` (0,00%); `strstarts` `54 → 54 ms` (0,00%); `strends` `55 → 55 ms` (0,00%); `strcontains` `99 → 99 ms` (0,00%); `listbench47` `111 → 109 ms` (−1,80%, 2 ms); `showbench46` `382 → 376 ms` (−1,57%, 6 ms layout); `pushbench` `82 → 82 ms` (0,00%); `setaddbench` `41 → 40 ms` (−2,44%, 1 ms); `mapinsbench` `72 → 71 ms` (−1,39%, 1 ms); `opt-bench` `24 → 24 ms` (0,00%); `mapbench` `19 → 19 ms` (0,00%); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1673** (`VD-1184`, `ADR-111`): helper `str_meta_nhanh` cho `byte_len`/`char_count`/`reverse` không đối số + test `st1673_str_meta_nhanh` (trong `goi_ham_tests.rs`); `vis-interp --lib` 26/26, clippy PASS.
- **ST-1674**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.79-meta-0.80.md`, static web feature `v0.80.0`; API giữ 665/35.
- **ST-1675**: bump `0.80.0`, cache `0.80.0+v080-2026-12-26-0.80-str-meta-fast-path` + khoá ghim `4116d62d0f455788799e7b915ec6f4300b16e58d31db30dd9dc7f99f612f7b21`, Pre-Freeze trên `1da0c0628`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `1da0c0628`**: gate --fast PASS (`gate-tag.log` `0fd3f820…`); clippy PASS (`16f2ce37…`); vis-diff 100k `lech=0` (`6c9d8279…`); workspace PASS sau flake resp_bytes_nhi_phan_parity_hai_engine fail1 (`75999cce…`, fail1 `3fe4c956…`, isolated `0d7e1375…`); targets PASS (`a78c20d5…`); web-build PASS (`9142b598…`: wasm 0ea16470… thô 4.729.675 B → strip 4.002.324 B, gzip-9 1.393.202 B, search-index 3.544.708 B 297 tài liệu sha 6ade999f…); self-test PASS (`0bea2616…`).
- **3-OS full**: macOS `mps` PASS 5961/5961 (3 skipped), 225,6 s (`gate-macos-full.log` `6808600c…`); Windows `psvn` PASS (`gate-windows-full.log` `25808a3c…`); Linux local.
- **Soak 10/10** PASS chạy sạch 1036 s (lần đầu ở workspace-test dính flake http resp_bytes_nhi_phan_parity_hai_engine fail1, isolated 3/3 mỗi lần, rerun workspace sạch; soak sạch ngay lần đầu) (`soak-10.log` `af394d68…`, `soak-10-stdout.log` `323135c1…`). **Fuzz ngắn** parser 60 s 7.550.397 ca / 170.639.495 token, lex 30 s 3.080.704 ca / 55.461.115 token, HTTP 60 s 18.049.923 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.80.0` object `9aa9ecf1a285f73084423c80f30a2dff5adfebbb` trỏ `1da0c0628`; 14 asset ký Ed25519 (`release-assets.log` `320265c8…`, `SHA256SUMS` `a5e31affc5e286d8ef0dc5d9011a8bf7d708ec572ad6133f9b1e47565d3a39b7`, `channel-stable.json` `1db81b6f…`, `.sig` `f4169917…`); `sha256sum -c` PASS 13/13 (`release-check.log` `3e51ae75…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T16:13:11Z` (`gh-release-create.log` `c52c8db7…`), tải lại verify 13/13 (`dl-verify.log` `3e51ae75…`), E2E live `visup/vis 0.80.0` + `strmeta` → `2400000` (`live-release-e2e.log` `886c9f62…`).
- **Web**: deploy `build-20261228011330` (`web-deploy.log` `00639a50…`), live check PASS (`web-live-check-0800.log` `3cab75c6…`): 5 ngữ home 200/23 chỗ `0.80.0`/0 chỗ `0.79.0`, reference 5 ngữ `ViScript 0.80.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `0ea16470…`/search-index `3.544.708 B` sha `6ade999f…` khớp local, `/docs/nang-cap-0.79-meta-0.80` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.escape_html`, `str.parse_int`, …) hay args/named khác; tái chứng minh phụ dao động nhỏ ±1–2 ms/0,00% (`strupplow` +2,00% 1 ms, `strtrims` +2,08% 1 ms, `strpreds` −2,13% 1 ms, `listbench47` −1,80% 2 ms, `setaddbench` −2,44% 1 ms, `mapinsbench` −1,39% 1 ms) và `showbench46` −1,57% (6 ms layout) — báo cáo thật; non-goal `v0.79.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-111-str-case-fast-path.md`; `docs/vi/nang-cap-0.79-meta-0.80.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.80.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
