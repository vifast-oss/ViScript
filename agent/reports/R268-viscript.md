<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R268: `v0.78.0` — kiến trúc & hiệu năng đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số

- **Round:** R268 (nối R267)
- **Mốc mã**: `[ST-00]` `VD-1180`/`ADR-109`, `QUEUE ST-1667..ST-1669`; `ebd18a7a4` (code); `b697b19aa` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.77-trim-0.78.md`, static web); `b90c5ca94`, `cef9960ff`, `cef9960ff3ce3e5cc8907249d0e8662e317d8c79` (`ST-1669` chuẩn bị + chốt phát hành = tag `v0.78.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.78.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1180`/`VD-1181`): tag annotated `v0.78.0` object `18e2f50ed7ae75cc442cb2c3880874645bbb2453` trỏ `cef9960ff3ce3e5cc8907249d0e8662e317d8c79`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `4f125034715bc39d334be3a68adba4f98c006291840ccb429c8dca441652313b`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227231929` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `str_trim_nhanh` trong `eval_call` cắt theo Rust `str::trim*` Unicode, không cắt byte nào trả lại `recv` khỏi cấp phát `String`, bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1667_str_trim_nhanh` trong `goi_ham_tests.rs`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.77.0` vs B=refactor, log `ab-trim.log` `14a74bea…`): `strtrims` `107 → 50 ms` (−53,27%, `1300000`; rerun `99 → 47 ms` −52,53%); `strpreds` `44 → 45 ms` (+2,27%, 1 ms); `strascii` `45 → 45 ms` (0,00%); `strstarts` `54 → 55 ms` (+1,85%, 1 ms); `strends` `54 → 55 ms` (+1,85%, 1 ms); `strcontains` `95 → 96 ms` (+1,05%, 1 ms); `listbench47` `111 → 109 ms` (−1,80%, 2 ms); `showbench46` `369 → 373 ms` (+1,08%, 4 ms layout — báo cáo thật); `pushbench` `82 → 82 ms` (0,00%); `setaddbench` `40 → 40 ms` (0,00%); `mapinsbench` `67 → 68 ms` (+1,49%, 1 ms); `opt-bench` `24 → 24 ms` (0,00%); `mapbench` `19 → 19 ms` (0,00%); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1667** (`VD-1180`, `ADR-109`): helper `str_trim_nhanh` cho `trim`/`trim_start`/`trim_end` không đối số + test `st1667_str_trim_nhanh` (trong `goi_ham_tests.rs`); `vis-interp --lib` 24/24, clippy PASS.
- **ST-1668**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.77-trim-0.78.md`, static web feature `v0.78.0`; API giữ 665/35.
- **ST-1669**: bump `0.78.0`, cache `0.78.0+v078-2026-12-26-0.78-str-trim-fast-path` + khoá ghim `0a4dcf12543400a8dae00eda72f2269a8c994fd62f3e0d5b4a97001eeb56a141`, Pre-Freeze trên `cef9960ff`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `cef9960ff`**: gate --fast PASS (`gate-tag.log` `5736767e…`); clippy PASS (`8597ac40…`); vis-diff 100k `lech=0` (`e7fa5e53…`); workspace PASS (`5cf1c0c6…`); targets PASS (`a78c20d5…`); web-build PASS (`236e0df8…`: wasm f691f522… thô 4.725.870 B → strip 3.999.951 B, gzip-9 1.392.337 B, search-index 3.520.398 B 293 tài liệu sha 8703b264…); self-test PASS (`2a1debc2…`).
- **3-OS full**: macOS `mps` PASS 5959/5959 (3 skipped), 227,7 s (`gate-macos-full.log` `273a5872…`); Windows `psvn` PASS (`gate-windows-full.log` `7a707fb8…`); Linux local.
- **Soak 10/10** PASS (`soak-10.log` `b6e634a1…`, `soak-10-stdout.log` `9f7ed058…`). **Fuzz ngắn** parser 60 s 7.631.642 ca / 172.469.793 token, lex 30 s 3.043.584 ca / 54.790.606 token, HTTP 60 s 17.977.846 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.78.0` object `18e2f50ed7ae75cc442cb2c3880874645bbb2453` trỏ `cef9960ff`; 14 asset ký Ed25519 (`release-assets.log` `e21a5808…`, `SHA256SUMS` `4f125034715bc39d334be3a68adba4f98c006291840ccb429c8dca441652313b`, `channel-stable.json` `010fd1bb…`, `.sig` `ddbee11d…`); `sha256sum -c` PASS 13/13 (`release-check.log` `15d5e85b…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T14:19:10Z` (`gh-release-create.log` `1f8fd9ce…`), tải lại verify 13/13 (`dl-verify.log` `15d5e85b…`), E2E live `visup/vis 0.78.0` + `strtrims` → `1300000` (`live-release-e2e.log` `589fc8f7…`).
- **Web**: deploy `build-20261227231929` (`web-deploy.log` `7657ffcf…`), live check PASS (`web-live-check-0780.log` `bc4364df…`): 5 ngữ home 200/23 chỗ `0.78.0`/0 chỗ `0.77.0`, reference 5 ngữ `ViScript 0.78.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `f691f522…`/search-index `3.520.398 B` sha `8703b264…` khớp local, `/docs/nang-cap-0.77-trim-0.78` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.trim`, `bytes.is_ascii`, …) hay args/named khác; `strpreds` +2,27% (1 ms), `strstarts`/`strends` +1,85% (1 ms), `strcontains` +1,05% (1 ms), `mapinsbench` +1,49% (1 ms), `showbench46` +1,08% (4 ms layout — báo cáo thật), `listbench47` −1,80% (2 ms) báo cáo thật; non-goal `v0.77.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-109-str-trim-fast-path.md`; `docs/vi/nang-cap-0.77-trim-0.78.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.78.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
