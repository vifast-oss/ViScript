<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R247: `v0.57.0` — kiến trúc & hiệu năng guard `worker_tick` inline + `worker_tick_cham`

- **Round:** R247 (nối R246)
- **Mốc mã**: `[ST-00]` `VD-1138`/`ADR-088`, `QUEUE ST-1604..ST-1606`; `5aa7f1fa7` (code); `6f0046a1d` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.56-len-0.57.md`, static web); `0a765823b`, `35a2ee2b2`, `35a2ee2b2e020a858ae5b20d6fdb96cdd45f935f` (`ST-1606` chuẩn bị + chốt phát hành = tag `v0.57.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.57.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1138`/`VD-1139`): tag annotated `v0.57.0` object `40838ec1f996f1438ee9a7432d296b7b9385b268` trỏ `35a2ee2b2e020a858ae5b20d6fdb96cdd45f935f`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `2af726f7b3643cd2b396418c06255fe743e7b31735bc43bcb8b33becd9502e23`); tải lại verify 13/13 + E2E live PASS; web `build-20261227043157` healthy + live check PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; chỉ tag `v0.57.0`, không tag `1.0.0`; không retag `v0.1.0..v0.56.0`.

## 1. Bối cảnh & phạm vi

- `Interp::worker_tick` `#[inline]` trả `None` khi `steps & 1023 != 0`; chỉ mốc 1.024 gọi `worker_tick_cham` `#[inline(never)]` giữ nguyên `vis_runtime::worker::worker_tick`; VM/mốc steps không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 2`, 11 cặp xen kẽ A=baseline `v0.56.0` vs B=refactor, log `ab-workertick.log` `79d5995c…`): `listbench47` `130 → 128 ms` (−1,54%, stdout `731224000`), `showbench46` `501 → 477 ms` (−4,79%, `29888890`), `opt-bench` `27 → 26 ms` (−3,70%, `38995450`), `mapbench` `25 → 25 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1604** (`VD-1138`, `ADR-088`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, workspace/cli_it PASS.
- **ST-1605**: tài liệu kiến trúc & hiệu năng 5 ngữ + upgrade guide `docs/vi/nang-cap-0.56-len-0.57.md`, static web feature; `./vis-dev check` PASS.
- **ST-1606**: bump `0.57.0`, cache `0.57.0+v057-2026-12-26-0.57-worker-tick-fastpath-inline-split` + khoá ghim `f868e15b36e6eed8bf1ecb496234306b0a4fe1d0a576ffd4d58534151b183b20`, Pre-Freeze trên `35a2ee2b2`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `35a2ee2b2`**: gate --fast PASS (`gate-tag.log` `32addf8d…`); clippy PASS (`727ae70e…`); vis-diff 100k `lech=0` (`972d9fba…`); workspace PASS (`776562b0…`); targets PASS (`a78c20d5…`); web-build PASS (wasm `72303d98d3c5e086e4da359392d03ac7a0eded81676f235e7a15915c52f68970`, thô 4.722.030 B → strip 3.992.233 B, gzip-9 đóng gói 1.389.049 B, search-index `3.285.562 B` 251 tài liệu sha `1e4e2596…`; `829fdbf7…`); self-test PASS. **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 225,9 s (`gate-macos-full.log` `1cbf6fcf…`); Windows `psvn` PASS 91 suite (`gate-windows-full.log` `8e25cb09…`; 2 lần đầu lỗi hạ tầng đĩa C: đầy/dọn `target/debug`, log `gate-windows-full-allruns.log` `48917c18…`); Linux local PASS.
- **Soak 10/10** PASS 1012 s (`soak-10.log` `7efc1597…`, `soak-10-stdout.log` `5ac5bf8f…`) không flake. **Fuzz ngắn** parser 60 s 7.702.448 ca / 174.068.751 token, lex 30 s 3.155.712 ca / 56.812.428 token, HTTP 60 s 18.407.953 ca — 0 vi phạm.
- **Asset & Release**: tag `v0.57.0` object `40838ec1f996f1438ee9a7432d296b7b9385b268` trỏ `35a2ee2b2`; 14 asset ký Ed25519 (`release-assets.log` `6dfc6941…`, `SHA256SUMS` `2af726f7b3643cd2b396418c06255fe743e7b31735bc43bcb8b33becd9502e23`, `channel-stable.json` `5650c521…`, `.sig` `b8a6222a…`; archive Linux `8c18e6c7…` 9,360,897 B, macOS arm `f99abe89…` 8,330,963 B, macOS x64 `334ff3f1…` 8,986,186 B, Windows `dc8a2596…` 9,011,820 B, VSIX `f837d175…`); `sha256sum -c` 13/13 PASS; GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T19:31:33Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `6781850e…`); E2E live PASS (`visup 0.57.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.57.0`, `listbench.vis` → `16242400`).
- **Web**: deploy `build-20261227043157` (`web-deploy.log` `a0dae2b3…`), live check PASS (`web-live-check-0570.log` `7fc5ce69…`): 5 ngữ home 200/23 chỗ `0.57.0`/0 chỗ `0.56.0`, reference 5 ngữ `ViScript 0.57.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `72303d98…`/search-index `3.285.562 B` sha `1e4e2596…` khớp local, `/docs/nang-cap-0.56-len-0.57` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu thêm nhánh cancel/deadline; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.56.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/worker.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-088-worker-tick-fastpath-inline.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.56-len-0.57.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.57.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
