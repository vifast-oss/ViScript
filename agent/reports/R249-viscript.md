<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R249: `v0.59.0` — kiến trúc & hiệu năng đường nhanh so sánh `int op int` + `%` không âm

- **Round:** R249 (nối R248)
- **Mốc mã**: `[ST-00]` `VD-1142`/`ADR-090`, `QUEUE ST-1610..ST-1612`; `b57085543` (code); `035ebdb5f` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.58-len-0.59.md`, static web); `d145e8a1e`, `808889eb1`, `808889eb1c69b41680f6940c26e7a0f8f68dc67f` (`ST-1612` chuẩn bị + chốt phát hành = tag `v0.59.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.59.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1142`/`VD-1143`): tag annotated `v0.59.0` object `e8fdf5cb818c489d70a42911a5855ce658e40a96` trỏ `808889eb1c69b41680f6940c26e7a0f8f68dc67f`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `05209156a801a2d495f17cf8268b9d3dc36b5b5beb5b678c5cd1fcac7043b565`); tải lại verify 13/13 + E2E live PASS; web `build-20261227061229` healthy + live check PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; chỉ tag `v0.59.0`, không tag `1.0.0`; không retag `v0.1.0..v0.58.0`.

## 1. Bối cảnh & phạm vi

- `HExpr::Bin` trả `Bool` trực tiếp cho `Eq/Ne/Lt/Le/Gt/Ge`; `Rem` với `a>=0,b>0` dùng `checked_rem` (khớp `rem_euclid`); âm/0 fallback `builtin::bin` giữ trap; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 2`, 11 cặp xen kẽ A=baseline `v0.58.0` vs B=refactor, log `ab-intcmp-rem.log` `364c5e97…`): `listbench47` `116 → 116 ms` (0,00%, stdout `731224000`), `showbench46` `461 → 460 ms` (−0,22%, `29888890`), `opt-bench` `25 → 25 ms` (0,00%, `38995450`), `mapbench` `25 → 25 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1610** (`VD-1142`, `ADR-090`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, workspace/cli_it PASS.
- **ST-1611**: tài liệu kiến trúc & hiệu năng 5 ngữ + upgrade guide `docs/vi/nang-cap-0.58-len-0.59.md`, static web feature; `./vis-dev check` PASS.
- **ST-1612**: bump `0.59.0`, cache `0.59.0+v059-2026-12-26-0.59-int-cmp-rem-fastpath` + khoá ghim `b4bfac588e40e1362c19892287f362e2bc80384b12bc3847bb26604921e4d120`, Pre-Freeze trên `808889eb1`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `808889eb1`**: gate --fast PASS (`gate-tag.log` `c70a9b81…`); clippy PASS (`3fa48482…`); vis-diff 100k `lech=0` (`775302be…`); workspace PASS (`f5a2552c…`); targets PASS (`a78c20d5…`); web-build PASS (wasm `27c64b1360d09ce19f7d4c9386130d0f3675ed8bf1167ac1aed9a147f22a94e4`, thô 4.715.287 B → strip 3.987.299 B, gzip-9 đóng gói 1.386.482 B, search-index `3.303.130 B` 255 tài liệu sha `d61836fb…`; `7713d0a2…`); self-test PASS. **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 230,2 s (`gate-macos-full.log` `3ae5c037…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `41962bf3…`); Linux local PASS.
- **Soak 10/10** PASS 1016 s (`soak-10.log` `c21558e2…`, `soak-10-stdout.log` `65d2d713…`) không flake. **Fuzz ngắn** parser 60 s 7.657.328 ca / 173.050.123 token, lex 30 s 3.108.352 ca / 55.957.944 token, HTTP 60 s 18.024.081 ca — 0 vi phạm.
- **Asset & Release**: tag `v0.59.0` object `e8fdf5cb818c489d70a42911a5855ce658e40a96` trỏ `808889eb1`; 14 asset ký Ed25519 (`release-assets.log` `fa6287b2…`, `SHA256SUMS` `05209156a801a2d495f17cf8268b9d3dc36b5b5beb5b678c5cd1fcac7043b565`, `channel-stable.json` `475f5421…`, `.sig` `3392a678…`; archive Linux `d508b922…` 9,360,869 B, macOS arm `8d09e4c3…` 8,330,946 B, macOS x64 `6e8f3aef…` 8,985,858 B, Windows `0021d6b1…` 9,012,547 B, VSIX `7a7feba5…`); `sha256sum -c` 13/13 PASS; GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T21:12:05Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `292ff888…`); E2E live PASS (`visup 0.59.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.59.0`, `listbench.vis` → `16242400`).
- **Web**: deploy `build-20261227061229` (`web-deploy.log` `9ba44525…`), live check PASS (`web-live-check-0590.log` `3202e074…`): 5 ngữ home 200/23 chỗ `0.59.0`/0 chỗ `0.58.0`, reference 5 ngữ `ViScript 0.59.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `27c64b13…`/search-index `3.303.130 B` sha `d61836fb…` khớp local, `/docs/nang-cap-0.58-len-0.59` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu thêm nhánh cancel/deadline; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.58.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/eval.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-090-int-cmp-rem-fastpath.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.58-len-0.59.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.59.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
