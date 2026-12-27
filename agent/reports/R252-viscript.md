<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R252: `v0.62.0` — kiến trúc & hiệu năng đường nhanh đọc literal nguyên thập phân + bỏ cấp phát float không `_`

- **Round:** R252 (nối R251)
- **Mốc mã**: `[ST-00]` `VD-1148`/`ADR-093`, `QUEUE ST-1619..ST-1621`; `204c0e1d5` (code); `fa4ed1f69` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.61-len-0.62.md`, static web); `d8c105447`, `6d6114688`, `6d61146883665c7720bd3d8cc36b18398b76fd34` (`ST-1621` chuẩn bị + chốt phát hành = tag `v0.62.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.62.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1148`/`VD-1149`): tag annotated `v0.62.0` object `cf5a00f2467460426bbd7cb33122c397080a2a73` trỏ `6d61146883665c7720bd3d8cc36b18398b76fd34`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `12aefb99b3c14325ad53ff8067fbac26da9a780534a6ef24dae3adf452d4c899`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227090310` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-runtime/src/lit.rs`: `parse_decimal_fast` chỉ nhận chuỗi ASCII toàn chữ số dài `1..=18` (cộng `u64` không tràn), fallback `parse_int_lit` giữ nguyên lỗi; `LitKind::Float` chỉ `replace('_', "")` khi có `_`; dùng chung interpreter/VM; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.61.0` vs B=refactor, log `ab-litfast.log` `56c90f72…`): `opt-bench` `24 → 23 ms` (−4,17%, stdout `38995450`), `mapbench` `24 → 22 ms` (−8,33%, `15737616`), `listbench47` `108 → 107 ms` (−0,93%, `731224000`), `showbench46` `429 → 427 ms` (−0,47%, `29888890`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1619** (`VD-1148`, `ADR-093`): code + test đối chiếu `parse_int_lit`/float + đo A/B; `vis-runtime --lib` 501/501, `vis-interp --lib` 10/10, clippy PASS.
- **ST-1620**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.61-len-0.62.md`, static web feature `v0.62.0`; API giữ 665/35.
- **ST-1621**: bump `0.62.0`, cache `0.62.0+v062-2026-12-26-0.62-lit-parse-fast-path` + khoá ghim `1db608cc104b358284acf068cbf879cdee831926b5f2eff92ac676ffd35a7165`, Pre-Freeze trên `6d6114688`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `6d6114688`**: gate --fast PASS (`gate-tag.log` `c94812fb…`); clippy PASS (`ae512fda…`); vis-diff 100k `lech=0` (`55522c32…`); workspace PASS (`1b0eae6b…`); targets PASS (`a78c20d5…`); web-build PASS (`66191e3e…`: wasm b596f218… thô 4.720.612 B → strip 3.994.093 B, gzip-9 1.391.003 B, search-index 3.332.496 B 261 tài liệu sha 49dcdb6c…); self-test PASS (`d43fbcca…`).
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5944/5944 (3 skipped), 228,7 s (`gate-macos-full.log` `874e8124…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `46fe3e7e…`); Linux local.
- **Soak 10/10** PASS 1006 s (`soak-10.log` `0cec34b7…`, `soak-10-stdout.log` `1ba9cd5c…`). **Minh bạch hạ tầng**: lần 1 dừng ở gate-3 do flake đã biết `http_shutdown::st1434_graceful_drain_giu_request_dang_xu_ly` dưới tải (`soak-10-fail1.log` `0270b4ec…`, 239 passed/1 failed), chạy riêng 3/3 PASS (`flake-st1434-isolated.log` `3671016b…`), chạy lại soak PASS 10/10. **Fuzz ngắn** parser 60 s 7.735.657 ca / 174.818.605 token, lex 30 s 3.131.392 ca / 56.372.538 token, HTTP 60 s 18.359.581 ca — 0 vi phạm (`fuzz-parse-60s.log` `1268a30b…`, `fuzz-lex-30s.log` `152d97db…`, `fuzz-http-60s.log` `5cd52039…`). **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.62.0` object `cf5a00f2467460426bbd7cb33122c397080a2a73` trỏ `6d6114688`; 14 asset ký Ed25519 (`release-assets.log` `4a0284ac…`, `SHA256SUMS` `12aefb99b3c14325ad53ff8067fbac26da9a780534a6ef24dae3adf452d4c899`, `channel-stable.json` `7b7d6c58…`, `.sig` `04c01ab8…`; archive Linux `24a36026…` 9,360,266 B, macOS arm `f0fee856…` 8,331,412 B, macOS x64 `e90095e8…` 8,981,013 B, Windows `530c73a7…` 9,007,478 B, VSIX `83964ab6…` 479,852 B); `sha256sum -c` PASS 13/13 (`release-check.log` `c5010deb…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T00:02:47Z` (`gh-release-create.log` `82b0bf20…`), tải lại verify 13/13 (`dl-verify.log` `c5010deb…`), E2E live `visup/vis 0.62.0` + `listbench.vis` → `16242400` (`live-release-e2e.log` `0564f5c9…`).
- **Web**: deploy `build-20261227090310` (`web-deploy.log` `b6f3a449…`), live check PASS (`web-live-check-0620.log` `be36a3d5…`): 5 ngữ home 200/23 chỗ `0.62.0`/0 chỗ `0.61.0`, reference 5 ngữ `ViScript 0.62.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `b596f218…`/search-index `3.332.496 B` sha `49dcdb6c…` khớp local, `/docs/nang-cap-0.61-len-0.62` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa cache literal/constant pool; chưa tối ưu các loại literal khác (size/duration/percent/bytes/str); non-goal `v0.61.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-runtime/src/lit.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-093-literal-parse-fast-path.md`; `docs/vi/nang-cap-0.61-len-0.62.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.62.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
