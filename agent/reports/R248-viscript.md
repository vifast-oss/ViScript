<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R248: `v0.58.0` — kiến trúc & hiệu năng cấp phát sẵn bộ đệm `HExpr::Interp`

- **Round:** R248 (nối R247)
- **Mốc mã**: `[ST-00]` `VD-1140`/`ADR-089`, `QUEUE ST-1607..ST-1609`; `3471e4eeb` (code); `223cb3295` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.57-len-0.58.md`, static web); `4e74fa21b`, `1c251a650`, `1c251a65035504f766aa44730cf73b83c11d746a` (`ST-1609` chuẩn bị + chốt phát hành = tag `v0.58.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.58.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1140`/`VD-1141`): tag annotated `v0.58.0` object `6e8bda885eadee917d9445b5a9bac52f900e57d4` trỏ `1c251a65035504f766aa44730cf73b83c11d746a`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `7052503ea1224d0db900349cb7b58c64d939081c6910785acfef9d203cfec4ec`); tải lại verify 13/13 + E2E live PASS; web `build-20261227052605` healthy + live check PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; chỉ tag `v0.58.0`, không tag `1.0.0`; không retag `v0.1.0..v0.57.0`.

## 1. Bối cảnh & phạm vi

- `HExpr::Interp` dùng `String::with_capacity` ước lượng `literal.len()+1` và 6 byte mỗi nút nội suy; nội dung ghép/thứ tự/`show_into`/`ExprSpec`/trap giữ nguyên; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 2`, 11 cặp xen kẽ A=baseline `v0.57.0` vs B=refactor, log `ab-interpcap.log` `3148f0b7…`): `listbench47` `117 → 115 ms` (−1,71%, stdout `731224000`), `showbench46` `473 → 462 ms` (−2,33%, `29888890`), `opt-bench` `25 → 25 ms` (0,00%, `38995450`), `mapbench` `25 → 25 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1607** (`VD-1140`, `ADR-089`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, workspace/cli_it PASS.
- **ST-1608**: tài liệu kiến trúc & hiệu năng 5 ngữ + upgrade guide `docs/vi/nang-cap-0.57-len-0.58.md`, static web feature; `./vis-dev check` PASS.
- **ST-1609**: bump `0.58.0`, cache `0.58.0+v058-2026-12-26-0.58-interp-prealloc-capacity` + khoá ghim `328e3876c7e54662fdef1136d1569f961ca37d734eec19647886981f13f2856d`, Pre-Freeze trên `1c251a650`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `1c251a650`**: gate --fast PASS (`gate-tag.log` `a59aee2d…`); clippy PASS (`f3527057…`); vis-diff 100k `lech=0` (`212ea08e…`); workspace PASS (`2eac964e…`); targets PASS (`a78c20d5…`); web-build PASS (wasm `c11b41e79ab3497b4e0e237bf400468774cf7e6d81b09c940dd2426a8a5321d4`, thô 4.718.655 B → strip 3.992.070 B, gzip-9 đóng gói 1.389.066 B, search-index `3.293.928 B` 253 tài liệu sha `76ca17cd…`; `97192d98…`); self-test PASS. **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 222,8 s (`gate-macos-full.log` `86693f44…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `67bea2a4…`); Linux local PASS.
- **Soak 10/10** PASS 1012 s (`soak-10.log` `da2d47e7…`, `soak-10-stdout.log` `4d60af37…`) ở lần 2; lần 1 flake `http_server::st1296_http_serve_dat_lai_fuel_theo_yeu_cau` trả 0 thay 200 dưới tải (`soak-10-flake1.log`), chạy riêng 3/3 PASS (`flake-isolated58.log` `864b02d7…`). **Fuzz ngắn** parser 60 s 7.545.126 ca / 170.518.380 token, lex 30 s 3.111.424 ca / 56.013.012 token, HTTP 60 s 18.260.674 ca — 0 vi phạm.
- **Asset & Release**: tag `v0.58.0` object `6e8bda885eadee917d9445b5a9bac52f900e57d4` trỏ `1c251a650`; 14 asset ký Ed25519 (`release-assets.log` `d58de3f6…`, `SHA256SUMS` `7052503ea1224d0db900349cb7b58c64d939081c6910785acfef9d203cfec4ec`, `channel-stable.json` `0c7de4ff…`, `.sig` `78ce93c0…`; archive Linux `6b2135e0…` 9,360,833 B, macOS arm `0e5d7e46…` 8,331,195 B, macOS x64 `9005e954…` 8,986,047 B, Windows `cf8bbc1b…` 9,011,851 B, VSIX `2e130f29…`); `sha256sum -c` 13/13 PASS; GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T20:25:40Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `0d1815f8…`); E2E live PASS (`visup 0.58.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.58.0`, `listbench.vis` → `16242400`).
- **Web**: deploy `build-20261227052605` (`web-deploy.log` `ed15f8ae…`), live check PASS (`web-live-check-0580.log` `f509f0d3…`): 5 ngữ home 200/23 chỗ `0.58.0`/0 chỗ `0.57.0`, reference 5 ngữ `ViScript 0.58.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `c11b41e7…`/search-index `3.293.928 B` sha `76ca17cd…` khớp local, `/docs/nang-cap-0.57-len-0.58` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu thêm nhánh cancel/deadline; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.57.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/eval.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-089-interp-prealloc-string-capacity.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.57-len-0.58.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.58.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
