<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R273: `v0.83.0` — kiến trúc & hiệu năng mở rộng đường nhanh `bytes` một đối số

- **Round:** R273 (nối R272)
- **Mốc mã**: `[ST-00]` `VD-1190`/`ADR-114`, `QUEUE ST-1682..ST-1684`; `1044c0861` (code); `c025a9608` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.82-bidx-0.83.md`, static web); `ea6ae8601`, `30594b2d0`, `908d35b5e` (`ST-1684` chuẩn bị + chốt phát hành = tag `v0.83.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.83.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1190`/`VD-1191`): tag annotated `v0.83.0` object `e05b4dc5ac86d9e40e956b32baee1b723db9af1f` trỏ `908d35b5e` (commit đầy đủ `30594b2d0f7074d03dbdb8a19d671a1b1f172194`); GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `0af68693125fc39e3a4b7140e010628cebc7527f65e24ef8fb08128aaafe8986`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228033555` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `bytes_contains_nhanh` (thân `goi_ham_bytes.rs`, gọi từ `eval_call`) thêm `index_of`/`find_ignore_ascii_case` (Option[int], needle rỗng ⇒ Some(0)) và `count`/`count_ignore_ascii_case` (Int, không chồng lấn, needle rỗng ⇒ len+1), eval arg một lần, bỏ hai `format!` R5c + `Vec` args + dispatch; test `st1682_bytes_idx_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.82.0` vs B=`v0.83.0`, log `ab-bidx.log` `3d2260b3…`): `bytesidx` `187 → 108 ms` (−42,25%, `1000000`); `bytesops` `74 → 75 ms` (+1,35%, 1 ms); `strparse` `148 → 150 ms` (+1,35%, 1 ms); `strmeta`/`strupplow`/`strtrims`/`strpreds`/`strascii`/`strstarts`/`strends`/`pushbench`/`setaddbench`/`mapinsbench` 0,00%; `strcontains` `91 → 92 ms` (+1,10%, 1 ms); `listbench47` `106 → 107 ms` (+0,94%, 1 ms); `showbench46` `361 → 366 ms` (+1,39%, 5 ms layout); `opt-bench` `24 → 25 ms` (+4,17%, 1 ms); `mapbench` `20 → 19 ms` (−5,00%, 1 ms); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1682** (`VD-1190`, `ADR-114`): helper `bytes_contains_nhanh` (thân `goi_ham_bytes.rs`) thêm `index_of`/`find_ignore_ascii_case`/`count`/`count_ignore_ascii_case` + test `st1682_bytes_idx_nhanh` (trong `goi_ham_tests.rs`); `vis-interp --lib` 29/29, clippy `-D warnings` PASS.
- **ST-1683**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.82-bidx-0.83.md`, static web feature `v0.83.0`; API giữ 665/35.
- **ST-1684**: bump `0.83.0`, cache `0.83.0+v083-2026-12-26-0.83-bytes-idx-fast-path` + khoá ghim `bd8ebfb50aa8c3edfa4410527a3cf9e53ab7380c7110e31af59aa6ac2108a3bb`, Pre-Freeze trên `908d35b5e`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `908d35b5e`**: gate --fast PASS (`gate-tag.log` `2994fce1…`); clippy PASS (`bc3cfcb7…`); vis-diff 100k `lech=0` (`8fad6339…`); workspace PASS 5964/5964 (`d357b94e…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.729.410 B` → strip `4.000.267 B`, gzip-9 `1.391.972 B`, search-index `3.578.773 B` 303 tài liệu (`5c99e7e3…`); self-test asset PASS (`8f885a21…`).
- **3-OS full**: macOS `mps` PASS 5964/5964 (2 slow, 3 skipped), 217,3 s (`gate-macos-full.log` `d558ab6c…`); Windows `psvn` PASS (`gate-windows-full.log` `f795c5d5…`); Linux local.
- **Soak 10/10** PASS 1016 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `c319aa6e…`, `soak-10-stdout.log` `7e7641f4…`). **Fuzz ngắn** parser 60 s 7.350.353 ca / 166.122.506 token, lex 30 s 3.060.992 ca / 55.105.012 token, HTTP 60 s 18.372.980 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.83.0` object `e05b4dc5ac86d9e40e956b32baee1b723db9af1f` trỏ `908d35b5e`; 14 asset ký Ed25519 (`release-assets.log` `f013efd4…`, `SHA256SUMS` `0af68693125fc39e3a4b7140e010628cebc7527f65e24ef8fb08128aaafe8986`, `channel-stable.json` `4157821b…`, `.sig` `2cb7c7ae…`); `sha256sum -c` PASS 13/13 (`release-check.log`); `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T18:35:17Z` (`gh-release-create.log` `9d1a8d81…`); tải lại 14 asset verify 13/13 (`dl-verify.log` `0fc31819…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.83.0`, `bytesidx.vis` → `1000000` 109 ms (`live-release-e2e.log` `94945ac3…`).
- **Web**: deploy `build-20261228033555` (`web-deploy.log` `fef14a7d…`), live check PASS (`web-live-check-0830.log` `7d1c1b28…`): 5 ngữ home 200/23 chỗ `0.83.0`/0 chỗ `0.82.0`, reference 5 ngữ `ViScript 0.83.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `70d4d8e6…` 4.000.267 B và search-index `3.578.773 B` sha `99022e47…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`bytes.split`/`replace`/`trim`, …) hay args/named khác; tái chứng minh phụ dao động ±1–5 ms/0,00% (`bytesops` +1,35% 1 ms, `strparse` +1,35% 1 ms, `strcontains` +1,10% 1 ms, `listbench47` +0,94% 1 ms, `showbench46` +1,39% 5 ms layout, `opt-bench` +4,17% 1 ms, `mapbench` −5,00% 1 ms) — báo cáo thật; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_bytes.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-114-bytes-index-count-fast-path.md`; `docs/vi/nang-cap-0.82-bidx-0.83.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
