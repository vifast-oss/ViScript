<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R251: `v0.61.0` — kiến trúc & hiệu năng ghi trực tiếp ô env cho `xs[i] = v` (`list`/`map`)

- **Round:** R251 (nối R250)
- **Mốc mã**: `[ST-00]` `VD-1146`/`ADR-092`, `QUEUE ST-1616..ST-1618`; `601deb6ef` (code); `676d8e608` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.60-len-0.61.md`, static web); `403499486`, `d3e7e6400`, `d3e7e64009420271f1a511319f890bfe6e418057` (`ST-1618` chuẩn bị + chốt phát hành = tag `v0.61.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.61.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1146`/`VD-1147`): tag annotated `v0.61.0` object `45aef74f5b3882aa9363041b0f3f32e30d9e06f9` trỏ `d3e7e64009420271f1a511319f890bfe6e418057`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `8709ac491a94ed5843417aabad013f1ad786232d25e15019baa2f4fc48d54000`); tải lại verify 13/13 + E2E live PASS; web `build-20261227074713` healthy + live check PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; chỉ tag `v0.61.0`, không tag `1.0.0`; không retag `v0.1.0..v0.60.0`.

## 1. Bối cảnh & phạm vi

- với đích `Index` trên biến `list[T]`/`map[K,V]` đã biết: sau eval index/RHS + charge, gọi `gan_chi_so` trực tiếp trên `env.get_mut(id)` một lần (không clone `cu`, không `tach_o`/`ghi_o`), giữ `kiem_ghi_duoc`/`ghi_ngoai` và CoW alias; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.60.0` vs B=refactor, log `ab-assignslot.log` `6dfe3bd5…`): `listbench47` `125 → 117 ms` (−6,40%, stdout `731224000`), `showbench46` `446 → 422 ms` (−5,38%, `29888890`), `opt-bench`/`mapbench` `23 → 24 ms` (+4,35%, độ phân giải 1 ms); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1616** (`VD-1146`, `ADR-092`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, workspace/cli_it PASS.
- **ST-1617**: tài liệu kiến trúc & hiệu năng 5 ngữ + upgrade guide `docs/vi/nang-cap-0.60-len-0.61.md`, static web feature; `./vis-dev check` PASS.
- **ST-1618**: bump `0.61.0`, cache `0.61.0+v061-2026-12-26-0.61-assign-index-direct-slot` + khoá ghim `d04aeacd9206c5ea64225210c6be3cbd471eb61bf88d5d43eaa7d02ca0e17c98`, Pre-Freeze trên `d3e7e6400`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `d3e7e6400`**: gate --fast PASS (`gate-tag.log` `3e4375a1…`); clippy PASS (`f2002888…`); vis-diff 100k `lech=0` (`534525f0…`); workspace PASS (`88899535…`); targets PASS (`a78c20d5…`); web-build PASS (wasm `8f8dc1ba6aed326623c5ab5cc2c078c49d832c2be30a45bae673a240e9243468`, thô 4.714.477 B → strip 3.991.336 B, gzip-9 đóng gói 1.389.470 B, search-index `3.320.658 B` 259 tài liệu sha `fe26d1c9…`; `f0c8d78c…`); self-test PASS. **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 223,8 s (`gate-macos-full.log` `e96cf6ea…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `837f2666…`); Linux local PASS.
- **Soak 10/10** PASS 1079 s (`soak-10.log` `b2b2c80d…`, `soak-10-stdout.log` `5aeba457…`) không flake. **Fuzz ngắn** parser 60 s 7.585.540 ca / 171.433.123 token, lex 30 s 3.132.160 ca / 56.386.279 token, HTTP 60 s 18.260.000 ca — 0 vi phạm.
- **Asset & Release**: tag `v0.61.0` object `45aef74f5b3882aa9363041b0f3f32e30d9e06f9` trỏ `d3e7e6400`; 14 asset ký Ed25519 (`release-assets.log` `d156ccbd…`, `SHA256SUMS` `8709ac491a94ed5843417aabad013f1ad786232d25e15019baa2f4fc48d54000`, `channel-stable.json` `033708bc…`, `.sig` `dd9cd2df…`; archive Linux `ec001298…` 9,361,605 B, macOS arm `a3979538…` 8,331,235 B, macOS x64 `f648fc3b…` 8,986,167 B, Windows `bd4053d5…` 9,012,609 B, VSIX `1e42402d…`); `sha256sum -c` 13/13 PASS; GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T22:46:51Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `3918a7a0…`); E2E live PASS (`visup 0.61.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.61.0`, `listbench.vis` → `16242400`).
- **Web**: deploy `build-20261227074713` (`web-deploy.log` `7da91417…`), live check PASS (`web-live-check-0610.log` `a6aa7e91…`): 5 ngữ home 200/23 chỗ `0.61.0`/0 chỗ `0.60.0`, reference 5 ngữ `ViScript 0.61.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `8f8dc1ba…`/search-index `3.320.658 B` sha `fe26d1c9…` khớp local, `/docs/nang-cap-0.60-len-0.61` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu thêm nhánh cancel/deadline; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.60.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/stmt.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-092-assign-index-direct-slot.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.60-len-0.61.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.61.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
