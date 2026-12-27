<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R276: `v0.86.0` — kiến trúc & hiệu năng mở rộng đường nhanh `str` một đối số

- **Round:** R276 (nối R275)
- **Mốc mã**: `[ST-00]` `VD-1196`/`ADR-117`, `QUEUE ST-1691..ST-1693`; `66b7ba634` (code); `594606e13` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.85-split-0.86.md`, static web); `86b50b35c`, `3d54cb7a4`, `e10291eb6` (`ST-1693` chuẩn bị + chốt phát hành = tag `v0.86.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.86.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1196`/`VD-1197`): tag annotated `v0.86.0` object `70978fe5db520fa83b6cab3e000087474803c599` trỏ `3d54cb7a4f873151e76b715e3cef76b3e64f28d7`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `599038408d6dc784a160dcfe53acdb6c4f67bfef1553ae2ddf261768571a80a5`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261228054414` + live check PASS.

## 1. Bối cảnh & phạm vi

- `str_nhanh` (`goi_ham_str.rs`, gọi từ `eval_call`) thêm 5 nhánh: `remove_prefix`/`remove_suffix` (không khớp/rỗng ⇒ nguyên chuỗi), `split_once`/`rsplit_once` (`Option[list[str]]` đúng 2 phần, sep rỗng đúng Rust), `matches` (`list[str]` không chồng lấn, needle rỗng ⇒ len_scalar+1) — eval arg một lần, bỏ hai `format!` R5c + `Vec` args + dispatch; test `st1691_str_split_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.85.0` vs B=`v0.86.0`, log `ab-strsplit.log` `1569d436…`): `strsplit` `281 → 174 ms` (−38,08%, `2500000`); `strlookup` 0,00%; `listmap` `171 → 168 ms` (−1,75%, 3 ms); `bytesidx` `107 → 106 ms` (−0,93%, 1 ms); `bytesops` `73 → 74 ms` (+1,37%, 1 ms); `strparse` `146 → 143 ms` (−2,05%, 3 ms); `strmeta` `43 → 42 ms` (−2,33%, 1 ms); `strupplow`/`strtrims`/`strpreds` 0,00%; `strascii` `46 → 47 ms` (+2,17%, 1 ms); `strstarts` 0,00%; `strends` `57 → 60 ms` (+5,26%, 3 ms); `strcontains` 0,00%; `listbench47` `107 → 106 ms` (−0,93%, 1 ms); `showbench46` `352 → 354 ms` (+0,57%, 2 ms layout); `pushbench` `78 → 79 ms` (+1,28%, 1 ms); `setaddbench` 0,00%; `mapinsbench` `65 → 66 ms` (+1,54%, 1 ms); `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1691** (`VD-1196`, `ADR-117`): code/test `st1691_str_split_nhanh`; `vis-interp --lib` 32/32, clippy `-D warnings` PASS.
- **ST-1692**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.85-split-0.86.md`, static web feature `v0.86.0`; API giữ 665/35.
- **ST-1693**: bump `0.86.0`, cache `0.86.0+v086-2026-12-26-0.86-str-split-remove-fast-path` + khoá `d89b52e51e45ca59fe13ca37573ebeb49eb747d3b20cc1c7ccb4f5d75eca7c83`, Pre-Freeze trên `3d54cb7a4`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `3d54cb7a4`**: gate --fast PASS (`gate-tag.log` `f9394446…`); clippy PASS (`cfd5c284…`); vis-diff 100k `lech=0` (`d564bb2c…`); workspace PASS 6001 test-result/0 failed (`acdc7c95…`); targets PASS (`a78c20d5…`); web-build PASS wasm thô `4.743.189 B` → strip `4.010.849 B`, gzip-9 `1.395.940 B`, search-index `3.620.416 B` 309 tài liệu (`2cb1a283…`); self-test asset PASS (`239d72e3…`).
- **3-OS full**: Windows `psvn` PASS (`gate-windows-full.log` `3d9f9718…`). macOS `mps` lần 4 sạch PASS 5967/5967 (2 slow, 3 skipped), tests 202,9 s (toàn cổng 511,3 s; `gate-macos-full-rerun3.log` `b7506c6a…`) sau 3 lần lỗi hạ tầng/flake được ghi log riêng: lần 1 (`75c1dc32…`) do `build-remote86.sh` chạy song song xoá `target/gate-macos`; lần 2 (`a44102c5…`) `st949_publish_tmp_song_duoc_giu` gặp tmp pid 80156 cũ còn store read-only; lần 3 (`5a20fe96…`) SIGKILL `vis-up store::tests::st1113_copy_dir_recursive_chan_tran_tep_va_tong_byte`, isolated 3/3 PASS; clean tmp stale rồi lần 4 sạch; Linux local.
- **Soak 10/10** PASS 1017 s chạy sạch ngay lần đầu, không flake (`soak-10.log` `a56b3a8b…`, `soak-10-stdout.log` `9e0b9d3b…`). **Fuzz ngắn** parser 60 s 7.702.763 ca / 174.075.922 token, lex 30 s 3.150.848 ca / 56.724.830 token, HTTP 60 s 18.412.068 ca — 0 vi phạm (`fuzz-parse-60s.log`, `fuzz-lex-30s.log`, `fuzz-http-60s.log`).
- **Asset & Release**: tag `v0.86.0` object `70978fe5db520fa83b6cab3e000087474803c599` trỏ `3d54cb7a4`; 14 asset ký Ed25519 (`release-assets.log` `83ea2338…`, `SHA256SUMS` `599038408d6dc784a160dcfe53acdb6c4f67bfef1553ae2ddf261768571a80a5`, `channel-stable.json` `c866e148…`, `.sig` `a19d119c…`); `sha256sum -c` PASS 13/13 (`release-check.log`); `gh release create --latest --verify-tag` PASS `publishedAt 2026-12-27T20:43:48Z` (`gh-release-create.log` `3c2e3486…`); tải lại 14 asset verify 13/13 (`dl-verify.log` `266a01d1…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.86.0`, `strsplit.vis` → `2500000` 185 ms (`live-release-e2e.log` `e73639b9…`).
- **Web**: deploy `build-20261228054414` (`web-deploy.log` `ef20abe7…`), live check PASS (`web-live-check-0860.log` `66260949…`): 5 ngữ home 200/23 chỗ `0.86.0`/0 chỗ `0.85.0`, reference 5 ngữ `ViScript 0.86.0 (phát hành 2026-12-26)`/`665x8=True`/`std/time`, `/healthz {"ok":true}`, wasm `ee4a6b4f…` 4.010.849 B và search-index `3.620.416 B` sha `b4b110f6…` khớp local; 13 trang 200; redirect en/ko 302.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`/`str.replace`/`str.trim_matches`, `list.sort`, `map.keys`, …) hay args/named khác; tái chứng minh phụ dao động ±1–3 ms/0,00% (`strlookup` 0,00%, `listmap` −1,75% 3 ms, `bytesidx` −0,93% 1 ms, `bytesops` +1,37% 1 ms, `strparse` −2,05% 3 ms, `strmeta` −2,33% 1 ms, `strascii` +2,17% 1 ms, `strends` +5,26% 3 ms, `listbench47` −0,93% 1 ms, `showbench46` +0,57% 2 ms layout, `pushbench` +1,28% 1 ms, `mapinsbench` +1,54% 1 ms) — báo cáo thật; lỗi hạ tầng/flake macOS đã ghi log fail1/fail2/fail3 + isolate 3/3; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS, fuzz dài 2–8h tham chiếu mã 0.16 (R206).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-interp/src/interp/goi_ham_str.rs`; `crates/vis-interp/src/interp/goi_ham_tests.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-117-str-split-remove-fast-path.md`; `docs/vi/nang-cap-0.85-split-0.86.md`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; README/docs overview/static web 5 ngữ.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
