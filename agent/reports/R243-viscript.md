<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R243: `v0.53.0` — kiến trúc & hiệu năng gán biến `var` đơn + `#[inline]` value-ops

- **Round:** R243 (nối R242)
- **Mốc mã**: `[ST-00]` `VD-1130`/`ADR-084`, `QUEUE ST-1592..1594`; `9bf0fce95` (`[ST-1592]` fast path `HStmt::Assign` `Var(id)` `Set` không `Opt`/RHS `Call` + `#[inline]` `gan_chi_so`/`doc_chi_so`/`dat`/`chi_so`, API giữ `665/35`); `12b87fe2e` (`[ST-1593]` tài liệu 5 ngữ, upgrade guide `docs/vi/nang-cap-0.52-len-0.53.md`, static web feature); `131b6f65d`, `75f40c2dd`, `75f40c2dd053044a67744f89cccf36036fee45a2` (`[ST-1594]` chuẩn bị + chốt tài liệu phát hành = tag `v0.53.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.53.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1130`/`VD-1131`): tag annotated `v0.53.0` object `1edf0afac15c2f0cac4f10522b28e4e33381f7a0` trỏ `75f40c2dd053044a67744f89cccf36036fee45a2`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.53.0 14 asset ký Ed25519 (`SHA256SUMS` `bd8323da…`); tải lại verify 13/13 + E2E live PASS; web `build-20261227001427` healthy + live check 5 ngữ/reference 665/`bytes.is_ascii`/`std/time`/wasm `91673b8d…`/`/healthz` PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; **chỉ tag `v0.53.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.52.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo chỉ đạo chủ dự án 2026-12-26 (các vòng tiếp theo tập trung cải thiện **kiến trúc và hiệu năng**, có thể refactor toàn bộ nếu cần) và `VD-1130`/`ADR-084`, `v0.53.0` tối ưu gán lại biến đơn và value-ops đường nóng:

- `crates/vis-interp/src/interp/stmt.rs`: nhánh `Set` còn lại sau field/index/with có đường nhanh cho `target = Var(id)`, `sym_ty[id]` không `Opt`, RHS không `Call`: kiểm tồn tại ô env → eval RHS → charge `Assign` → `kiem_ghi_duoc` → chèn ô env → `ghi_ngoai`; giữ nguyên thứ tự trap/charge và fallback mọi trường hợp khác.
- `crates/vis-interp/src/gan.rs`, `crates/vis-runtime/src/value_ops.rs`: `#[inline]` cho `gan_chi_so`/`doc_chi_so`/`dat`/`chi_so`; 0 `unsafe`, 0 dependency mới; **không đổi API** (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`).
- Đo A/B thật (binary release, `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 9 cặp xen kẽ A=baseline `v0.52.0` vs B=refactor): `listbench47` `141 → 133 ms` (−5,67%, stdout `731224000`), `opt-bench` `31 → 30 ms` (−3,23%, `38995450`), `showbench46` `543 → 525 ms` (−3,31%, biến động lớn — không tuyên bố), `mapbench` `28 → 28 ms` (0,00%); stdout khớp mọi lượt; log `ab-assignvar-inline.log` (`9a4056b4…`).

## 2. Kết quả theo lát

- **ST-1592** (`VD-1130`, `ADR-084`): code + test + đo A/B; `cargo fmt --check`, `vis-interp --lib` 10/10, clippy `-D warnings` PASS.
- **ST-1593** (`VD-1130`): tài liệu kiến trúc & hiệu năng 5 ngữ (`docs/vi/nang-cap-0.52-len-0.53.md`, README/docs overview/SPEC/COMPATIBILITY/CHANGELOG, static web feature); `./vis-dev check` PASS; API/reference giữ 665/35.
- **ST-1594** (`VD-1056`/`VD-1130`/`VD-1131`): bump `0.53.0` (giữ ghim `rusqlite =0.37.0`), cache `0.53.0+v053-2026-12-26-0.53-assign-var-fast-path-inline` + khoá ghim `372d01d423d8933885c4033abcd17aa62939541a9b41c4fae5b1a7112355af3a`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `75f40c2dd`** (`/home/ps/vislogs/release-v0.53.0/`): `./vis-dev gate --fast` lần 1 FAIL do flake `host_parity::net_http::http_bon_ham_parity` (`gate-tag.log` `136a685d…`), isolated 3/3 PASS rồi rerun PASS (`gate-tag-rerun.log` `a1ed54b7…`); clippy `-D warnings` PASS (`clippy-tag.log` `1b142ac6…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `939b45c0…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `618fa272…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `91673b8dbcf3327e07ba673a0f48ccd03216bee6b681922d0647c4b796ca63c0`, thô 4.720.047 B → sau strip 3.991.079 B, gzip-9 đóng gói 1.389.797 B, search-index `3.248.604 B` 243 tài liệu sha `78b3910d…`; `web-build-tag.log` `1634bba6…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `4e562310…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `75f40c2dd`**: Linux local PASS (gate rerun/clippy/vis-diff/workspace/targets/web-build); macOS `mps` lần 1 FAIL do flake SIGKILL `vis-up store::tests::st1027_tao_muc_tam_moi_khong_dung_ten_doan_duoc` (`gate-macos-full.log` `0ae4547a…`), rerun PASS 5943/5943 (3 skipped), 226,7 s (`gate-macos-full-rerun.log` `08977bcc…`); Windows `psvn` PASS ngay lần đầu 91 suite `test result: ok` (`gate-windows-full.log` `f6499fde…`, `WINDOWS_RC=0`).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1022 s (`soak-10.log` `ab286034…`, `soak-10-stdout.log` `407eba2b…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s seed `20261226` 7.685.966 ca / 173.696.051 token 0 vi phạm (`fuzz-parse-60s.log` `b0b0c1ea…`), lex 30 s seed `20261225` 3.151.104 ca / 56.729.646 token 0 hỏng (`fuzz-lex-30s.log` `96e33417…`), HTTP parser 60 s 4.019.175 ca, 0 vi phạm (`fuzz-http-60s.log` `8eed0a85…`).
- **Asset & Release**: tag annotated `v0.53.0` object `1edf0afac15c2f0cac4f10522b28e4e33381f7a0` trỏ `75f40c2dd`; ký Ed25519 14 asset (`release-assets.log` `99238d8c…`, `SHA256SUMS` `bd8323da7ebe2fc321902a1d3c369c6cbbffaf8aad500db6ff7a2cc80891d404`, `channel-stable.json` `bfb239fd…`, `.sig` `22794ca6…`; archive Linux `cd0d4345…` 9.359.107 B, macOS arm `4e855ea3…` 8.328.821 B, macOS x64 `0cf17ee5…` 8.984.515 B, Windows `5724e67c…` 9.005.904 B, VSIX `616a915f…`); `sha256sum -c` 13/13 PASS (`release-check.log` `77db1fed…`); GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T15:13:56Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `77db1fed…`, `dl-diff.log` rỗng); E2E live cài `visup 0.53.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.53.0`, chạy `listbench.vis` `--interp --unlimited-budget` → `16242400`, `release e2e ok` (`live-release-e2e.log` `940bdac0…`).
- **Web**: deploy `build-20261227001427` (`web-deploy.log` `656d271c…`), live check PASS (`web-live-check-0530.log` `7d765a93…`): 5 ngữ home 200/23 chỗ `0.53.0`/0 chỗ `0.52.0`/có `value-ops`, reference 5 ngữ `ViScript 0.53.0 (phát hành 2026-12-26)`/665/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `91673b8d…` khớp local, search-index `3.248.604 B` sha `78b3910d…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.52-len-0.53` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh `Div`/`Rem`/`FloorDiv`/float/percent/field/JSON parser/map trong bản này; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.52.0` giữ nguyên. Bench A/B là micro-benchmark interpreter, không đại diện mọi workload. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/stmt.rs`; `crates/vis-interp/src/gan.rs`; `crates/vis-runtime/src/value_ops.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-084-assign-var-fast-path-inline.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.52-len-0.53.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.53.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng** (có thể refactor toàn bộ nếu cần), đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
