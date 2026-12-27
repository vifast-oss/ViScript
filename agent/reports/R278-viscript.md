<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R278: `v0.88.0` — kiến trúc & hiệu năng đường nhanh không đối số `map`/`list`/`bytes`

- **Round:** R278 (nối R277)
- **Mốc mã**: `[ST-00]` `VD-1200`/`ADR-119`, `QUEUE ST-1697..ST-1699`; `ae44721f5` (code); `19bf614f6` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.87-coll-0.88.md`, static web); `2fd85e2eb`, `35797d29c`, `8c6b371d5` (`ST-1699` chuẩn bị + chốt phát hành = tag `v0.88.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.88.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1200`/`VD-1201`): tag annotated `v0.88.0` object `447f4d566c4c0dd3cc3376f44babe2a627654f35` trỏ `35797d29c74ef72d2f76a8f6abf7e38624040a8c`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `5b5aa62cfe678306fc275e0c331da651e010af20bfd8f5bcf52c10e7b2a78075`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228073502` + live check PASS.

## 1. Bối cảnh & phạm vi

- Thêm helper `coll_nhanh` (`goi_ham_coll.rs`, gọi từ `eval_call`) cho `map.keys`/`map.values` (thứ tự chèn), `list.reverse` (CoW, list gốc không đổi), `bytes.hex`/`bytes.list`/`bytes.reverse`; receiver/tên khác rơi `builtin::method` giữ trap; test `st1697_coll_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.87.0` vs B=`v0.88.0`, log `ab-coll.log` `ca3e69f3…`): `collops` `137 → 68 ms` (−50,36%, `2600000`); `strmisc` `96 → 97 ms` (+1,04%, 1 ms); `strsplit` `177 → 175 ms` (−1,13%, 2 ms); `strlookup` `221 → 224 ms` (+1,36%, 3 ms); `listmap` `176 → 173 ms` (−1,70%, 3 ms); `bytesidx` `107 → 110 ms` (+2,80%, 3 ms); `bytesops` `73 → 74 ms` (+1,37%, 1 ms); `strparse` `145 → 147 ms` (+1,38%, 2 ms); `strmeta` `43 → 44 ms` (+2,33%, 1 ms); `strupplow` `52 → 53 ms` (+1,92%, 1 ms); `strtrims` `46 → 45 ms` (−2,17%, 1 ms); `strpreds`/`strascii` 0,00%; `strstarts` `55 → 54 ms` (−1,82%, 1 ms); `strends` `56 → 55 ms` (−1,79%, 1 ms); `strcontains` `97 → 94 ms` (−3,09%, 3 ms); `listbench47` `108 → 107 ms` (−0,93%, 1 ms); `showbench46` `363 → 355 ms` (−2,20%, 8 ms layout); `pushbench` `76 → 79 ms` (+3,95%, 3 ms); `setaddbench` `39 → 40 ms` (+2,56%, 1 ms); `mapinsbench` `67 → 69 ms` (+2,99%, 2 ms); `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1697** (`VD-1200`, `ADR-119`): code/test `st1697_coll_nhanh`; `vis-interp --lib` 34/34, clippy `-D warnings` PASS.
- **ST-1698**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.87-coll-0.88.md`, static web feature `v0.88.0`; API giữ 665/35.
- **ST-1699**: bump `0.88.0`, cache `0.88.0+v088-2026-12-26-0.88-coll-no-arg-fast-path` + khoá `f666836e1d30b94d9f33cc7a4782da2fb6b4fd9d5414ce95a68ca6a1036301da`, Pre-Freeze trên `35797d29c`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `35797d29c`**: gate --fast PASS (`gate-tag.log` `eaa833d4…`); clippy PASS (`89648f7b…`); vis-diff 100k `lech=0` (`211236c5…`); workspace PASS 6003 test-result/0 failed (`6586f16b…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.745.738 B` → strip `4.015.062 B`, gzip-9 `1.396.901 B`, search-index `3.648.461 B` 313 tài liệu (`b4279d16…`); self-test asset PASS (`6fa54de8…`).
- **3-OS full**: macOS `mps` PASS 5969/5969 (2 slow, 3 skipped), tests 210,1 s (`gate-macos-full.log` `cf30c1cc…`). Windows `psvn`: lần 1 `gate-windows-full-fail1.log` (`abeb4054…`) đĩa C: đầy (`os error 112`) do `target/debug/build` tích luỹ; lần 2 `gate-windows-full-fail2.log` (`065daf48…`) `vis-targets core` lỗi `E0463 can't find crate vis_runtime` do artifact debug cũ ở đĩa đầy; dọn `target/debug` (127G trống) rồi `gate-windows-full-rerun2.log` (`85c92872…`) sạch PASS. Linux local.
- **Soak 10/10** PASS 1014 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `dccc249a…`, `soak-10-stdout.log` `7bd885eb…`). **Fuzz ngắn** parser 60 s 7.729.123 ca / 174.672.207 token, lex 30 s 3.097.856 ca / 55.769.987 token, HTTP 60 s 18.608.768 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.88.0` object `447f4d566c4c0dd3cc3376f44babe2a627654f35` trỏ `35797d29c`; 14 asset ký Ed25519 (`release-assets.log` `c6b23f45…`, `SHA256SUMS` `5b5aa62cfe678306fc275e0c331da651e010af20bfd8f5bcf52c10e7b2a78075`, `channel-stable.json` `b43df07c…`, `.sig` `04651c9c…`); `sha256sum -c` PASS 13/13; `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T22:34:34Z`; tải lại 14 asset verify 13/13 (`dl-verify.log` `ff07ad2a…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.88.0`, `collops.vis` → `2600000` 71 ms (`live-release-e2e.log` `583f9931…`).
- **Web**: deploy `build-20261228073502` (`web-deploy.log` `79dd2477…`), live check PASS (`web-live-check-0880.log` `7c851cf1…`): 5 ngữ home 200/23 chỗ `0.88.0`/0 chỗ `0.87.0`, reference 5 ngữ `ViScript 0.88.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `84266a3a…` 4.015.062 B và search-index `3.648.461 B` sha `cff114d9…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `map.remove`/`merge`, `list.sort`/`unique`/`dedup`/`flatten`, `str.replace`/`splitn`/`repeat`, … hay args/named khác; tái chứng minh phụ dao động ±1–8 ms/0,00% (`strmisc` +1,04% 1 ms, `strsplit` −1,13% 2 ms, `strlookup` +1,36% 3 ms, `listmap` −1,70% 3 ms, `bytesidx` +2,80% 3 ms, `bytesops` +1,37% 1 ms, `strparse` +1,38% 2 ms, `strmeta` +2,33% 1 ms, `strupplow` +1,92% 1 ms, `strtrims` −2,17% 1 ms, `strstarts` −1,82% 1 ms, `strends` −1,79% 1 ms, `strcontains` −3,09% 3 ms, `listbench47` −0,93% 1 ms, `showbench46` −2,20% 8 ms layout, `pushbench` +3,95% 3 ms, `setaddbench` +2,56% 1 ms, `mapinsbench` +2,99% 2 ms) — báo cáo thật; lỗi Windows fail1/fail2 đã giữ log + rerun sạch; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_coll.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-119-coll-no-arg-fast-path.md`; `docs/vi/nang-cap-0.87-coll-0.88.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
