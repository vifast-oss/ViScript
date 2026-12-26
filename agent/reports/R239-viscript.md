<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R239: `v0.49.0` — kiến trúc & hiệu năng đường nóng interpreter (`worker_tick` guard + index nhanh)

- **Round:** R239 (nối R238)
- **Mốc mã**: `008d801fa` (`[ST-00]` `VD-1122`/`ADR-080`, `QUEUE ST-1580..1582`, nén ROADMAP); `0f32e849e` (`[ST-1580]` `vao_expr` chỉ gọi `worker_tick` khi `steps & 1023 == 0`; `HExpr::Index` đường nhanh `List`/`Bytes`/`Map` trong biên, còn lại rơi về `index_of`); `1c283e050` (`[ST-1581]` tài liệu 5 ngữ, upgrade guide `docs/vi/nang-cap-0.48-len-0.49.md`, static web feature); `ca3f72c0c`, `882fb399c`, `882fb399c71fb04e39d2c7d99e18f82b776e0298` (`[ST-1582]` chuẩn bị + chốt tài liệu phát hành = tag `v0.49.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.49.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1122`/`VD-1123`): tag annotated `v0.49.0` object `5cb809616c132b71b9f0448e5dbdcf0e59e94340` trỏ `882fb399c71fb04e39d2c7d99e18f82b776e0298`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.49.0 14 asset ký Ed25519 (`SHA256SUMS` `2107304a…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226202148` healthy + live check 5 ngữ/reference 665/`bytes.is_ascii`/`std/time`/wasm `49fdbd78…`/`/healthz` PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; **chỉ tag `v0.49.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.48.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo chỉ đạo chủ dự án 2026-12-26 (các vòng tiếp theo tập trung cải thiện **kiến trúc và hiệu năng**, có thể refactor toàn bộ nếu cần) và `VD-1122`/`ADR-080`, `v0.49.0` tối ưu đường nóng `Interp::eval`:

- `crates/vis-interp/src/interp/eval.rs`: `vao_expr` chỉ gọi `self.worker_tick(e.span())` khi `self.steps & 1023 == 0` (đúng điều kiện đầu của `vis_runtime::worker::worker_tick`; giữ nguyên mốc bước, trap huỷ, tín hiệu OS/deadline/cancel).
- `HExpr::Index`: đường nhanh trực tiếp `Value::List(xs)` + `Value::Int(n >= 0)` trong biên, `Value::Bytes(bs)` + `Int(n >= 0)` trong biên, `Value::Map(kv)` có khoá; mọi trường hợp sai kiểu/âm/ngoài biên/thiếu khoá rơi về `index_of` để giữ nguyên mã/thông điệp trap byte-exact.
- Giữ 100% semantics; 0 `unsafe`, 0 dependency mới; **không đổi API** (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`); VM không đổi.
- Đo A/B thật (binary release, `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.48.0` vs B=refactor): `listbench47` `193 → 183 ms` (−5,18%, stdout `731224000`), `showbench46` `584 → 545 ms` (−6,68%, `29888890`), `opt-bench` `35 → 32 ms` (−8,57%, `38995450`); stdout khớp mọi lượt; log `ab-index-fast.log` (`3a665005…`). Micro-benchmark interpreter, không đại diện mọi workload.

## 2. Kết quả theo lát

- **ST-1580** (`VD-1122`, `ADR-080`): code + test + đo A/B; `cargo fmt --check`, `vis-interp --lib` 10/10, clippy `-D warnings` PASS.
- **ST-1581** (`VD-1122`): tài liệu kiến trúc & hiệu năng 5 ngữ (upgrade guide `docs/vi/nang-cap-0.48-len-0.49.md`, README/docs overview/SPEC/COMPATIBILITY/CHANGELOG, static web feature); `./vis-dev check` PASS; API/reference giữ 665/35.
- **ST-1582** (`VD-1056`/`VD-1122`/`VD-1123`): bump `0.49.0` (giữ ghim `rusqlite =0.37.0`), cache `0.49.0+v049-2026-12-26-0.49-interpreter-hot-path-index-tick` + khoá ghim `f434f4ea5c5213f1b642cbb6835e971f601e78f5c1cc37d716823f2f12367756`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `882fb399c`** (`/home/ps/vislogs/release-v0.49.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `31d88cfb…`); clippy `-D warnings` PASS (`clippy-tag.log` `266b21f1…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `3f075cca…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `13bf0d49…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `49fdbd78455decc30c313c10f598ed6d4edac722577be3aa4ed1e06081633761`, thô 4.706.310 B → sau strip 3.982.157 B, gzip-9 đóng gói 1.385.866 B, search-index `3.205.648 B` 235 tài liệu sha `5ebd4cbb…`; `web-build-tag.log` `670ca313…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `3aa9328a…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `882fb399c`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5943/5943 (3 skipped), 226,4 s (`gate-macos-full.log` `fdd34161…`); Windows `psvn` `bin/vis-gate-windows --full` PASS ngay lần đầu 91 suite `test result: ok` (`gate-windows-full.log` `9a6c751e…`, `WINDOWS_RC=0`; đã dọn incremental/nháp trước khi chạy, `psvn` còn 52G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1026 s (`soak-10.log` `f603a517…`, `soak-10-stdout.log` `b215bc5c…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s seed `20261226` 6.261.113 ca / 141.510.090 token 0 vi phạm (`fuzz-parse-60s.log` `cb7790fb…`), lex 30 s seed `20261225` 2.915.072 ca / 52.474.242 token 0 hỏng (`fuzz-lex-30s.log` `2eee4ac5…`), HTTP parser 60 s 2.504.878 ca, 0 vi phạm (`fuzz-http-60s.log` `08eaa7e9…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.49.0` object `5cb809616c132b71b9f0448e5dbdcf0e59e94340` trỏ `882fb399c`; ký Ed25519 14 asset (`release-assets.log` `ecbc0c5f…`, `SHA256SUMS` `2107304ab2e357fadee07767470f301d38c5f84cf8800aadc0d4e60eb4212c1e`, `channel-stable.json` `abc52361…`, `.sig` `4736fa1f…`; archive Linux `20e8bbda…` 9.339.608 B, macOS arm `0731fa63…` 8.316.104 B, macOS x64 `f0d9888c…` 8.964.429 B, Windows `c9876f2f…` 8.989.533 B, VSIX `02873b85…`); `sha256sum -c` 13/13 PASS (`release-check.log` `fa151ceb…`); GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T11:21:25Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `fa151ceb…`, `dl-diff.log` rỗng); E2E live cài `visup 0.49.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.49.0`, chạy `listbench.vis` `--interp --unlimited-budget` → `16242400`, `release e2e ok` (`live-release-e2e.log` `8b6f96a4…`).
- **Web**: deploy `build-20261226202148` (`web-deploy.log` `f21baf0d…`), live check PASS (`web-live-check-0490.log` `cb7f522b…`): 5 ngữ home 200/23 chỗ `0.49.0`/0 chỗ `0.48.0`/có `worker_tick`, reference 5 ngữ `ViScript 0.49.0 (phát hành 2026-12-26)`/665/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `49fdbd78…` khớp local, search-index `3.205.648 B` sha `5ebd4cbb…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.48-len-0.49` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/đổi fns/tags/sym_ty/JSON parser/map trong bản này; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.48.0` giữ nguyên. Bench A/B là micro-benchmark interpreter, không đại diện mọi workload. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/eval.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-080-interpreter-hot-path-index-tick.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.48-len-0.49.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.49.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng** (có thể refactor toàn bộ nếu cần), đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
