<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R263: `v0.73.0` — kiến trúc & hiệu năng tra `sig_of(std/*)` O(1) qua `StdId::from_name`

- **Round:** R263 (nối R262)
- **Mốc mã**: `[ST-00]` `VD-1170`/`ADR-104`, `QUEUE ST-1652..ST-1654`; `8c89b63f5` (code); `5f7ac1119` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.72-std-lookup-0.73.md`, static web); `9885caf8a`, `62ad92ed2`, `62ad92ed2ac188cdac061e9913240c11fdfc6215` (`ST-1654` chuẩn bị + chốt phát hành = tag `v0.73.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.73.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1170`/`VD-1171`): tag annotated `v0.73.0` object `da6536fa059e7c9901bd292bf34072a5b30ecc90` trỏ `62ad92ed2ac188cdac061e9913240c11fdfc6215`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `f5203281feb79386af4a3f92bb737d623902a7798c00c53ef6a58f0d569caf3e`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227190828` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-hir/src/stdlib/api.rs`: `sig_of` tra O(1) bằng `StdId::from_name(name).map(|id| &FUNCS[id.index()])` thay `FUNCS.iter().find` quét tuyến tính 665 hàm `std.*`; test mới `st1652_sig_of_tra_nhanh`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.72.0` vs B=refactor, log `ab-sigof.log` `ac0fe676…`): `mapinsbench` `132 → 65 ms` (−50,76%, `200000`); `maprmbench` `162 → 79 ms` (−51,23%, `0`); `setaddbench` `42 → 38 ms` (−9,52%, 4 ms, `200000`); `setrmbench` `50 → 43 ms` (−14,00%, 7 ms, `0`); `listbench47` `108 → 107 ms` (−0,93%, 1 ms, `731224000`); `showbench46` `365 → 359 ms` (−1,64%, 6 ms, `29888890`); `pushbench` `76 → 76 ms` (0,00%, `500000`); `opt-bench` `23 → 23 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1652** (`VD-1170`, `ADR-104`): đổi `sig_of` sang `StdId::from_name` O(1) + test; `vis-hir --lib` 16/16, clippy PASS.
- **ST-1653**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.72-std-lookup-0.73.md`, static web feature `v0.73.0`; API giữ 665/35.
- **ST-1654**: bump `0.73.0`, cache `0.73.0+v073-2026-12-26-0.73-std-sig-lookup-fast` + khoá ghim `6c6ac528843b8dcb402070598c8682e0aaa5e85f12fd224dc91e2460d097371a`, Pre-Freeze trên `62ad92ed2`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `62ad92ed2`**: gate --fast PASS (`gate-tag.log` `712a7db6…`); clippy PASS (`85de8514…`); vis-diff 100k `lech=0` (`a9609145…`); workspace PASS (`54233b63…`); targets PASS (`a78c20d5…`); web-build PASS (`3e92aa70…`: wasm f42d5024… thô 4.729.226 B → strip 3.999.254 B, gzip-9 1.391.770 B, search-index 3.459.683 B 283 tài liệu sha 1b0b7baa…); self-test PASS (`0c189dd2…`).
- **3-OS full**: macOS `mps` PASS 5954/5954 (3 skipped), 226,7 s (`gate-macos-full.log` `0c04aaa2…`); Windows `psvn` lần đầu C: đầy đĩa (os error 112, log `gate-windows-full-fail1.log` `d6d09816…` giữ lại), dọn `target/debug` giải phóng 137G rồi chạy lại full PASS (`gate-windows-full.log` `e8558893…`); Linux local.
- **Soak 10/10** PASS (`soak-10.log` `f4ff631f…`, `soak-10-stdout.log` `6baf0e67…`). **Fuzz ngắn** parser 60 s 7.552.303 ca / 170.682.920 token, lex 30 s 3.099.904 ca / 55.806.510 token, HTTP 60 s 18.493.967 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.73.0` object `da6536fa059e7c9901bd292bf34072a5b30ecc90` trỏ `62ad92ed2`; 14 asset ký Ed25519 (`release-assets.log` `da53ef38…`, `SHA256SUMS` `f5203281feb79386af4a3f92bb737d623902a7798c00c53ef6a58f0d569caf3e`, `channel-stable.json` `e767729c…`, `.sig` `edc6dee7…`); `sha256sum -c` PASS 13/13 (`release-check.log` `9a8df9f2…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T10:08:08Z` (`gh-release-create.log` `041571d8…`), tải lại verify 13/13 (`dl-verify.log` `9a8df9f2…`), E2E live `visup/vis 0.73.0` + `mapinsbench` → `200000`, `maprmbench` → `0` (`live-release-e2e.log` `fdc6cbf7…`).
- **Web**: deploy `build-20261227190828` (`web-deploy.log` `e6c16204…`), live check PASS (`web-live-check-0730.log` `a3b3887f…`): 5 ngữ home 200/23 chỗ `0.73.0`/0 chỗ `0.72.0`, reference 5 ngữ `ViScript 0.73.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `f42d5024…`/search-index `3.459.683 B` sha `1b0b7baa…` khớp local, `/docs/nang-cap-0.72-std-lookup-0.73` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `sig_builtin`/bảng method khác hay các đường không gọi `std/*`; non-goal `v0.72.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-hir/src/stdlib/api.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-104-std-sig-lookup-fast.md`; `docs/vi/nang-cap-0.72-std-lookup-0.73.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.73.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
