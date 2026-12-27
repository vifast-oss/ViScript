<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R262: `v0.72.0` — kiến trúc & hiệu năng đường nhanh `set.add(v)`/`set.remove(v)` một đối số

- **Round:** R262 (nối R261)
- **Mốc mã**: `[ST-00]` `VD-1168`/`ADR-103`, `QUEUE ST-1649..ST-1651`; `5d8ab1bb2` (code); `cab1ecd3f` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.71-set-add-0.72.md`, static web); `2a6e01fa2`, `f638430d3`, `f638430d3bb35ce52d8793e35dc74391708cb6a2` (`ST-1651` chuẩn bị + chốt phát hành = tag `v0.72.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.72.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1168`/`VD-1169`): tag annotated `v0.72.0` object `b4c77cf1fa32e41f8af4b4bacc54877dcfb3586c` trỏ `f638430d3bb35ce52d8793e35dc74391708cb6a2`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `093f597843830c911ac4193cb566ae730f7a96e9ccb9df4ebd0999d61f2b1065`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227175503` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `#[inline(never)] set_add_remove_nhanh` cho `set.add(v)`/`set.remove(v)` một đối số — eval arg một lần → `tach_o` đúng thứ tự khi `gan` khớp → `Rc::make_mut` insert/remove, fallback arity/named/recv khác; test mới `st1649_set_add_remove_nhanh`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.71.0` vs B=refactor, log `ab-setadd.log` `54118bef…`): `setaddbench` `41 → 37 ms` (−9,76%, `200000`); `setrmbench` `47 → 39 ms` (−17,02%, `0`); `pushbench` `76 → 76 ms` (0,00%, `500000`); `listbench47` `111 → 110 ms` (−0,90%, 1 ms, `731224000`); `showbench46` `357 → 362 ms` (+1,40%, 5 ms layout — báo cáo thật, `29888890`); `opt-bench` `23 → 23 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1649** (`VD-1168`, `ADR-103`): helper `set_add_remove_nhanh`, `tach_o` đúng thứ tự + CoW + test; `vis-interp --lib` 19/19, clippy PASS.
- **ST-1650**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.71-set-add-0.72.md`, static web feature `v0.72.0`; API giữ 665/35.
- **ST-1651**: bump `0.72.0`, cache `0.72.0+v072-2026-12-26-0.72-set-add-remove-fast-path` + khoá ghim `2f057f66dde3aca13313915aaffc121ebf66d1b4e418d35f6c443d11e09b2deb`, Pre-Freeze trên `f638430d3`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `f638430d3`**: gate --fast PASS (`gate-tag.log` `19a608ac…`); clippy PASS (`fa894f16…`); vis-diff 100k `lech=0` (`5f0976fe…`); workspace PASS (`bc2233bb…`); targets PASS (`a78c20d5…`); web-build PASS (`c1e7f03d…`: wasm 7f0587a6… thô 4.729.960 B → strip 3.999.287 B, gzip-9 1.391.892 B, search-index 3.447.611 B 281 tài liệu sha 521edf66…); self-test PASS (`157f7cdf…`).
- **3-OS full**: macOS `mps` PASS 5953/5953 (3 skipped), 228,3 s (`gate-macos-full.log` `375cd4e5…`); Windows `psvn` PASS (`gate-windows-full.log` `b6797e3a…`); Linux local.
- **Soak 10/10** PASS 1022 s (`soak-10.log` `3e9b49d1…`, `soak-10-stdout.log` `5a848610…`); lần đầu gate-1 gặp 1 flake `http_server::resp_bytes_nhi_phan_parity_hai_engine` dưới tải (`soak-10-fail1.log` `1a19f607…` giữ lại), isolated 3/3 PASS (`flake-http-server-isolated.log` `deb6bf1f…`), chạy lại sạch 10/10. **Fuzz ngắn** parser 60 s 7.669.992 ca / 173.337.321 token, lex 30 s 3.106.304 ca / 55.921.614 token, HTTP 60 s 18.504.312 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.72.0` object `b4c77cf1fa32e41f8af4b4bacc54877dcfb3586c` trỏ `f638430d3`; 14 asset ký Ed25519 (`release-assets.log` `56d081e3…`, `SHA256SUMS` `093f597843830c911ac4193cb566ae730f7a96e9ccb9df4ebd0999d61f2b1065`, `channel-stable.json` `65827780…`, `.sig` `95166b7f…`); `sha256sum -c` PASS 13/13 (`release-check.log` `74aaf276…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T08:54:44Z` (`gh-release-create.log` `4ab668fd…`), tải lại verify 13/13 (`dl-verify.log` `74aaf276…`), E2E live `visup/vis 0.72.0` + `setaddbench` → `200000` (39 ms), `setrmbench` → `0` (42 ms) (`live-release-e2e.log` `a73e6745…`).
- **Web**: deploy `build-20261227175503` (`web-deploy.log` `985c960c…`), live check PASS (`web-live-check-0720.log` `dc82c517…`): 5 ngữ home 200/23 chỗ `0.72.0`/0 chỗ `0.71.0`, reference 5 ngữ `ViScript 0.72.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `7f0587a6…`/search-index `3.447.611 B` sha `521edf66…` khớp local, `/docs/nang-cap-0.71-set-add-0.72` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `map.insert/remove/merge` hay `set.add/remove` nhiều đối số/named; `showbench46` +1,40% (5 ms layout) báo cáo thật; chưa cache literal; non-goal `v0.71.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-103-set-add-remove-fast-path.md`; `docs/vi/nang-cap-0.71-set-add-0.72.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.72.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
