<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R257: `v0.67.0` — kiến trúc & hiệu năng đường nhanh `.is_empty()` không đối số

- **Round:** R257 (nối R256)
- **Mốc mã**: `[ST-00]` `VD-1158`/`ADR-098`, `QUEUE ST-1634..ST-1636`; `9bc498a51` (code); `774a8f728` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.66-len-0.67.md`, static web); `efe82e226`, `a56c49b19`, `a56c49b1906196833ea7836840ff1f371e8efe44` (`ST-1636` chuẩn bị + chốt phát hành = tag `v0.67.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.67.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1158`/`VD-1159`): tag annotated `v0.67.0` object `fff36dd89bd859ba6d8ae11483631cbbb78cf1b4` trỏ `a56c49b1906196833ea7836840ff1f371e8efe44`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `9957215798381558ae784fa9eef312cb5c7c3d0f9c014c0f930edf5d5da3bbe3`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227131930` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `#[inline(never)] is_empty_nhanh`; `eval_call` trả `Bool` cho `.is_empty()` không đối số trên `str`/`list`/`map`/`set`, fallback đường cũ — mirror VM; test mới rỗng/không rỗng; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.66.0` vs B=refactor, log `ab-isempty.log` `e2df90d0…`): `isemptybench` `61 → 45 ms` (−26,23%, stdout `0`); `listbench47` `106 → 107 ms` (+0,94%, 1 ms, `731224000`); `showbench46` `359 → 361 ms` (+0,56%, 2 ms — báo cáo thật, `29888890`); `opt-bench` `23 → 23 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1634** (`VD-1158`, `ADR-098`): code + test rỗng + đo A/B; `vis-interp --lib` 14/14, clippy PASS.
- **ST-1635**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.66-len-0.67.md`, static web feature `v0.67.0`; API giữ 665/35.
- **ST-1636**: bump `0.67.0`, cache `0.67.0+v067-2026-12-26-0.67-is-empty-fast-path` + khoá ghim `11e61c83112c8ccd845a24ca608e58454e03b6fb4133de888683e3015bc63000`, Pre-Freeze trên `a56c49b19`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `a56c49b19`**: gate --fast PASS (`gate-tag.log` `f919c8c5…`); clippy PASS (`5383e740…`); vis-diff 100k `lech=0` (`e591c4af…`); workspace PASS (`324749cc…`); targets PASS (`a78c20d5…`); web-build PASS (`3d73a0b7…`: wasm c6bd0abe… thô 4.726.533 B → strip 3.996.376 B, gzip-9 1.390.813 B, search-index 3.386.546 B 271 tài liệu sha 22436c81…); self-test PASS (`f977f7c5…`).
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5948/5948 (3 skipped), 225,1 s (`gate-macos-full.log` `f0fc4a44…`); Windows `psvn` PASS ngay lần đầu (`gate-windows-full.log` `da49831b…`); Linux local.
- **Soak 10/10** PASS 1015 s (`soak-10.log` `7670de73…`, `soak-10-stdout.log` `35164d54…`), không flake. **Fuzz ngắn** parser 60 s 7.703.074 ca / 174.082.905 token, lex 30 s 3.084.544 ca / 55.530.773 token, HTTP 60 s 18.355.326 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.67.0` object `fff36dd89bd859ba6d8ae11483631cbbb78cf1b4` trỏ `a56c49b19`; 14 asset ký Ed25519 (`release-assets.log` `52022078…`, `SHA256SUMS` `9957215798381558ae784fa9eef312cb5c7c3d0f9c014c0f930edf5d5da3bbe3`, `channel-stable.json` `4e9a03e6…`, `.sig` `c0fea85c…`); `sha256sum -c` PASS 13/13 (`release-check.log` `6ba10c09…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T04:19:05Z` (`gh-release-create.log` `748bbab5…`), tải lại verify 13/13 (`dl-verify.log` `6ba10c09…`), E2E live `visup/vis 0.67.0` + `isemptybench` → `0`, `showbench46` → `29888890` (`live-release-e2e.log` `49450ca3…`).
- **Web**: deploy `build-20261227131930` (`web-deploy.log` `5fa55a0f…`), live check PASS (`web-live-check-0670.log` `d980992a…`): 5 ngữ home 200/23 chỗ `0.67.0`/0 chỗ `0.66.0`, reference 5 ngữ `ViScript 0.67.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `c6bd0abe…`/search-index `3.386.546 B` sha `22436c81…` khớp local, `/docs/nang-cap-0.66-len-0.67` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `.is_empty()` có đối số hay phương thức khác; `showbench46` +0,56% (2 ms) do layout helper được ghi nhận công khai; chưa cache literal; non-goal `v0.66.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-098-is-empty-method-fast-path.md`; `docs/vi/nang-cap-0.66-len-0.67.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.67.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
