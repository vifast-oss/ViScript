<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R241: `v0.51.0` — kiến trúc & hiệu năng đường nhanh `assign_depth` cho gán `xs[i] = v`

- **Round:** R241 (nối R240)
- **Mốc mã**: `38e0e0ac7` (`[ST-00]` `VD-1126`/`ADR-082`, `QUEUE ST-1586..1588`, nén ROADMAP); `5ff8446f9` (`[ST-1586]` nhánh `HExpr::Index` gốc `Var(id)` trong `exec_stmt` lấy `dep = opt_depth_ty` trực tiếp nếu `sym_ty[id]` là `List(el)`/`Map(_, v)`, còn lại giữ `assign_depth`; API giữ `665/35`); `0aa6a606e` (`[ST-1587]` tài liệu 5 ngữ, upgrade guide `docs/vi/nang-cap-0.50-len-0.51.md`, static web feature); `b27920930`, `92376420f`, `92376420f7ff2f82cd4e94af4e6ca74fb9719eb6` (`[ST-1588]` chuẩn bị + chốt tài liệu phát hành = tag `v0.51.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.51.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1126`/`VD-1127`): tag annotated `v0.51.0` object `676348f32802676315b0d4ba46a4fb9ec691dbfd` trỏ `92376420f7ff2f82cd4e94af4e6ca74fb9719eb6`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.51.0 14 asset ký Ed25519 (`SHA256SUMS` `3ccf68bc…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226221507` healthy + live check 5 ngữ/reference 665/`bytes.is_ascii`/`std/time`/wasm `d4682f2a…`/`/healthz` PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; **chỉ tag `v0.51.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.50.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo chỉ đạo chủ dự án 2026-12-26 (các vòng tiếp theo tập trung cải thiện **kiến trúc và hiệu năng**, có thể refactor toàn bộ nếu cần) và `VD-1126`/`ADR-082`, `v0.51.0` tối ưu đường gán phần tử `xs[i] = v` của interpreter:

- `crates/vis-interp/src/interp/stmt.rs`: nhánh gán phần tử `HExpr::Index { base: Var(id), .. }` lấy `dep` trực tiếp từ `sym_ty[id]` (`Type::List(el)` → `opt_depth_ty(el)`, `Type::Map(_, v)` → `opt_depth_ty(v)`); mọi trường hợp khác (không annot, bản ghi runtime, biểu thức gốc phức tạp) giữ nguyên `self.assign_depth(target, &cu)` → `expr_ty`/`infer_ty`.
- Bỏ chi phí `infer_ty` đệ quy + clone `Type` lặp lại mỗi vòng cho `xs[i] = v` khi kiểu đã biết; ngữ nghĩa nâng `Option`/trap/ghi ô giữ nguyên 100%, VM không đổi; 0 `unsafe`, 0 dependency mới.
- Giữ 100% semantics; **không đổi API** (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`).
- Đo A/B thật (binary release, `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.50.0` vs B=refactor): `listbench47` `167 → 152 ms` (−8,98%, stdout `731224000`), `showbench46` `536 → 535 ms` (−0,19%, trong nhiễu — không tuyên bố, stdout `29888890`), `opt-bench` `30 → 30 ms` (0,00%, `38995450`), `mapbench` `27 → 27 ms` (0,00%, `15737616`); stdout khớp mọi lượt; log `ab-depth-fast.log` (`8b0ca5b2…`). Micro-benchmark interpreter, không đại diện mọi workload.

## 2. Kết quả theo lát

- **ST-1586** (`VD-1126`, `ADR-082`): code + test + đo A/B; `cargo fmt --check`, `vis-interp --lib` 10/10, clippy `-D warnings` PASS.
- **ST-1587** (`VD-1126`): tài liệu kiến trúc & hiệu năng 5 ngữ (upgrade guide `docs/vi/nang-cap-0.50-len-0.51.md`, README/docs overview/SPEC/COMPATIBILITY/CHANGELOG, static web feature); `./vis-dev check` PASS; API/reference giữ 665/35.
- **ST-1588** (`VD-1056`/`VD-1126`/`VD-1127`): bump `0.51.0` (giữ ghim `rusqlite =0.37.0`), cache `0.51.0+v051-2026-12-26-0.51-assign-depth-fast-path` + khoá ghim `21e24e6385d49a57723da9ec381676063ec73945e4e26fbf9ee11f8e50c747bf`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `92376420f`** (`/home/ps/vislogs/release-v0.51.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `657d9088…`); clippy `-D warnings` PASS (`clippy-tag.log` `f6bdf8f6…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `0f59e46a…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `24b21224…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `d4682f2a6cde13c8300b8870b48ef4b73293b8983bc308e677c7c1f3457d2200`, thô 4.709.601 B → sau strip 3.985.021 B, gzip-9 đóng gói 1.386.443 B, search-index `3.227.452 B` 239 tài liệu sha `f1742766…`; `web-build-tag.log` `a5110a3d…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `d708c30c…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `92376420f`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5943/5943 (3 skipped), 226,5 s (`gate-macos-full.log` `92a9e94b…`); Windows `psvn` `bin/vis-gate-windows --full` PASS ngay lần đầu 91 suite `test result: ok` (`gate-windows-full.log` `030d0666…`, `WINDOWS_RC=0`; đã dọn incremental/nháp trước khi chạy, `psvn` còn 41G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1013 s (`soak-10.log` `dd24bc60…`, `soak-10-stdout.log` `9b503ca7…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s seed `20261226` 7.686.490 ca / 173.707.850 token 0 vi phạm (`fuzz-parse-60s.log` `9046c212…`), lex 30 s seed `20261225` 3.115.264 ca / 56.083.031 token 0 hỏng (`fuzz-lex-30s.log` `23bec9a3…`), HTTP parser 60 s 4.019.645 ca, 0 vi phạm (`fuzz-http-60s.log` `6b6e9b54…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.51.0` object `676348f32802676315b0d4ba46a4fb9ec691dbfd` trỏ `92376420f`; ký Ed25519 14 asset (`release-assets.log` `a98f50d2…`, `SHA256SUMS` `3ccf68bc79d8a8c5ec381367f4b7b87b7cf7577799c68e2f3c4c2e28119b351f`, `channel-stable.json` `edf6a982…`, `.sig` `e991c935…`; archive Linux `675e3be5…` 9.341.809 B, macOS arm `44a915d2…` 8.320.094 B, macOS x64 `1ba2f535…` 8.970.247 B, Windows `b7ec6e23…` 8.998.490 B, VSIX `17209c46…`); `sha256sum -c` 13/13 PASS (`release-check.log` `16063df5…`); GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T13:14:40Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `16063df5…`, `dl-diff.log` rỗng); E2E live cài `visup 0.51.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.51.0`, chạy `listbench.vis` `--interp --unlimited-budget` → `16242400`, `release e2e ok` (`live-release-e2e.log` `c2372e38…`).
- **Web**: deploy `build-20261226221507` (`web-deploy.log` `7f2ad79f…`), live check PASS (`web-live-check-0510.log` `401362a1…`): 5 ngữ home 200/23 chỗ `0.51.0`/0 chỗ `0.50.0`/có `assign_depth`, reference 5 ngữ `ViScript 0.51.0 (phát hành 2026-12-26)`/665/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `d4682f2a…` khớp local, search-index `3.227.452 B` sha `f1742766…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.50-len-0.51` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh cho trường/đường phức tạp/JSON parser/map trong bản này; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.50.0` giữ nguyên. Bench A/B là micro-benchmark interpreter, không đại diện mọi workload. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/stmt.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-082-assign-depth-fast-path.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.50-len-0.51.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.51.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng** (có thể refactor toàn bộ nếu cần), đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
