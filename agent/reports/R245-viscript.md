<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R245: `v0.55.0` — kiến trúc & hiệu năng bỏ `charge` khi ngân sách tắt

- **Round:** R245 (nối R244)
- **Mốc mã**: `[ST-00]` `VD-1134`/`ADR-086`, `QUEUE ST-1598..1600`; `0ae056da3` (code); `a25b45aca` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.54-len-0.55.md`, static web); `8067f15db`, `4e4e30da2`, `4e4e30da2c757b8580482116ab2e7ef8dded82c2` (`ST-1600` chuẩn bị + chốt phát hành = tag `v0.55.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.55.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1134`/`VD-1135`): tag annotated `v0.55.0` object `bfb92add1bd3f75c244576b53bcee607436c5326` trỏ `4e4e30da2c757b8580482116ab2e7ef8dded82c2`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `47a6c8b4…`); tải lại verify 13/13 + E2E live PASS; web `build-20261227021444` healthy + live check PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; chỉ tag `v0.55.0`, không tag `1.0.0`; không retag `v0.1.0..v0.54.0`.

## 1. Bối cảnh & phạm vi

- `fee::budget_enabled()` (`#[inline]`) đọc `BUDGET_ON`; `Interp` chụp `budget_on` lúc `Interp::new`; `Interp::charge` trả `None` ngay khi `!budget_on && worker_budget.is_none()`, không gọi `fee::charge`/thread-local mỗi nút/stmt; nhánh worker lease và test-hook `enable_for_test` giữ nguyên; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 2`, 11 cặp xen kẽ A=baseline `v0.54.0` vs B=refactor, log `ab-budgetflag.log` `7e515e2e…`): `listbench47` `129 → 126 ms` (−2,33%, stdout `731224000`), `showbench46` `532 → 518 ms` (−2,63%, `29888890`), `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1598** (`VD-1134`, `ADR-086`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, workspace/cli_it PASS.
- **ST-1599**: tài liệu kiến trúc & hiệu năng 5 ngữ + upgrade guide `docs/vi/nang-cap-0.54-len-0.55.md`, static web feature; `./vis-dev check` PASS.
- **ST-1600**: bump `0.55.0`, cache `0.55.0+v055-2026-12-26-0.55-budget-off-fast-charge` + khoá ghim `893d22aa2bcccfb278423e32a2dd43625e71a5f8f7b245d541fe7dd0ad86ccfe`, Pre-Freeze trên `4e4e30da2`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `4e4e30da2`**: gate --fast PASS (`gate-tag.log` `e4ecee4d…`); clippy PASS (`df4f2854…`); vis-diff 100k `lech=0` (`9aba7c41…`); workspace PASS (`b8bb406c…`); targets PASS (`a78c20d5…`); web-build PASS (wasm `712239d4040d4e94eca92a7467bf6bb8aa79aa900d38d32c6b30266fa2cbe8a4`, thô 4.721.306 B → strip 3.992.063 B, gzip-9 đóng gói 1.388.980 B, search-index `3.266.862 B` 247 tài liệu sha `44ebcc7f…`; `5866a0c3…`); self-test PASS. **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 227,3 s (`gate-macos-full.log` `e7400d89…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `8e0cac4a…`); Linux local PASS.
- **Soak 10/10** PASS 1011 s (`soak-10.log` `6587bcbe…`, `soak-10-stdout.log` `33aea518…`). **Fuzz ngắn** parser 60 s 7.638.524 ca / 172.625.495 token, lex 30 s 3.091.968 ca / 55.664.108 token, HTTP 60 s 3.924.670 ca — 0 vi phạm.
- **Asset & Release**: tag `v0.55.0` object `bfb92add1bd3f75c244576b53bcee607436c5326` trỏ `4e4e30da2`; 14 asset ký Ed25519 (`release-assets.log` `5cf6e17c…`, `SHA256SUMS` `47a6c8b44641964d932f263633dc77e36217b58703d5d338206d4df6fcd9f5c4`, `channel-stable.json` `df3804f2…`, `.sig` `e4f805ed…`; archive Linux `ab6f51e8…` 9.357.948 B, macOS arm `637d440c…` 8.329.283 B, macOS x64 `50449210…` 8.984.635 B, Windows `67ff24a6…` 9.007.029 B, VSIX `2ef17d39…`); `sha256sum -c` 13/13 PASS; GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T17:14:20Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `6afd4c74…`); E2E live PASS (`visup 0.55.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.55.0`, `listbench.vis` → `16242400`).
- **Web**: deploy `build-20261227021444` (`web-deploy.log` `90ff5204…`), live check PASS (`web-live-check-0550.log` `3f43b337…`): 5 ngữ home 200/23 chỗ `0.55.0`/0 chỗ `0.54.0`, reference 5 ngữ `ViScript 0.55.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `712239d4…`/search-index `3.266.862 B` sha `44ebcc7f…` khớp local, `/docs/nang-cap-0.54-len-0.55` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu nhánh ngân sách bật/worker; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.54.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-runtime/src/rt/fee.rs`; `crates/vis-interp/src/interp.rs`; `crates/vis-interp/src/frame/core.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-086-budget-off-fast-charge.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.54-len-0.55.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.55.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
