<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R274: `v0.84.0` — kiến trúc & hiệu năng đường nhanh tra cứu một đối số `list`/`map`/`bytes`

- **Round:** R274 (nối R273)
- **Mốc mã**: `[ST-00]` `VD-1192`/`ADR-115`, `QUEUE ST-1685..ST-1687`; `3cb681ddf` (code); `7f38904bb` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.83-lookup-0.84.md`, static web); `b9dfe016e`, `378b2321e`, `f38db1a2b` (`ST-1687` chuẩn bị + chốt phát hành = tag `v0.84.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.84.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1192`/`VD-1193`): tag annotated `v0.84.0` object `440706df4b47127176c86c5c01832f6f984ceab9` trỏ `378b2321e6f26c92f3d728638de18143e66f171f`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `f4e4de088b461b31ef46b520d874afcb922c0f4daa8c46f5b35d37798c529fc1`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228042005` + live check PASS.

## 1. Bối cảnh & phạm vi

- `list_tim_nhanh` (`goi_ham_list.rs`, gọi từ `eval_call`) cho `list.contains`/`index_of`/`last_index_of` (eval arg một lần, `eq` cấu trúc đúng `indexof::tim`), `map_get_has_nhanh` thêm `contains_key`, `bytes_get_nhanh` (`goi_ham_bytes.rs`) cho `bytes.get(i)` (âm/ngoài dải ⇒ None); bỏ hai `format!` R5c + `Vec` args + dispatch; test `st1685_list_map_lookup_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.83.0` vs B=`v0.84.0`, log `ab-lookup.log` `f52a2131…`): `listmap` `276 → 173 ms` (−37,32%, `10800000`); `bytesidx` `107 → 106 ms` (−0,93%, 1 ms); `bytesops` 0,00%; `strparse` `146 → 145 ms` (−0,68%, 1 ms); `strmeta` 0,00%; `strupplow` `50 → 51 ms` (+2,00%, 1 ms); `strtrims` `46 → 45 ms` (−2,17%, 1 ms); `strpreds`/`strascii`/`strstarts`/`strends`/`strcontains` 0,00%; `listbench47` `107 → 106 ms` (−0,93%, 1 ms); `showbench46` `367 → 373 ms` (+1,63%, 6 ms layout); `pushbench` `76 → 75 ms` (−1,32%, 1 ms); `setaddbench`/`mapinsbench`/`opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1685** (`VD-1192`, `ADR-115`): code/test `st1685_list_map_lookup_nhanh`; `vis-interp --lib` 30/30, clippy `-D warnings` PASS.
- **ST-1686**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.83-lookup-0.84.md`, static web feature `v0.84.0`; API giữ 665/35.
- **ST-1687**: bump `0.84.0`, cache `0.84.0+v084-2026-12-26-0.84-list-map-lookup-fast-path` + khoá `f02b1257f1f5caf6f0765225adf20843e04065c18f77ecdc90d7fbcc97971045`, Pre-Freeze trên `378b2321e`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `378b2321e`**: gate --fast PASS (`gate-tag.log` `1a3d922e…`); clippy PASS (`cfa63f6a…`); vis-diff 100k `lech=0` (`ef473136…`); workspace PASS 5965/5965 216,0 s (`b9544f73…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.731.881 B` → strip `4.005.944 B`, gzip-9 `1.393.372 B`, search-index `3.592.394 B` 305 tài liệu (`083f4cd5…`); self-test asset PASS (`3f9ad50b…`).
- **3-OS full**: macOS `mps` PASS 5965/5965 (2 slow, 3 skipped), 207,4 s (`gate-macos-full.log` `f70b0ea7…`); Windows `psvn` PASS (`gate-windows-full.log` `4f1885f0…`); Linux local.
- **Soak 10/10** PASS 1013 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `51566f43…`, `soak-10-stdout.log` `470059ee…`). **Fuzz ngắn** parser 60 s 7.740.505 ca / 174.928.090 token, lex 30 s 3.141.376 ca / 56.552.282 token, HTTP 60 s 18.208.125 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.84.0` object `440706df4b47127176c86c5c01832f6f984ceab9` trỏ `378b2321e`; 14 asset ký Ed25519 (`release-assets.log` `5a15db6a…`, `SHA256SUMS` `f4e4de088b461b31ef46b520d874afcb922c0f4daa8c46f5b35d37798c529fc1`, `channel-stable.json` `3665f479…`, `.sig` `f080e1f6…`); `sha256sum -c` PASS 13/13 (`release-check.log`); `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T19:19:35Z` (`gh-release-create.log` `2bce57be…`); tải lại 14 asset verify 13/13 (`dl-verify.log` `fc3acaef…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.84.0`, `listmap.vis` → `10800000` 174 ms (`live-release-e2e.log` `a7a06e40…`).
- **Web**: deploy `build-20261228042005` (`web-deploy.log` `c9473c91…`), live check PASS (`web-live-check-0840.log` `1ad70531…`): 5 ngữ home 200/23 chỗ `0.84.0`/0 chỗ `0.83.0`, reference 5 ngữ `ViScript 0.84.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `3ee3b6e4…` 4.005.944 B và search-index `3.592.394 B` sha `2b426c58…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`/`str.replace`, `list.sort`, `map.keys`, …) hay args/named khác; tái chứng minh phụ dao động ±1–6 ms/0,00% (`bytesidx` −0,93% 1 ms, `strparse` −0,68% 1 ms, `strupplow` +2,00% 1 ms, `strtrims` −2,17% 1 ms, `listbench47` −0,93% 1 ms, `showbench46` +1,63% 6 ms layout, `pushbench` −1,32% 1 ms) — báo cáo thật; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_list.rs`; `crates/vis-interp/src/interp/goi_ham_bytes.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-115-list-map-bytes-lookup-fast-path.md`; `docs/vi/nang-cap-0.83-lookup-0.84.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
