<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R255: `v0.65.0` — kiến trúc & hiệu năng đường nhanh `map.get`/`map.has` một đối số

- **Round:** R255 (nối R254)
- **Mốc mã**: `[ST-00]` `VD-1154`/`ADR-096`, `QUEUE ST-1628..ST-1630`; `feb553697` (code); `93265b475` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.64-len-0.65.md`, static web); `15931a3b6`, `c67c40d1e`, `c67c40d1ed0f2fd931c00bc4f66058b1062405d2` (`ST-1630` chuẩn bị + chốt phát hành = tag `v0.65.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.65.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1154`/`VD-1155`): tag annotated `v0.65.0` object `1736aa2f088f5dd18b064f8a71c397b3c25c9a62` trỏ `c67c40d1ed0f2fd931c00bc4f66058b1062405d2`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `778e8be73d913446dd1eb3b2948bdd5f9bc2368ee8432e7b02271bbf3bbcc571`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227112959` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: helper `#[inline(never)] map_get_has_nhanh`; trong `eval_call`, receiver `Value::Map` + `get`/`has` + 1 đối số không named eval khoá đúng một lần trả `Value::opt`/`Bool`; còn lại fallback `builtin::method`; test mới Some/None/true/false; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.64.0` vs B=refactor, log `ab-mapget2.log` `39496657…`): `opt-bench` `24 → 23 ms` (−4,17%, stdout `38995450`); `listbench47` `107 → 107 ms` (0,00%, `731224000`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); `showbench46` `365 → 368 ms` (+0,82%, 3 ms — báo cáo trung thực, helper giảm từ +1,92% xuống +0,82%), `29888890`; stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1628** (`VD-1154`, `ADR-096`): code + test Some/None/true/false + đo A/B; `vis-interp --lib` 13/13, clippy PASS.
- **ST-1629**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.64-len-0.65.md`, static web feature `v0.65.0`; API giữ 665/35.
- **ST-1630**: bump `0.65.0`, cache `0.65.0+v065-2026-12-26-0.65-map-get-has-fast-path` + khoá ghim `a2eebab2001a3713a33f8c363ddd45837dcb62b10040d163b7b1b883a2fbe720`, Pre-Freeze trên `c67c40d1e`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `c67c40d1e`**: gate --fast PASS (`gate-tag.log` `64b23d51…`); clippy PASS (`0a72b1cd…`); vis-diff 100k `lech=0` (`287ceb1c…`); workspace PASS (`65eb7b49…`); targets PASS (`a78c20d5…`); web-build PASS (`3c77ef10…`: wasm 4f4d8cd1… thô 4.725.432 B → strip 3.995.994 B, gzip-9 1.390.491 B, search-index 3.364.938 B 267 tài liệu sha f4567f0a…); self-test PASS (`1cbf5323…`).
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5947/5947 (3 skipped), 228,9 s (`gate-macos-full.log` `42596bd9…`); Windows `psvn` PASS ngay lần đầu (`gate-windows-full.log` `5569e21c…`); Linux local.
- **Soak 10/10** PASS 1011 s (`soak-10.log` `59231d1a…`, `soak-10-stdout.log` `8aceec8d…`), không flake. **Fuzz ngắn** parser 60 s 7.749.110 ca / 175.122.297 token, lex 30 s 3.102.976 ca / 55.861.490 token, HTTP 60 s 18.374.911 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.65.0` object `1736aa2f088f5dd18b064f8a71c397b3c25c9a62` trỏ `c67c40d1e`; 14 asset ký Ed25519 (`release-assets.log` `1802483e…`, `SHA256SUMS` `778e8be73d913446dd1eb3b2948bdd5f9bc2368ee8432e7b02271bbf3bbcc571`, `channel-stable.json` `1810ae7f…`, `.sig` `5917ed34…`); `sha256sum -c` PASS 13/13 (`release-check.log` `6ca68742…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T02:29:32Z` (`gh-release-create.log` `97400c36…`), tải lại verify 13/13 (`dl-verify.log` `6ca68742…`), E2E live `visup/vis 0.65.0` + `opt-bench.vis` → `38995450` (`live-release-e2e.log` `fbcf1410…`).
- **Web**: deploy `build-20261227112959` (`web-deploy.log` `279f2bfa…`), live check PASS (`web-live-check-0650.log` `8147bc5e…`): 5 ngữ home 200/23 chỗ `0.65.0`/0 chỗ `0.64.0`, reference 5 ngữ `ViScript 0.65.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `4f4d8cd1…`/search-index `3.364.938 B` sha `f4567f0a…` khớp local, `/docs/nang-cap-0.64-len-0.65` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `map.keys/values/entries` hay phương thức khác; `showbench46` +0,82% (3 ms) do layout helper được ghi nhận công khai; chưa cache literal; non-goal `v0.64.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-096-map-get-has-fast-path.md`; `docs/vi/nang-cap-0.64-len-0.65.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.65.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
