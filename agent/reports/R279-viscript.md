<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R279: `v0.89.0` — kiến trúc & hiệu năng đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số

- **Round:** R279 (nối R278)
- **Mốc mã**: `[ST-00]` `VD-1202`/`ADR-120`, `QUEUE ST-1700..ST-1702`; `6e82f88c8` (code); `1d2f4e038` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.88-replace-0.89.md`, static web); `6bef7ee39`, `37ba22aa6`, `c6def37a2` (`ST-1702` chuẩn bị + chốt phát hành = tag `v0.89.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.89.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1202`/`VD-1203`): tag annotated `v0.89.0` object `af44c21a43918690b5b3f914c4131940e30a58b5` trỏ `37ba22aa6ce375bd1c1dbe8039b5bb49ca2b4225`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `481632cac2cb203cedd1ee8ecc571a3197b15731393397e7e02b13225c8b5e41`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228081651` + live check PASS.

## 1. Bối cảnh & phạm vi

- Thêm `str_thay_nhanh` (`goi_ham_str.rs`, gọi từ `eval_call`) cho `replace`/`replace_first`/`replace_last` hai đối số: eval `from`/`to` một lần, `replace` không chồng lấn, `replace_first` lần đầu, `replace_last` lần cuối, `from` rỗng đúng Rust, kiểm trần `STR_MAX_BYTES` như `kiem_ket_thay` (vượt trần/sai kiểu rơi `builtin::method`); test `st1700_str_replace_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.88.0` vs B=`v0.89.0`, log `ab-replace.log` `d9c90903…`): `strreplace` `123 → 56 ms` (−54,47%, `1900000`); `collops` `68 → 66 ms` (−2,94%, 2 ms); `strmisc` `96 → 95 ms` (−1,04%, 1 ms); `strsplit` `177 → 179 ms` (+1,13%, 2 ms); `strlookup` `224 → 222 ms` (−0,89%, 2 ms); `listmap` `176 → 174 ms` (−1,14%, 2 ms); `bytesidx` 0,00%; `bytesops` `74 → 73 ms` (−1,35%, 1 ms); `strparse` `149 → 152 ms` (+2,01%, 3 ms); `strmeta` 0,00%; `strupplow` `53 → 52 ms` (−1,89%, 1 ms); `strtrims` `45 → 46 ms` (+2,22%, 1 ms); `strpreds`/`strascii` 0,00%; `strstarts` `55 → 54 ms` (−1,82%, 1 ms); `strends`/`strcontains` 0,00%; `listbench47` `107 → 108 ms` (+0,93%, 1 ms); `showbench46` `364 → 367 ms` (+0,82%, 3 ms layout); `pushbench` `79 → 78 ms` (−1,27%, 1 ms); `setaddbench` `40 → 39 ms` (−2,50%, 1 ms); `mapinsbench` `70 → 67 ms` (−4,29%, 3 ms); `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1700** (`VD-1202`, `ADR-120`): code/test `st1700_str_replace_nhanh`; `vis-interp --lib` 35/35, clippy `-D warnings` PASS.
- **ST-1701**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.88-replace-0.89.md`, static web feature `v0.89.0`; API giữ 665/35.
- **ST-1702**: bump `0.89.0`, cache `0.89.0+v089-2026-12-26-0.89-str-replace-fast-path` + khoá `6a9378942837e881b31dac0e3b89d30905f519266fa3da59a39441d8ae40d1cd`, Pre-Freeze trên `37ba22aa6`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `37ba22aa6`**: gate --fast PASS (`gate-tag.log` `5abf0262…`); clippy PASS (`dac6c873…`); vis-diff 100k `lech=0` (`d60717cb…`); workspace PASS 6004 test-result/0 failed (`867c0217…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.747.219 B` → strip `4.016.834 B`, gzip-9 `1.397.730 B`, search-index `3.662.489 B` 315 tài liệu (`a3f2eec8…`); self-test asset PASS (`fa4b112f…`).
- **3-OS full**: macOS `mps` PASS 5970/5970 (2 slow, 3 skipped), tests 216,2 s (toàn cổng 575,2 s; `gate-macos-full.log` `a2aac7df…`); Windows `psvn` PASS (`gate-windows-full.log` `d65b5721…`), không flake; Linux local.
- **Soak 10/10** PASS 1008 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `9d340372…`, `soak-10-stdout.log` `be00c48c…`). **Fuzz ngắn** parser 60 s 7.717.671 ca / 174.414.806 token, lex 30 s 3.154.944 ca / 56.798.564 token, HTTP 60 s 18.427.130 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.89.0` object `af44c21a43918690b5b3f914c4131940e30a58b5` trỏ `37ba22aa6`; 14 asset ký Ed25519 (`release-assets.log` `6ff625ad…`, `SHA256SUMS` `481632cac2cb203cedd1ee8ecc571a3197b15731393397e7e02b13225c8b5e41`, `channel-stable.json` `6d6bb1c7…`, `.sig` `2e287fb4…`); `sha256sum -c` PASS 13/13; `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T23:16:22Z`; tải lại 14 asset verify 13/13 (`dl-verify.log` `979d1713…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.89.0`, `strreplace.vis` → `1900000` 58 ms (`live-release-e2e.log` `44565ab3…`).
- **Web**: deploy `build-20261228081651` (`web-deploy.log` `923a9903…`), live check PASS (`web-live-check-0890.log` `7bb01f34…`): 5 ngữ home 200/23 chỗ `0.89.0`/0 chỗ `0.88.0`, reference 5 ngữ `ViScript 0.89.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `a65e6f2c…` 4.016.834 B và search-index `3.662.489 B` sha `70ce94d9…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `str.replace_n`/`str.splitn`/`str.repeat`, `map.remove`/`merge`, `list.sort`/`unique`/`dedup`/`flatten`, … hay args/named khác; tái chứng minh phụ dao động ±1–4 ms/0,00% (`collops` −2,94% 2 ms, `strmisc` −1,04% 1 ms, `strsplit` +1,13% 2 ms, `strlookup` −0,89% 2 ms, `listmap` −1,14% 2 ms, `bytesops` −1,35% 1 ms, `strparse` +2,01% 3 ms, `strupplow` −1,89% 1 ms, `strtrims` +2,22% 1 ms, `strstarts` −1,82% 1 ms, `listbench47` +0,93% 1 ms, `showbench46` +0,82% 3 ms layout, `pushbench` −1,27% 1 ms, `setaddbench` −2,50% 1 ms, `mapinsbench` −4,29% 3 ms) — báo cáo thật; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_str.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-120-str-replace-fast-path.md`; `docs/vi/nang-cap-0.88-replace-0.89.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
