<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R250: `v0.60.0` — kiến trúc & hiệu năng ước lượng sức chứa O(1) cho nội suy chuỗi `HExpr::Interp`

- **Round:** R250 (nối R249)
- **Mốc mã**: `[ST-00]` `VD-1144`/`ADR-091`, `QUEUE ST-1613..ST-1615`; `937489044` (code); `140495dbe` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.59-len-0.60.md`, static web); `f6b8aeb45`, `390d6ce8b`, `390d6ce8bb5a41cdded651b81f9b90693e257319` (`ST-1615` chuẩn bị + chốt phát hành = tag `v0.60.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.60.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1144`/`VD-1145`): tag annotated `v0.60.0` object `c07e916319fe9340650c840c2bcb65de46425f7b` trỏ `390d6ce8bb5a41cdded651b81f9b90693e257319`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `8306a96e464179c765cfcbcaf8489d248ea5eac7440981b28dc624a61cc4e949`); tải lại verify 13/13 + E2E live PASS; web `build-20261227065742` healthy + live check PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; chỉ tag `v0.60.0`, không tag `1.0.0`; không retag `v0.1.0..v0.59.0`.

## 1. Bối cảnh & phạm vi

- `HExpr::Interp` dùng `String::with_capacity(parts.len() * 8)` O(1) thay vì quét `parts` mỗi lần chạy; nội dung/thứ tự/`show_into`/`ExprSpec`/trap giữ nguyên; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 2`, 11 cặp xen kẽ A=baseline `v0.59.0` vs B=refactor, log `ab-interpcap2.log` `b0f9a177…`): `listbench47` `116 → 117 ms` (+0,86%, nhiễu, stdout `731224000`), `showbench46` `472 → 428 ms` (−9,32%, `29888890`), `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1613** (`VD-1144`, `ADR-091`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, workspace/cli_it PASS.
- **ST-1614**: tài liệu kiến trúc & hiệu năng 5 ngữ + upgrade guide `docs/vi/nang-cap-0.59-len-0.60.md`, static web feature; `./vis-dev check` PASS.
- **ST-1615**: bump `0.60.0`, cache `0.60.0+v060-2026-12-26-0.60-interp-capacity-o1` + khoá ghim `b1f91c68d13a833ac9538a38ae6fb9fbe47f6e52ef88ef84e7093a820dd5fe29`, Pre-Freeze trên `390d6ce8b`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `390d6ce8b`**: gate --fast PASS (`gate-tag.log` `5fda88b8…`); clippy PASS (`f0833e2f…`); vis-diff 100k `lech=0` (`1f47b22c…`); workspace PASS (`db1a8cc8…`); targets PASS (`a78c20d5…`); web-build PASS (wasm `c623454057b2c4835e4a38f99fdecc78e8b20855e750e47d453b214d9d7c1476`, thô 4.705.594 B → strip 3.987.870 B, gzip-9 đóng gói 1.388.754 B, search-index `3.311.561 B` 257 tài liệu sha `de044cc5…`; `dc602693…`); self-test PASS. **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 217,3 s (`gate-macos-full.log` `9c6d70cb…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `5c10762a…`); Linux local PASS.
- **Soak 10/10** PASS 1013 s (`soak-10.log` `728c4fc7…`, `soak-10-stdout.log` `26d2414e…`) không flake. **Fuzz ngắn** parser 60 s 7.696.155 ca / 173.926.214 token, lex 30 s 3.124.224 ca / 56.244.292 token, HTTP 60 s 18.435.697 ca — 0 vi phạm.
- **Asset & Release**: tag `v0.60.0` object `c07e916319fe9340650c840c2bcb65de46425f7b` trỏ `390d6ce8b`; 14 asset ký Ed25519 (`release-assets.log` `424f09ac…`, `SHA256SUMS` `8306a96e464179c765cfcbcaf8489d248ea5eac7440981b28dc624a61cc4e949`, `channel-stable.json` `2ed7184b…`, `.sig` `abf28485…`; archive Linux `225bbeaa…` 9,361,448 B, macOS arm `2ed269be…` 8,331,301 B, macOS x64 `116878b1…` 8,985,485 B, Windows `41a518fa…` 9,013,095 B, VSIX `726d24f1…`); `sha256sum -c` 13/13 PASS; GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T21:57:16Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `2a0b54c0…`); E2E live PASS (`visup 0.60.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.60.0`, `listbench.vis` → `16242400`).
- **Web**: deploy `build-20261227065742` (`web-deploy.log` `82ea2822…`), live check PASS (`web-live-check-0600.log` `b9fc45e9…`): 5 ngữ home 200/23 chỗ `0.60.0`/0 chỗ `0.59.0`, reference 5 ngữ `ViScript 0.60.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `c6234540…`/search-index `3.311.561 B` sha `de044cc5…` khớp local, `/docs/nang-cap-0.59-len-0.60` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu thêm nhánh cancel/deadline; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.59.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/eval.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-091-interp-capacity-o1.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.59-len-0.60.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.60.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
