<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R264: `v0.74.0` — kiến trúc & hiệu năng đường nhanh `str.contains(sub)` một đối số

- **Round:** R264 (nối R263)
- **Mốc mã**: `[ST-00]` `VD-1172`/`ADR-105`, `QUEUE ST-1655..ST-1657`; `dc35fada0` (code); `94e7ed842` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.73-contains-0.74.md`, static web); `31197a3ed`, `0563d2f2f`, `0563d2f2f0fe7b402cbbb537b3345126da7dd68b` (`ST-1657` chuẩn bị + chốt phát hành = tag `v0.74.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.74.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1172`/`VD-1173`): tag annotated `v0.74.0` object `9c3758b8cead2b02f8691d1692873dfc2df0855e` trỏ `0563d2f2f0fe7b402cbbb537b3345126da7dd68b`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `945a9dbc83c8c771cabadf3aa1956815e6d02ab84cdb60c1f7be78c120ae2248`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227195931` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `#[inline(never)] str_contains_nhanh` cho `str.contains(sub)` một đối số — eval arg một lần, `Bool(s.contains(sub))`, sai kiểu rơi `builtin::method` giữ trap; test mới `st1655_str_contains_nhanh`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.73.0` vs B=refactor, log `ab-contains.log` `7f6ee7dd…` + rerun `ab-contains-show-rerun.log` `f80de1d7…`): `strcontains` `107 → 92 ms` (−14,02%, `500000`); `strupper` `59 → 60 ms` (+1,69%, 1 ms, `300000`); `listbench47` `109 → 109 ms` (0,00%, `731224000`); `showbench46` lần đầu `359 → 382 ms` (+6,41% layout/bimodal — báo cáo thật; rerun `353 → 353 ms` 0,00%, `29888890`); `pushbench` `88 → 88 ms` (0,00%, `500000`); `setaddbench` `44 → 44 ms` (0,00%, `200000`); `setrmbench` `47 → 47 ms` (0,00%, `0`); `mapinsbench` `86 → 77 ms` (−10,47% layout, `200000`); `opt-bench` `27 → 28 ms` (+3,70%, 1 ms — báo cáo thật, `38995450`); `mapbench` `22 → 22 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1655** (`VD-1172`, `ADR-105`): helper `str_contains_nhanh` + test; `vis-interp --lib` 20/20, clippy PASS.
- **ST-1656**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.73-contains-0.74.md`, static web feature `v0.74.0`; API giữ 665/35.
- **ST-1657**: bump `0.74.0`, cache `0.74.0+v074-2026-12-26-0.74-str-contains-fast-path` + khoá ghim `2acc8bfc142a6941b6b17d03ce012d5c1a384ec30b238ce3ee4656e2044311c6`, Pre-Freeze trên `0563d2f2f`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `0563d2f2f`**: gate --fast PASS (`gate-tag.log` `76b59399…`); clippy PASS (`6c9c698f…`); vis-diff 100k `lech=0` (`746d8d0c…`); workspace PASS (`904f3584…`); targets PASS (`a78c20d5…`); web-build PASS (`e9bbea72…`: wasm 3b8adc20… thô 4.720.003 B → strip 3.996.667 B, gzip-9 1.390.770 B, search-index 3.472.140 B 285 tài liệu sha d0231ef1…); self-test PASS (`d21259d8…`).
- **3-OS full**: macOS `mps` PASS 5955/5955 (3 skipped), 220,7 s (`gate-macos-full.log` `61258205…`); Windows `psvn` PASS (`gate-windows-full.log` `ea1ad4aa…`); Linux local.
- **Soak 10/10** PASS (`soak-10.log` `ba4e2988…`, `soak-10-stdout.log` `7e7e2fcb…`). **Fuzz ngắn** parser 60 s 7.693.429 ca / 173.865.466 token, lex 30 s 3.112.448 ca / 56.031.791 token, HTTP 60 s 18.045.301 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.74.0` object `9c3758b8cead2b02f8691d1692873dfc2df0855e` trỏ `0563d2f2f`; 14 asset ký Ed25519 (`release-assets.log` `9b578322…`, `SHA256SUMS` `945a9dbc83c8c771cabadf3aa1956815e6d02ab84cdb60c1f7be78c120ae2248`, `channel-stable.json` `9bd27334…`, `.sig` `bf617bd0…`); `sha256sum -c` PASS 13/13 (`release-check.log` `dd268bc2…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T10:59:12Z` (`gh-release-create.log` `4afa18bc…`), tải lại verify 13/13 (`dl-verify.log` `dd268bc2…`), E2E live `visup/vis 0.74.0` + `strcontains` → `500000` (`live-release-e2e.log` `5aaaa0e6…`).
- **Web**: deploy `build-20261227195931` (`web-deploy.log` `259d270b…`), live check PASS (`web-live-check-0740.log` `9b539dd0…`): 5 ngữ home 200/23 chỗ `0.74.0`/0 chỗ `0.73.0`, reference 5 ngữ `ViScript 0.74.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `3b8adc20…`/search-index `3.472.140 B` sha `d0231ef1…` khớp local, `/docs/nang-cap-0.73-contains-0.74` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các phương thức `str.*` khác hay `bytes`/`list` tương ứng; `showbench46` lần đầu +6,41% (layout/bimodal, rerun 0,00%); `opt-bench` +3,70% (1 ms nhiễu); `mapinsbench` −10,47% layout ngoài phạm vi; non-goal `v0.73.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-105-str-contains-fast-path.md`; `docs/vi/nang-cap-0.73-contains-0.74.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.74.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
