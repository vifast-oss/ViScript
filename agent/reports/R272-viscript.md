<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R272: `v0.82.0` — kiến trúc & hiệu năng đường nhanh vị từ `bytes` một đối số

- **Round:** R272 (nối R271)
- **Mốc mã**: `[ST-00]` `VD-1188`/`ADR-113`, `QUEUE ST-1679..ST-1681`; `3a2dfcc1f` (code); `73a7d9a1e` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.81-bytes-0.82.md`, static web); `bf4641b62`, `3aba33ba1`, `3aba33ba144c7395c947a9f2cdaa120c7c4bfd12` (`ST-1681` chuẩn bị + chốt phát hành = tag `v0.82.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.82.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1188`/`VD-1189`): tag annotated `v0.82.0` object `330e5e690864fdc63e25aaba105b7c725a2dda16` trỏ `3aba33ba144c7395c947a9f2cdaa120c7c4bfd12`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `c3df3cbe9128bc77dbbd03b93ec96c1b0a47a404b87f236cbd325d555dc7b984`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228025100` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `bytes_contains_nhanh` (thân `goi_ham_bytes.rs`, gọi từ `eval_call`) cho 6 vị từ `bytes` một đối số, eval arg một lần, needle rỗng `contains` ⇒ true, bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1679_bytes_pred_nhanh` trong `goi_ham_tests.rs`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.81.0` vs B=refactor, log `ab-bytes.log` `f86cdb81…`): `bytesops` `194 → 75 ms` (−61,34%, `600000`); `strparse` `148 → 149 ms` (+0,68%, 1 ms); `strmeta` `44 → 45 ms` (+2,27%, 1 ms); `strupplow` `52 → 53 ms` (+1,92%, 1 ms); `strtrims` `47 → 46 ms` (−2,13%, 1 ms); `strpreds` `47 → 47 ms` (0,00%); `strascii` `49 → 49 ms` (0,00%); `strstarts` `59 → 59 ms` (0,00%); `strends` `56 → 59 ms` (+5,36%, 3 ms); `strcontains` `91 → 91 ms` (0,00%); `listbench47` `107 → 106 ms` (−0,93%, 1 ms); `showbench46` `371 → 375 ms` (+1,08%, 4 ms layout); `pushbench` `82 → 82 ms` (0,00%); `setaddbench` `39 → 39 ms` (0,00%); `mapinsbench` `70 → 71 ms` (+1,43%, 1 ms); `opt-bench` `25 → 26 ms` (+4,00%, 1 ms); `mapbench` `21 → 21 ms` (0,00%); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1679** (`VD-1188`, `ADR-113`): helper `bytes_contains_nhanh` (thân `goi_ham_bytes.rs`) cho `starts_with`/`ends_with`/`contains` + ba biến thể `*_ignore_ascii_case` + test `st1679_bytes_pred_nhanh` (trong `goi_ham_tests.rs`); `vis-interp --lib` 28/28, clippy PASS.
- **ST-1680**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.81-bytes-0.82.md`, static web feature `v0.82.0`; API giữ 665/35.
- **ST-1681**: bump `0.82.0`, cache `0.82.0+v082-2026-12-26-0.82-bytes-pred-fast-path` + khoá ghim `5e9e1a72ca2734b5756986dc5276667fd57ff842a4ff553f16ef6be36a1a590b`, Pre-Freeze trên `3aba33ba1`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `3aba33ba1`**: gate --fast PASS (`gate-tag.log` `5da49fd5…`); clippy PASS (`10fabc92…`); vis-diff 100k `lech=0` (`bbb5464c…`); workspace PASS (`c2bfc01a…`); targets PASS (`a78c20d5…`); web-build PASS (`04419c82…`: wasm 200fba56… thô 4.733.425 B → strip 4.005.428 B, gzip-9 1.393.596 B, search-index 3.565.695 B 301 tài liệu sha 81b5b2a7…); self-test PASS (`1036dd96…`).
- **3-OS full**: macOS `mps` PASS 5963/5963 (3 skipped), 225,4 s (`gate-macos-full.log` `5c240776…`); Windows `psvn` PASS (`gate-windows-full.log` `bc8e2987…`); Linux local.
- **Soak 10/10** PASS chạy sạch 1036 s (`soak-10.log` `a9efb904…`, `soak-10-stdout.log` `d4cefc45…`). **Fuzz ngắn** parser 60 s 7.498.235 ca / 169.462.848 token, lex 30 s 3.069.184 ca / 55.252.158 token, HTTP 60 s 18.125.467 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.82.0` object `330e5e690864fdc63e25aaba105b7c725a2dda16` trỏ `3aba33ba1`; 14 asset ký Ed25519 (`release-assets.log` `dbcb94b9…`, `SHA256SUMS` `c3df3cbe9128bc77dbbd03b93ec96c1b0a47a404b87f236cbd325d555dc7b984`, `channel-stable.json` `7e2b3c40…`, `.sig` `8403b0cc…`); `sha256sum -c` PASS 13/13 (`release-check.log` `3b9b8061…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T17:50:39Z` (`gh-release-create.log` `09613fdc…`), tải lại verify 13/13 (`dl-verify.log` `3b9b8061…`), E2E live `visup/vis 0.82.0` + `bytesops` → `600000` (`live-release-e2e.log` `db7a8d14…`).
- **Web**: deploy `build-20261228025100` (`web-deploy.log` `c8dafee5…`), live check PASS (`web-live-check-0820.log` `28cf9591…`): 5 ngữ home 200/23 chỗ `0.82.0`/0 chỗ `0.81.0`, reference 5 ngữ `ViScript 0.82.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `200fba56…`/search-index `3.565.695 B` sha `81b5b2a7…` khớp local, `/docs/nang-cap-0.81-bytes-0.82` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`bytes.index_of`, `bytes.count`, `bytes.split`, …) hay args/named khác; tái chứng minh phụ dao động ±1–4 ms/0,00% (`strends` +5,36% 3 ms, `opt-bench` +4,00% 1 ms, `strmeta` +2,27% 1 ms, `strupplow` +1,92% 1 ms, `mapinsbench` +1,43% 1 ms, `strparse` +0,68% 1 ms, `showbench46` +1,08% 4 ms layout, `strtrims` −2,13% 1 ms, `listbench47` −0,93% 1 ms) — báo cáo thật; non-goal `v0.81.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-113-str-case-fast-path.md`; `docs/vi/nang-cap-0.81-bytes-0.82.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.82.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
