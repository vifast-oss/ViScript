<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R253: `v0.63.0` — kiến trúc & hiệu năng đường nhanh gán ghép `x += rhs` trên biến đơn

- **Round:** R253 (nối R252)
- **Mốc mã**: `[ST-00]` `VD-1150`/`ADR-094`, `QUEUE ST-1622..ST-1624`; `e208054e2` (code); `1b6f5abdc` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.62-len-0.63.md`, static web); `e062e1fcd`, `4e8a92054`, `4e8a920540e03755b89871b963d90cb5bd475389` (`ST-1624` chuẩn bị + chốt phát hành = tag `v0.63.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.63.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1150`/`VD-1151`): tag annotated `v0.63.0` object `71bf3b884f3e1ca14fa8d3d223633695baa32c2b` trỏ `4e8a920540e03755b89871b963d90cb5bd475389`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `fb7d6a2a74956de62a308f1e6ecb904703e31a3d2eb8d32e23ae7e99f6247c77`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227095544` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/stmt.rs`: `HStmt::Assign` với `AssignOp::Add` + `HExpr::Var { sym: Some(id), .. }` giữ đúng thứ tự tồn tại `t0566` → eval RHS → `checked_add` int (tràn/khác kiểu fallback `builtin::bin` giữ trap) → charge → `kiem_ghi_duoc` → ghi ô + `ghi_ngoai`; bỏ dispatch `lvalue_get`/`lvalue_set`; VM không đổi; test mới int/string/thiếu ô/`let`.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.62.0` vs B=refactor, log `ab-addassign.log` `5871c096…`): `showbench46` `416 → 397 ms` (−4,57%, stdout `29888890`); `mapbench` `22 → 19 ms` (−13,64%, `15737616`); `opt-bench` `23 → 23 ms` (0,00%, `38995450`); `listbench47` `107 → 108 ms` (+0,93%, 1 ms, `731224000`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1622** (`VD-1150`, `ADR-094`): code + test + đo A/B; `vis-interp --lib` 11/11, clippy PASS.
- **ST-1623**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.62-len-0.63.md`, static web feature `v0.63.0`; API giữ 665/35.
- **ST-1624**: bump `0.63.0`, cache `0.63.0+v063-2026-12-26-0.63-add-assign-fast-path` + khoá ghim `8505da989419b70433c64cb44953af01cd3bc61487178638a7081882de3fa321`, Pre-Freeze trên `4e8a92054`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `4e8a92054`**: gate --fast PASS (`gate-tag.log` `940df6d3…`); clippy PASS (`3fc72325…`); vis-diff 100k `lech=0` (`04b4acd0…`); workspace PASS (`85ad8af6…`); targets PASS (`a78c20d5…`); web-build PASS (`de383c98…`: wasm b03d4d42… thô 4.721.694 B → strip 3.993.160 B, gzip-9 1.389.573 B, search-index 3.343.512 B 263 tài liệu sha 78c60c3b…); self-test PASS (`8caaf153…`).
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5945/5945 (3 skipped), 220,5 s (`gate-macos-full.log` `4b4c9365…`); Windows `psvn` PASS ngay lần đầu (`gate-windows-full.log` `3b9c94a1…`, 102 mục test result ok); Linux local.
- **Soak 10/10** PASS 1012 s (`soak-10.log` `6a1d790c…`, `soak-10-stdout.log` `2e1daea8…`), không flake. **Fuzz ngắn** parser 60 s 7.735.025 ca / 174.804.314 token, lex 30 s 3.129.600 ca / 56.340.073 token, HTTP 60 s 18.384.028 ca — 0 vi phạm (`fuzz-parse-60s.log` `d0146a6a…`, `fuzz-lex-30s.log` `76ff5f54…`, `fuzz-http-60s.log` `d4fcd62b…`). **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.63.0` object `71bf3b884f3e1ca14fa8d3d223633695baa32c2b` trỏ `4e8a92054`; 14 asset ký Ed25519 (`release-assets.log` `eab8e2db…`, `SHA256SUMS` `fb7d6a2a74956de62a308f1e6ecb904703e31a3d2eb8d32e23ae7e99f6247c77`, `channel-stable.json` `8e59626b…`, `.sig` `a4262503…`; archive Linux `9905e39c…` 9,360,481 B, macOS arm `1003581b…` 8,332,089 B, macOS x64 `d1d82036…` 8,981,622 B, Windows `4d14b832…` 9,010,146 B, VSIX `3c54aa0e…` 479,856 B); `sha256sum -c` PASS 13/13 (`release-check.log` `a80ccd45…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T00:55:19Z` (`gh-release-create.log` `de5dbb39…`), tải lại verify 13/13 (`dl-verify.log` `a80ccd45…`), E2E live `visup/vis 0.63.0` + `listbench.vis` → `16242400` (`live-release-e2e.log` `ba45d148…`).
- **Web**: deploy `build-20261227095544` (`web-deploy.log` `ad2fbcfa…`), live check PASS (`web-live-check-0630.log` `c824d332…`): 5 ngữ home 200/23 chỗ `0.63.0`/0 chỗ `0.62.0`, reference 5 ngữ `ViScript 0.63.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `b03d4d42…`/search-index `3.343.512 B` sha `78c60c3b…` khớp local, `/docs/nang-cap-0.62-len-0.63` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `-=`/`*=`/`/=`/`%=` trên biến đơn; chưa cache literal; non-goal `v0.62.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/stmt.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-094-add-assign-fast-path.md`; `docs/vi/nang-cap-0.62-len-0.63.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.63.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
