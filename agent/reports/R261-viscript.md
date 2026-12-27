<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R261: `v0.71.0` — kiến trúc & hiệu năng đường nhanh `list.push(v)` một đối số

- **Round:** R261 (nối R260)
- **Mốc mã**: `[ST-00]` `VD-1166`/`ADR-102`, `QUEUE ST-1646..ST-1648`; `63b8aa08d` (code); `2c9f1f1ad` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.70-push-0.71.md`, static web); `3c1c52409`, `51fa7916e`, `51fa7916e3e7917b32e746d7f642c43c2bc20ccb` (`ST-1648` chuẩn bị + chốt phát hành = tag `v0.71.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.71.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1166`/`VD-1167`): tag annotated `v0.71.0` object `176f8bb2afde23206e151e2f048b1bc691a7eab9` trỏ `51fa7916e3e7917b32e746d7f642c43c2bc20ccb`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `de9c0ee496c0ece1da4c2583b2b15542e282a3513b73fa4e5f0c2b9003713fc5`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227170140` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `#[inline(never)] list_push_nhanh` cho `list.push(v)` một đối số — `Rc::make_mut(rc).push(arg)` CoW đúng ngữ nghĩa + writeback `var` độc lập, fallback `push_depth > 0`/arity/named/recv khác; test mới `st1646_list_push_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.70.0` vs B=refactor, log `ab-listpush.log` `f306c4bd…`): `pushbench` `94 → 77 ms` (−18,09%, `500000`); `listbench47` `108 → 106 ms` (−1,85%, 2 ms, `731224000`); `showbench46` `361 → 358 ms` (−0,83%, 3 ms, `29888890`); `opt-bench` `24 → 24 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); `callbench` `315 → 326 ms` (+3,49%, 11 ms layout/bimodal — báo cáo thật, `499999500000`; rerun 21 cặp `305 → 306 ms` +0,33% `ab-listpush-callbench-rerun.log`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1646** (`VD-1166`, `ADR-102`): helper `list_push_nhanh`, CoW + writeback + test; `vis-interp --lib` 18/18, clippy PASS.
- **ST-1647**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.70-push-0.71.md`, static web feature `v0.71.0`; API giữ 665/35.
- **ST-1648**: bump `0.71.0`, cache `0.71.0+v071-2026-12-26-0.71-list-push-fast-path` + khoá ghim `c0dd4ee44138434bd2f60fa7bcb809fc2c735e4bf73764ae85cd0b25af10b0ea`, Pre-Freeze trên `51fa7916e`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `51fa7916e`**: gate --fast PASS (`gate-tag.log` `c801b3b2…`); clippy PASS (`ec57c620…`); vis-diff 100k `lech=0` (`751b5403…`); workspace PASS (`4027528a…`); targets PASS (`a78c20d5…`); web-build PASS (`96c28ca8…`: wasm 15175abc… thô 4.723.488 B → strip 3.996.245 B, gzip-9 1.390.788 B, search-index 3.434.639 B 279 tài liệu sha c6076c1d…); self-test PASS (`73bdfb25…`).
- **3-OS full**: macOS `mps` PASS 5952/5952 (3 skipped), 215,8 s (`gate-macos-full.log` `d855d788…`); Windows `psvn` PASS (`gate-windows-full.log` `8ebe8b33…`); Linux local.
- **Soak 10/10** PASS 1018 s (`soak-10.log` `5a27f29b…`, `soak-10-stdout.log` `72bd1106…`); lần đầu gate-1 gặp 1 flake `http_server::st1296_http_serve_dat_lai_fuel_theo_yeu_cau` dưới tải (`soak-10-fail1.log` `698e0f91…` giữ lại), isolated 3/3 PASS (`flake-http-st1296-isolated.log` `a1e0ec1c…`), chạy lại sạch 10/10. **Fuzz ngắn** parser 60 s 7.758.153 ca / 175.326.421 token, lex 30 s 3.128.320 ca / 56.317.425 token, HTTP 60 s 18.240.594 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.71.0` object `176f8bb2afde23206e151e2f048b1bc691a7eab9` trỏ `51fa7916e`; 14 asset ký Ed25519 (`release-assets.log` `43d10abd…`, `SHA256SUMS` `de9c0ee496c0ece1da4c2583b2b15542e282a3513b73fa4e5f0c2b9003713fc5`, `channel-stable.json` `21b70698…`, `.sig` `ffbf57c4…`); `sha256sum -c` PASS 13/13 (`release-check.log` `559896e8…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T08:01:21Z` (`gh-release-create.log` `be8ef7ec…`), tải lại verify 13/13 (`dl-verify.log` `559896e8…`), E2E live `visup/vis 0.71.0` + `pushbench` → `500000` (79 ms, 80 ms) (`live-release-e2e.log` `94befaf7…`).
- **Web**: deploy `build-20261227170140` (`web-deploy.log` `33f54508…`), live check PASS (`web-live-check-0710.log` `809a2cee…`): 5 ngữ home 200/23 chỗ `0.71.0`/0 chỗ `0.70.0`, reference 5 ngữ `ViScript 0.71.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `15175abc…`/search-index `3.434.639 B` sha `c6076c1d…` khớp local, `/docs/nang-cap-0.70-push-0.71` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `set.add/remove`, `map.insert` hay `list.push` nhiều đối số/optional (`push_depth > 0` vẫn đường cũ); `callbench` +3,49% (11 ms layout/bimodal) báo cáo thật (rerun +0,33%); chưa cache literal; non-goal `v0.70.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-102-list-push-fast-path.md`; `docs/vi/nang-cap-0.70-push-0.71.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.71.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
