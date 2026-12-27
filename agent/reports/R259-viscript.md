<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R259: `v0.69.0` — kiến trúc & hiệu năng đường nhanh `set.union/intersect/diff` một đối số + gộp helper họ `set`

- **Round:** R259 (nối R258)
- **Mốc mã**: `[ST-00]` `VD-1162`/`ADR-100`, `QUEUE ST-1640..ST-1642`; `7ec14df29` (code); `3b866127f` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.68-set-0.69.md`, static web); `38a76014e`, `651b29480`, `651b294800f1003fd971219ed78efd8ad921eb54` (`ST-1642` chuẩn bị + chốt phát hành = tag `v0.69.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.69.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1162`/`VD-1163`): tag annotated `v0.69.0` object `ac909c225642dd9f3c98a08e962eb2569f19f328` trỏ `651b294800f1003fd971219ed78efd8ad921eb54`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `a0c1b1ab6224d65fa4bf4682ba6c4dbaf564975be3451219423407be65026399`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227150704` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `#[inline(never)] set_nhanh` gộp `set.has` và `set.union/intersect/diff` một đối số (mirror VM `union_voi`/`loc_giu`); fallback `builtin::method` giữ trap; test mới `st1640_set_ops_nhanh` + giữ `st1637`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.68.0` vs B=refactor, log `ab-setops2.log` `e607a667…`): `setopsbench` `34 → 32 ms` (−5,88%, stdout `500000`); `listbench47` `116 → 115 ms` (−0,86%, 1 ms, `731224000`); `showbench46` `355 → 358 ms` (+0,85%, 3 ms — báo cáo thật, `29888890`); `opt-bench` `24 → 23 ms` (−4,17%, 1 ms ngoài phạm vi — báo cáo thật, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1640** (`VD-1162`, `ADR-100`): code + test set ops + giữ set.has + đo A/B; `vis-interp --lib` 16/16, clippy PASS.
- **ST-1641**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.68-set-0.69.md`, static web feature `v0.69.0`; API giữ 665/35.
- **ST-1642**: bump `0.69.0`, cache `0.69.0+v069-2026-12-26-0.69-set-ops-fast-path` + khoá ghim `eee240663210b2399754ce66c67f7a1fb99a54ee95d6d40a68860b20a7c83d91`, Pre-Freeze trên `651b29480`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `651b29480`**: gate --fast PASS (`gate-tag.log` `e10db0ba…`); clippy PASS (`1f60970d…`); vis-diff 100k `lech=0` (`4b158950…`); workspace PASS (`91324782…`; lần đầu 1 test `fmt_moi::fmt_line_width_ngat_dong_va_idempotent` lỗi BrokenPipe dưới tải — log `workspace-test-fail1.log` `41e24889…` giữ lại, isolated 3/3 PASS `flake-fmt-moi-isolated.log` `511d582b…`, chạy lại workspace PASS); targets PASS (`a78c20d5…`); web-build PASS (`d0387c1b…`: wasm 5f700be9… thô 4.719.281 B → strip 3.995.495 B, gzip-9 1.390.696 B, search-index 3.409.986 B 275 tài liệu sha acc6a6b0…); self-test PASS (`c8aab8c9…`).
- **3-OS full**: macOS `mps` PASS 5950/5950 (3 skipped), 211,8 s (`gate-macos-full.log` `ba2a3bc7…`); Windows `psvn` PASS (`gate-windows-full.log` `9e7146c0…`); Linux local.
- **Soak 10/10** PASS 1022 s (`soak-10.log` `e7455919…`, `soak-10-stdout.log` `9092dddb…`), không flake. **Fuzz ngắn** parser 60 s 7.636.363 ca / 172.576.367 token, lex 30 s 3.131.648 ca / 56.377.236 token, HTTP 60 s 18.409.249 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.69.0` object `ac909c225642dd9f3c98a08e962eb2569f19f328` trỏ `651b29480`; 14 asset ký Ed25519 (`release-assets.log` `bb145679…`, `SHA256SUMS` `a0c1b1ab6224d65fa4bf4682ba6c4dbaf564975be3451219423407be65026399`, `channel-stable.json` `b296a1ae…`, `.sig` `9847c70c…`); `sha256sum -c` PASS 13/13 (`release-check.log` `08c85ceb…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T06:06:14Z` (`gh-release-create.log` `508ac464…`), tải lại verify 13/13 (`dl-verify.log` `08c85ceb…`), E2E live `visup/vis 0.69.0` + `setopsbench` → `500000`, `showbench46` → `29888890` (`live-release-e2e.log` `65439949…`).
- **Web**: deploy `build-20261227150704` (`web-deploy.log` `26cb2db5…`), live check PASS (`web-live-check-0690.log` `73c07ae9…`): 5 ngữ home 200/23 chỗ `0.69.0`/0 chỗ `0.68.0`, reference 5 ngữ `ViScript 0.69.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `5f700be9…`/search-index `3.409.986 B` sha `acc6a6b0…` khớp local, `/docs/nang-cap-0.68-set-0.69` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các phương thức set khác (`add/remove/to_list/…`) hay `set.has` với số đối số/named khác; mức cải thiện `setopsbench` nhỏ (−5,88%, báo cáo trung thực); `showbench46` +0,85% (3 ms) do layout; chưa cache literal; non-goal `v0.68.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-100-set-ops-fast-path.md`; `docs/vi/nang-cap-0.68-set-0.69.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.69.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
