<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R267: `v0.77.0` — kiến trúc & hiệu năng đường nhanh họ vị từ `str` không đối số

- **Round:** R267 (nối R266)
- **Mốc mã**: `[ST-00]` `VD-1178`/`ADR-108`, `QUEUE ST-1664..ST-1666`; `d1c4c94e6` (code); `45f76f552` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.76-pred-0.77.md`, static web); `840de6363`, `cce5d561e`, `cce5d561ec076705bec54494b096ea3dc7d8c697` (`ST-1666` chuẩn bị + chốt phát hành = tag `v0.77.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.77.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1178`/`VD-1179`): tag annotated `v0.77.0` object `c5e3e5bc58859bf75360c5a9046ce33ae1b29608` trỏ `cce5d561ec076705bec54494b096ea3dc7d8c697`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `624b81412c92b4c9494f0c7fd2058282b085d43bd107b6090a71b48b85696d2a`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227223249` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: gộp `str_pred_nhanh` trong `eval_call` cho 7 vị từ không đối số (`is_ascii`, `is_ascii_digit/alphabetic/alphanumeric/whitespace`, `is_alphabetic`, `is_blank`), bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1664_str_pred_nhanh`; tách `mod tests_st323d` sang `goi_ham_tests.rs` giữ trần 1.000 dòng (`goi_ham.rs` 835 dòng); VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.76.0` vs B=refactor, log `ab-strpred.log` `c8dddf81…`): `strpreds` `121 → 43 ms` (−64,46%, `360000`); `strascii` `45 → 45 ms` (0,00%); `strstarts` `56 → 56 ms` (0,00%); `strends` `57 → 57 ms` (0,00%); `strcontains` `94 → 99 ms` (+5,32%, bimodal; rerun 21 cặp `91 → 92 ms` +1,10% 1 ms, rerun3 `91 → 91 ms` 0,00%); `listbench47` `107 → 107 ms` (0,00%); `showbench46` `363 → 367 ms` (+1,10%, 4 ms layout — báo cáo thật; rerun +0,55% 2 ms); `pushbench` `76 → 75 ms` (−1,32%, 1 ms); `setaddbench` `38 → 38 ms` (0,00%); `mapinsbench` `68 → 67 ms` (−1,47%, 1 ms); `opt-bench` `23 → 23 ms` (0,00%); `mapbench` `19 → 19 ms` (0,00%); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1664** (`VD-1178`, `ADR-108`): gộp `str_pred_nhanh` cho 7 vị từ không đối số + test `st1664_str_pred_nhanh`; tách `goi_ham_tests.rs` giữ trần 1.000 dòng; `vis-interp --lib` 23/23, clippy PASS; tách test `goi_ham_tests.rs` giữ trần 1.000 dòng.
- **ST-1665**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.76-pred-0.77.md`, static web feature `v0.77.0`; API giữ 665/35.
- **ST-1666**: bump `0.77.0`, cache `0.77.0+v077-2026-12-26-0.77-str-predicates-fast-path` + khoá ghim `4e246f2d2bbc02d2c4312f6c7187fb334d97169c97a027755fa016e5a2f3f0ba`, Pre-Freeze trên `cce5d561e`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `cce5d561e`**: gate --fast PASS (`gate-tag.log` `1b4d6197…`); clippy PASS (`0d12320b…`); vis-diff 100k `lech=0` (`047083e6…`); workspace PASS (`0ef27d39…`); targets PASS (`a78c20d5…`); web-build PASS (`7378dccb…`: wasm 8a388762… thô 4.732.398 B → strip 4.001.747 B, gzip-9 1.392.951 B, search-index 3.508.394 B 291 tài liệu sha cc7a8869…); self-test PASS (`cfafd43f…`).
- **3-OS full**: macOS `mps` PASS 5958/5958 (3 skipped), 225,3 s (`gate-macos-full.log` `cf99e5dd…`); Windows `psvn` PASS (`gate-windows-full.log` `e50e7742…`); Linux local.
- **Soak 10/10** PASS (`soak-10.log` `ddf30605…`, `soak-10-stdout.log` `a2aeef1c…`). **Fuzz ngắn** parser 60 s 7.750.089 ca / 175.144.569 token, lex 30 s 3.131.648 ca / 56.377.236 token, HTTP 60 s 18.488.954 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.77.0` object `c5e3e5bc58859bf75360c5a9046ce33ae1b29608` trỏ `cce5d561e`; 14 asset ký Ed25519 (`release-assets.log` `2fa28179…`, `SHA256SUMS` `624b81412c92b4c9494f0c7fd2058282b085d43bd107b6090a71b48b85696d2a`, `channel-stable.json` `f3e6d4e7…`, `.sig` `f3c70295…`); `sha256sum -c` PASS 13/13 (`release-check.log` `065a2e2c…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T13:32:30Z` (`gh-release-create.log` `b074198e…`), tải lại verify 13/13 (`dl-verify.log` `065a2e2c…`), E2E live `visup/vis 0.77.0` + `strpreds` → `360000` (`live-release-e2e.log` `c6fc687f…`).
- **Web**: deploy `build-20261227223249` (`web-deploy.log` `7baf7727…`), live check PASS (`web-live-check-0770.log` `13e72ce0…`): 5 ngữ home 200/23 chỗ `0.77.0`/0 chỗ `0.76.0`, reference 5 ngữ `ViScript 0.77.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `8a388762…`/search-index `3.508.394 B` sha `cc7a8869…` khớp local, `/docs/nang-cap-0.76-pred-0.77` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.trim`, `bytes.is_ascii`, …) hay args/named khác; `strcontains` bimodal lần đầu +5,32% (rerun +1,10% 1 ms, rerun3 0,00%), `showbench46` +1,10% (4 ms layout — báo cáo thật; rerun +0,55% 2 ms), `pushbench` −1,32% (1 ms), `mapinsbench` −1,47% (1 ms) báo cáo thật; non-goal `v0.76.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-108-str-predicates-fast-path.md`; `docs/vi/nang-cap-0.76-pred-0.77.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.77.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
