<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R260: `v0.70.0` — kiến trúc & hiệu năng pool `Vec` tạm cho `call_hfn_than`

- **Round:** R260 (nối R259)
- **Mốc mã**: `[ST-00]` `VD-1164`/`ADR-101`, `QUEUE ST-1643..ST-1645`; `c28de15d7` (code); `0bcd2566e` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.69-pool-0.70.md`, static web); `e2781a15b`, `4dddfabef`, `4dddfabef31e0818db2f845d5d698eae0eb4991b` (`ST-1645` chuẩn bị + chốt phát hành = tag `v0.70.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.70.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1164`/`VD-1165`): tag annotated `v0.70.0` object `83c72fe83683b5133f82f040271378b16f289f92` trỏ `4dddfabef31e0818db2f845d5d698eae0eb4991b`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `b2533587419ed50e31fa8797e86572081ab88ac4d94e4b4fd83a7b806ff027bc`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227160540` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp.rs` + `goi_ham.rs`: `truoc_pool: Vec<Vec<u32>>`, `old_pool: Vec<Vec<(u32, Option<Value>)>>` cuối `Interp`; `call_hfn_than` tái dùng `old`/`truoc`, thay `HashSet` SipHash mỗi lời gọi hàm tên bằng `Vec<u32>` quét tuyến tính cùng tập khoá giữ, setup lỗi vẫn khôi phục tham số và trả `old`; test mới `st1643_pool_goi_ham_don_bien_cuc_bo`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.69.0` vs B=refactor, log `ab-callpool.log` `c1e05553…`): `callbench` `402 → 307 ms` (−23,63%, stdout `499999500000`); `listbench47` `108 → 108 ms` (0,00%, `731224000`); `showbench46` `356 → 361 ms` (+1,40%, 5 ms layout — báo cáo thật, `29888890`); `opt-bench` `23 → 23 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1643** (`VD-1164`, `ADR-101`): pool `old`/`truoc` + thay `HashSet` SipHash bằng `Vec`; test đệ quy/không rò biến cục bộ; `vis-interp --lib` 17/17, clippy PASS.
- **ST-1644**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.69-pool-0.70.md`, static web feature `v0.70.0`; API giữ 665/35.
- **ST-1645**: bump `0.70.0`, cache `0.70.0+v070-2026-12-26-0.70-call-hfn-pool` + khoá ghim `22bfcdec117b7149faa74d21e9438d92be279c6b8237adc6897978d842ae66be`, Pre-Freeze trên `4dddfabef`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `4dddfabef`**: gate --fast PASS (`gate-tag.log` `36819f0e…`); clippy PASS (`f2f826a7…`); vis-diff 100k `lech=0` (`a9176ae9…`); workspace PASS (`1dd34080…`); targets PASS (`a78c20d5…`); web-build PASS (`ffeb3ac5…`: wasm 7232c816… thô 4.728.631 B → strip 3.997.884 B, gzip-9 1.391.063 B, search-index 3.421.548 B 277 tài liệu sha 13fcac75…); self-test PASS (`55cce3b4…`).
- **3-OS full**: macOS `mps` PASS 5951/5951 (3 skipped), 221,5 s (`gate-macos-full.log` `3cd40c3e…`); Windows `psvn` PASS (`gate-windows-full.log` `3b613d69…`); Linux local.
- **Soak 10/10** PASS 1013 s (`soak-10.log` `ea3c0e8c…`, `soak-10-stdout.log` `6f938eb0…`); lần chạy đầu 1 flake `http_server::resp_bytes_nhi_phan_parity_hai_engine` ở gate-1 dưới tải (`soak-10-fail1.log` `9de23c51…`), isolated 3/3 PASS (`flake-http-server-isolated.log` `eca15da2…`), chạy lại sạch 10/10. **Fuzz ngắn** parser 60 s 7.706.377 ca / 174.157.489 token, lex 30 s 3.154.432 ca / 56.789.171 token, HTTP 60 s 18.420.183 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.70.0` object `83c72fe83683b5133f82f040271378b16f289f92` trỏ `4dddfabef`; 14 asset ký Ed25519 (`release-assets.log` `4f8eaec1…`, `SHA256SUMS` `b2533587419ed50e31fa8797e86572081ab88ac4d94e4b4fd83a7b806ff027bc`, `channel-stable.json` `bfa6dc5e…`, `.sig` `b9786606…`); `sha256sum -c` PASS 13/13 (`release-check.log` `39593bd7…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T07:05:15Z` (`gh-release-create.log` `d72f7f96…`), tải lại verify 13/13 (`dl-verify.log` `39593bd7…`), E2E live `visup/vis 0.70.0` + `callbench` → `499999500000`, `showbench46` → `29888890` (`live-release-e2e.log` `696d04a5…`).
- **Web**: deploy `build-20261227160540` (`web-deploy.log` `c83be925…`), live check PASS (`web-live-check-0700.log` `25e3337a…`): 5 ngữ home 200/23 chỗ `0.70.0`/0 chỗ `0.69.0`, reference 5 ngữ `ViScript 0.70.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `7232c816…`/search-index `3.421.548 B` sha `13fcac75…` khớp local, `/docs/nang-cap-0.69-pool-0.70` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa gom pool cho `eval_args`/closure hay các đường khác; `showbench46` +1,40% (5 ms layout) do layout — báo cáo thật; chưa cache literal; non-goal `v0.69.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp.rs`; `crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-101-call-hfn-pool.md`; `docs/vi/nang-cap-0.69-pool-0.70.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.70.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
