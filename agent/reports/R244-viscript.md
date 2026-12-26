<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R244: `v0.54.0` — kiến trúc & hiệu năng đường nhanh `x = x + rhs` trong `HStmt::Assign`

- **Round:** R244 (nối R243)
- **Mốc mã**: `[ST-00]` `VD-1132`/`ADR-085`, `QUEUE ST-1595..1597`; `64d2fb999` (code fast path + loại lit_cache); `e1be0179a` (tài liệu 5 ngữ, upgrade guide `docs/vi/nang-cap-0.53-len-0.54.md`, static web feature, ADR-085 assign-add-fast-path); `f259da68f`, `17ddc09ea`, `df22a8456ba719c112b3d9fef804a1a43b5dd788` (`[ST-1597]` chuẩn bị + chốt tài liệu phát hành = tag `v0.54.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.54.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1132`/`VD-1133`): tag annotated `v0.54.0` object `b223cb13ae68b297bb82e71be983fde6923c9390` trỏ `df22a8456ba719c112b3d9fef804a1a43b5dd788`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.54.0 14 asset ký Ed25519 (`SHA256SUMS` `322dc5b6…`); tải lại verify 13/13 + E2E live PASS; web `build-20261227012221` healthy + live check 5 ngữ/reference 665/`bytes.is_ascii`/`std/time`/wasm `83f1e879…`/`/healthz` PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; **chỉ tag `v0.54.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.53.0`.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/stmt.rs`: trong fast path `HStmt::Assign` `Var(id)` `Set` không `Opt`/RHS `Call`, nhận dạng `Bin Add(Var(id), rhs)`; giữ thứ tự `vao_expr(Bin)` → `vao_expr(lhs Var)` → nạp ô → eval RHS → `checked_add`/fallback `builtin::bin` → charge `Assign` → `kiem_ghi_duoc` → chèn → `ghi_ngoai`; bỏ một lần tra env/clone.
- Phương án cache literal vô hướng theo địa chỉ HIR bị loại vì `HExpr` tạm/tái dùng địa chỉ gây lệch `diag_cmp` 2 ca (`duyet-nang-cao.vis`, `phuong-thuc-option.vis`); cache theo nội dung làm `mapbench` chậm +7,41% nên cũng loại. Bản phát hành chỉ giữ fast path `x = x + rhs`.
- Giữ 100% semantics; **không đổi API** (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`); 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 2`, 11 cặp xen kẽ A=baseline `v0.53.0` vs B=chỉ fast path, log `ab-addonly.log` `d15eb6fa…`): `listbench47` `134 → 128 ms` (−4,48%, stdout `731224000`), `opt-bench` `29 → 28 ms` (−3,45%, `38995450`), `showbench46`/`mapbench` 0,00%; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1595** (`VD-1132`, `ADR-085`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, `cli_it` 780/780 PASS.
- **ST-1596** (`VD-1132`): tài liệu 5 ngữ (`docs/vi/nang-cap-0.53-len-0.54.md`, README/docs overview/SPEC/COMPATIBILITY/CHANGELOG, static web feature), ADR-085 `assign-add-fast-path`; `./vis-dev check` PASS.
- **ST-1597** (`VD-1056`/`VD-1132`/`VD-1133`): bump `0.54.0`, cache `0.54.0+v054-2026-12-26-0.54-assign-add-fast-path` + khoá ghim `26b25f47b6fcbe8d77b9339a6617ccc57b811e52d032def6a80177f07dae812f`, Pre-Freeze trên `df22a8456`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `df22a8456`** (sau `cargo clean` rebuild sạch): `gate --fast` PASS (`gate-tag.log` `665d5b72…`); clippy PASS (`clippy-tag.log` `ec95da98…`); `vis-diff 100k lech=0` (`visdiff-100k.log` `5873181f…`); workspace PASS (`workspace-test.log` `24b23f30…`); targets PASS (`targets-wasm.log` `a78c20d5…`); web-build PASS (wasm `83f1e8794356a9a696850395d5fae24bfecf8ba8518285f5de62622092343cd8`, thô 4.720.506 B → strip 3.991.633 B, gzip-9 đóng gói 1.389.173 B, search-index `3.257.089 B` 245 tài liệu sha `092093f3…`; `web-build-tag.log` `5a131839…`); self-test PASS (`release-assets-selftest.log` `7acd1dfe…`). **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 225,1 s (`gate-macos-full.log` `aa6f6c0d…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `6d834fa1…`); Linux local PASS.
- **Soak 10/10** PASS 1013 s (`soak-10.log` `5c3fe879…`, `soak-10-stdout.log` `a89c77fe…`). **Fuzz ngắn**: parser 60 s 7.652.291 ca / 172.935.701 token (`ef23b169…`), lex 30 s 3.104.256 ca / 55.884.631 token (`a4bd605a…`), HTTP 60 s 4.006.314 ca (`c6c9f53d…`) — 0 vi phạm. **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag `v0.54.0` object `b223cb13ae68b297bb82e71be983fde6923c9390` trỏ `df22a8456`; 14 asset ký Ed25519 (`release-assets.log` `4dbcf7ac…`, `SHA256SUMS` `322dc5b672ca7bb0c11e84fd652400aeccc336ac3826ec368501dc51302e4a54`, `channel-stable.json` `9f334b0c…`, `.sig` `5260fbbd…`; archive Linux `becaddd6…` 9.359.581 B, macOS arm `4eb2f204…` 8.330.725 B, macOS x64 `1f8e27e8…` 8.985.772 B, Windows `1c1a0116…` 9.007.064 B, VSIX `0a78397d…`); `sha256sum -c` 13/13 PASS (`release-check.log` `3bd450f5…`); GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T16:21:56Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `3bd450f5…`); E2E live PASS (`visup 0.54.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.54.0`, `listbench.vis` → `16242400`, `release e2e ok`; `live-release-e2e.log` `f706debd…`).
- **Web**: deploy `build-20261227012221` (`web-deploy.log` `3d94c1c0…`), live check PASS (`web-live-check-0540.log` `7cf5fef2…`): 5 ngữ home 200/23 chỗ `0.54.0`/0 chỗ `0.53.0`/có `x = x + rhs`, reference 5 ngữ `ViScript 0.54.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `83f1e879…`/search-index `3.257.089 B` sha `092093f3…` khớp local, `/docs/nang-cap-0.53-len-0.54` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa cache literal (2 phương án đã thử và loại); chưa mở rộng đường nhanh `-`/`*`/`Div`/`Rem`/float/percent/field/JSON parser/map; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.53.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/stmt.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-085-assign-add-fast-path.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.53-len-0.54.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.54.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
