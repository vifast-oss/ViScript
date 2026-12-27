<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R277: `v0.87.0` — kiến trúc & hiệu năng gom đường nhanh `str` vào `goi_ham_str.rs`, thêm `split`/`trim*_matches`/`lines`/`split_whitespace`

- **Round:** R277 (nối R276)
- **Mốc mã**: `[ST-00]` `VD-1198`/`ADR-118`, `QUEUE ST-1694..ST-1696`; `6f7c92da3` (code); `e0c48380c` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.86-misc-0.87.md`, static web); `8d42e5d1c`, `e02362f6d`, `97ad9a5cd` (`ST-1696` chuẩn bị + chốt phát hành = tag `v0.87.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.87.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1198`/`VD-1199`): tag annotated `v0.87.0` object `437a1a94aca6657b006b50a6bd908c807a528d7c` trỏ `e02362f6d5e42287dc197b6adb5e4a39895ef6ce`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `ef3feba0acfd4d74a02f5c67f1afc022d08999e1ffc5c8380b8430fee71bf351`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228062913` + live check PASS.

## 1. Bối cảnh & phạm vi

- Gom 5 helper `str_*_nhanh` từ `goi_ham.rs` sang `goi_ham_str.rs` (`goi_ham.rs` 884 dòng, `goi_ham_str.rs` 207 dòng); `str_nhanh` thêm `split` (sep rỗng ⇒ tách scalar không sinh phần rỗng đầu, đúng VS), `trim_matches`/`trim_start_matches`/`trim_end_matches` (tập scalar, đúng VS); `str_meta_nhanh` thêm `lines`/`split_whitespace`; test `st1694_str_split_trim_matches_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.86.0` vs B=`v0.87.0`, log `ab-strmisc.log` `8c5fe2f2…`): `strmisc` `204 → 97 ms` (−52,45%, `1900000`); `strsplit` `172 → 177 ms` (+2,91%, 5 ms); `strlookup` `234 → 239 ms` (+2,14%, 5 ms); `listmap` `168 → 172 ms` (+2,38%, 4 ms); `bytesidx` `106 → 107 ms` (+0,94%, 1 ms); `bytesops` `74 → 73 ms` (−1,35%, 1 ms); `strparse` `143 → 146 ms` (+2,10%, 3 ms); `strmeta` `45 → 44 ms` (−2,22%, 1 ms); `strupplow`/`strtrims`/`strpreds`/`strascii`/`strstarts`/`strends` 0,00%; `strcontains` `92 → 93 ms` (+1,09%, 1 ms); `listbench47` 0,00%; `showbench46` `361 → 357 ms` (−1,11%, 4 ms layout); `pushbench` `81 → 82 ms` (+1,23%, 1 ms); `setaddbench`/`mapinsbench`/`mapbench` 0,00%; `opt-bench` `24 → 23 ms` (−4,17%, 1 ms); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1694** (`VD-1198`, `ADR-118`): code/test `st1694_str_split_trim_matches_nhanh`; `vis-interp --lib` 33/33, clippy `-D warnings` PASS.
- **ST-1695**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.86-misc-0.87.md`, static web feature `v0.87.0`; API giữ 665/35.
- **ST-1696**: bump `0.87.0`, cache `0.87.0+v087-2026-12-26-0.87-str-misc-fast-path` + khoá `99e1566922156b0ba9c2b19c28c63a84326a742a445dfe86edc0558401001bfb`, Pre-Freeze trên `e02362f6d`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `e02362f6d`**: `gate --fast` lần 1 flake `http_server::resp_bytes_nhi_phan_parity_hai_engine` (`gate-tag-fail1.log` `b963c2ff…`), isolated 3/3 PASS (`gate-tag-flake-isolate.log` `6574a4d5…`), rerun sạch PASS (`gate-tag-rerun.log` `246c43fd…`); clippy PASS (`a4f7757d…`); vis-diff 100k `lech=0` (`e72384f9…`); workspace PASS 6002 test-result/0 failed (`f3b50537…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.747.365 B` → strip `4.013.894 B`, gzip-9 `1.396.657 B`, search-index `3.634.160 B` 311 tài liệu (`4f4b0259…`); self-test asset PASS (`61bf7e07…`).
- **3-OS full**: macOS `mps` PASS 5968/5968 (2 slow, 3 skipped), tests 208,7 s (toàn cổng 560,2 s; `gate-macos-full.log` `172eee3a…`); Windows `psvn` PASS (`gate-windows-full.log` `7e8f2447…`); Linux local.
- **Soak 10/10** PASS 1009 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `17fdda51…`, `soak-10-stdout.log` `dcd1222d…`). **Fuzz ngắn** parser 60 s 7.751.903 ca / 175.185.648 token, lex 30 s 3.063.808 ca / 55.155.686 token, HTTP 60 s 18.560.230 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.87.0` object `437a1a94aca6657b006b50a6bd908c807a528d7c` trỏ `e02362f6d`; 14 asset ký Ed25519 (`release-assets.log` `1fd6ffa2…`, `SHA256SUMS` `ef3feba0acfd4d74a02f5c67f1afc022d08999e1ffc5c8380b8430fee71bf351`, `channel-stable.json` `9d25248b…`, `.sig` `ceb6dd37…`); `sha256sum -c` PASS 13/13 (`release-check.log`); `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T21:28:47Z` (`gh-release-create.log` `aab4542a…`); tải lại 14 asset verify 13/13 (`dl-verify.log` `6b4a0955…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.87.0`, `strmisc.vis` → `1900000` 100 ms (`live-release-e2e.log` `37e16e1c…`).
- **Web**: deploy `build-20261228062913` (`web-deploy.log` `543a5e56…`), live check PASS (`web-live-check-0870.log` `9f400644…`): 5 ngữ home 200/23 chỗ `0.87.0`/0 chỗ `0.86.0`, reference 5 ngữ `ViScript 0.87.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `393e4af5…` 4.013.894 B và search-index `3.634.160 B` sha `64938efc…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `str.replace`/`str.splitn`/`str.repeat`, `list.sort`, `map.keys`, … hay args/named khác; tái chứng minh phụ dao động ±1–5 ms (`strsplit` +2,91% 5 ms, `strlookup` +2,14% 5 ms, `listmap` +2,38% 4 ms, `bytesidx` +0,94% 1 ms, `bytesops` −1,35% 1 ms, `strparse` +2,10% 3 ms, `strmeta` −2,22% 1 ms, `strcontains` +1,09% 1 ms, `showbench46` −1,11% 4 ms layout, `pushbench` +1,23% 1 ms, `opt-bench` −4,17% 1 ms) — báo cáo thật; flake gate lần 1 đã giữ log đỏ + isolate 3/3 + rerun sạch; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_str.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-118-str-split-trim-matches-fast-path.md`; `docs/vi/nang-cap-0.86-misc-0.87.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
