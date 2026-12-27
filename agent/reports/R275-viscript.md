<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R275: `v0.85.0` — kiến trúc & hiệu năng mở rộng đường nhanh `str` một đối số

- **Round:** R275 (nối R274)
- **Mốc mã**: `[ST-00]` `VD-1194`/`ADR-116`, `QUEUE ST-1688..ST-1690`; `0bc5aecbd` (code); `6555c592b` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.84-str-0.85.md`, static web); `2fc384aca`, `bf7c0e17a`, `2a6539f25` (`ST-1690` chuẩn bị + chốt phát hành = tag `v0.85.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.85.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1194`/`VD-1195`): tag annotated `v0.85.0` object `1a6143b20d2464b367c108416fbe17465f56cddf` trỏ `bf7c0e17aa0b19495e525387d6c9415fd18ffae1`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `564260b2e1d9087669561fa3c222a2bdfce80eb436f52954655d1a1419e25abb`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228050124` + live check PASS.

## 1. Bối cảnh & phạm vi

- Tách `str_contains_nhanh` khỏi `goi_ham.rs` sang `goi_ham_str.rs` thành `str_nhanh` cho `contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` — eval arg một lần, `find`/`rfind` vị trí scalar Unicode `Option[int]` (needle rỗng ⇒ Some(0)/len_scalar), `count` không chồng lấn, `strip_*` ⇒ `Option[str]`; test `st1688_str_find_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.84.0` vs B=`v0.85.0`, log `ab-str.log` `47fd7ba4…`): `strlookup` `330 → 216 ms` (−34,55%, `2300000`); `listmap` `185 → 182 ms` (−1,62%, 3 ms); `bytesidx` `116 → 115 ms` (−0,86%, 1 ms); `bytesops` 0,00%; `strparse` 0,00%; `strmeta` `48 → 46 ms` (−4,17%, 2 ms); `strupplow` `51 → 50 ms` (−1,96%, 1 ms); `strtrims` `45 → 44 ms` (−2,22%, 1 ms); `strpreds`/`strascii` 0,00%; `strstarts` `54 → 55 ms` (+1,85%, 1 ms); `strends` 0,00%; `strcontains` `91 → 92 ms` (+1,10%, 1 ms); `listbench47` `107 → 106 ms` (−0,93%, 1 ms); `showbench46` `360 → 354 ms` (−1,67%, 6 ms layout); `pushbench`/`setaddbench` 0,00%; `mapinsbench` `67 → 66 ms` (−1,49%, 1 ms); `opt-bench` `26 → 25 ms` (−3,85%, 1 ms); `mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1688** (`VD-1194`, `ADR-116`): code/test `st1688_str_find_nhanh`; `vis-interp --lib` 31/31, clippy `-D warnings` PASS.
- **ST-1689**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.84-str-0.85.md`, static web feature `v0.85.0`; API giữ 665/35.
- **ST-1690**: bump `0.85.0`, cache `0.85.0+v085-2026-12-26-0.85-str-find-strip-fast-path` + khoá `05807dcbea2e5923c6b03d2480fb825d2a7d0cb5a329e46350bad7985d783d50`, Pre-Freeze trên `bf7c0e17a`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `bf7c0e17a`**: gate --fast PASS (`gate-tag.log` `b8550852…`); clippy PASS (`7e066aff…`); vis-diff 100k `lech=0` (`0c144b93…`); workspace PASS 6000 test-result/0 failed (`f316b098…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.740.514 B` → strip `4.008.762 B`, gzip-9 `1.394.439 B`, search-index `3.606.596 B` 307 tài liệu (`374149ea…`); self-test asset PASS (`30467486…`).
- **3-OS full**: macOS `mps` PASS 5966/5966 (2 slow, 3 skipped), 208,8 s (`gate-macos-full.log` `2370b429…`); Windows `psvn` PASS (`gate-windows-full.log` `e53232f0…`); Linux local.
- **Soak 10/10** PASS 1015 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `199f87dd…`, `soak-10-stdout.log` `5aa95030…`). **Fuzz ngắn** parser 60 s 7.504.929 ca / 169.611.890 token, lex 30 s 3.104.256 ca / 55.884.631 token, HTTP 60 s 17.990.102 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.85.0` object `1a6143b20d2464b367c108416fbe17465f56cddf` trỏ `bf7c0e17a`; 14 asset ký Ed25519 (`release-assets.log` `20132aff…`, `SHA256SUMS` `564260b2e1d9087669561fa3c222a2bdfce80eb436f52954655d1a1419e25abb`, `channel-stable.json` `49f49f68…`, `.sig` `6ac1c69f…`); `sha256sum -c` PASS 13/13 (`release-check.log`); `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T20:00:57Z` (`gh-release-create.log` `48019636…`); tải lại 14 asset verify 13/13 (`dl-verify.log` `d467d96d…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.85.0`, `strlookup.vis` → `2300000` 225 ms (`live-release-e2e.log` `566f9b6d…`).
- **Web**: deploy `build-20261228050124` (`web-deploy.log` `65c1f07a…`), live check PASS (`web-live-check-0850.log` `84bb5957…`): 5 ngữ home 200/23 chỗ `0.85.0`/0 chỗ `0.84.0`, reference 5 ngữ `ViScript 0.85.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `e70ff6f4…` 4.008.762 B và search-index `3.606.596 B` sha `61dc54cb…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`/`str.replace`/`str.trim_matches`, `list.sort`, `map.keys`, …) hay args/named khác; tái chứng minh phụ dao động ±1–6 ms/0,00% (`listmap` −1,62% 3 ms, `bytesidx` −0,86% 1 ms, `strmeta` −4,17% 2 ms, `strupplow` −1,96% 1 ms, `strtrims` −2,22% 1 ms, `strstarts` +1,85% 1 ms, `strcontains` +1,10% 1 ms, `listbench47` −0,93% 1 ms, `showbench46` −1,67% 6 ms layout, `mapinsbench` −1,49% 1 ms, `opt-bench` −3,85% 1 ms) — báo cáo thật; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_str.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-116-str-find-strip-fast-path.md`; `docs/vi/nang-cap-0.84-str-0.85.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
