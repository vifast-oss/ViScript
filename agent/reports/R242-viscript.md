<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R242: `v0.52.0` — kiến trúc & hiệu năng đường nhanh `int op int` cho `+`/`-`/`*` trong `HExpr::Bin`

- **Round:** R242 (nối R241)
- **Mốc mã**: `34bae858d` (`[ST-00]` `VD-1128`/`ADR-083`, `QUEUE ST-1589..1591`; `8f5f5886d` (`[ST-1589]` đường nhanh `int op int` trong `HExpr::Bin`, API giữ `665/35`); `fa1e714d2` (`[ST-1590]` tài liệu 5 ngữ, upgrade guide `docs/vi/nang-cap-0.51-len-0.52.md`, static web feature); `18d700845`, `530fc23f4`, `530fc23f4825e0143483c5b0f63c2ef7113758a6` (`[ST-1591]` chuẩn bị + chốt tài liệu phát hành = tag `v0.52.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.52.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1128`/`VD-1129`): tag annotated `v0.52.0` object `c670ca5ccfe41bc01d2322be61a8f3ac845b9e80` trỏ `530fc23f4825e0143483c5b0f63c2ef7113758a6`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.52.0 14 asset ký Ed25519 (`SHA256SUMS` `e1071aa1…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226230933` healthy + live check 5 ngữ/reference 665/`bytes.is_ascii`/`std/time`/wasm `f95e204c…`/`/healthz` PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; **chỉ tag `v0.52.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.51.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo chỉ đạo chủ dự án 2026-12-26 (các vòng tiếp theo tập trung cải thiện **kiến trúc và hiệu năng**, có thể refactor toàn bộ nếu cần) và `VD-1128`/`ADR-083`, `v0.52.0` tối ưu số học `int` cơ bản ở interpreter:

- `crates/vis-interp/src/interp/eval.rs`: nhánh `_` của `HExpr::Bin` sau khi eval hai toán hạng, nếu cả hai là `Value::Int(a)`/`Value::Int(b)` và `op` là `Add`/`Sub`/`Mul` thì trả `Value::Int` qua `checked_add`/`checked_sub`/`checked_mul`; tràn số hoặc mọi kiểu/op khác rơi nguyên về `crate::builtin::bin(*op, l, r, *span)` để giữ nguyên mã/thông điệp trap.
- Bỏ chi phí gọi `arith` và kiểm nhánh percent/size cho số học int cơ bản; VM không đổi; 0 `unsafe`, 0 dependency mới; **không đổi API** (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`).
- Đo A/B thật (binary release, `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.51.0` vs B=refactor): `listbench47` `150 → 139 ms` (−7,33%, stdout `731224000`), `opt-bench` `31 → 30 ms` (−3,23%, `38995450`), `showbench46` `543 → 538 ms` (−0,92%, không tuyên bố, `29888890`), `mapbench` `27 → 27 ms` (0,00%, `15737616`); stdout khớp mọi lượt; log `ab-intbin.log` (`29c20ac2…`).

## 2. Kết quả theo lát

- **ST-1589** (`VD-1128`, `ADR-083`): code + test + đo A/B; `cargo fmt --check`, `vis-interp --lib` 10/10, clippy `-D warnings` PASS.
- **ST-1590** (`VD-1128`): tài liệu kiến trúc & hiệu năng 5 ngữ (`docs/vi/nang-cap-0.51-len-0.52.md`, README/docs overview/SPEC/COMPATIBILITY/CHANGELOG, static web feature); `./vis-dev check` PASS; API/reference giữ 665/35.
- **ST-1591** (`VD-1056`/`VD-1128`/`VD-1129`): bump `0.52.0` (giữ ghim `rusqlite =0.37.0`), cache `0.52.0+v052-2026-12-26-0.52-int-binop-fast-path` + khoá ghim `c45e21515379058499a257e588a21aeb9ea517ffc992a20db10c1c316dc95d42`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `530fc23f4`** (`/home/ps/vislogs/release-v0.52.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `8a3d1751…`); clippy `-D warnings` PASS (`clippy-tag.log` `bfd09f6c…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `4a575e26…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `a3bdd573…`; lần đầu gặp đầy đĩa `/` khi biên dịch test, đã dọn incremental/tmp rồi chạy lại sạch PASS); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `f95e204ccf59b24ace5999aa3ce78d576703708464fa3eee14d11ac8fa9795d7`, thô 4.711.152 B → sau strip 3.983.518 B, gzip-9 đóng gói 1.385.881 B, search-index `3.237.910 B` 241 tài liệu sha `d68634e7…`; `web-build-tag.log` `e1bc0915…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `f55b8f4b…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `530fc23f4`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5943/5943 (3 skipped), 224,9 s (`gate-macos-full.log` `487d7ceb…`); Windows `psvn` `bin/vis-gate-windows --full` PASS ngay lần đầu 91 suite `test result: ok` (`gate-windows-full.log` `be5ff18d…`, `WINDOWS_RC=0`; log local bị cắt do đầy đĩa giữa chừng, đã lấy log đầy đủ từ máy đích; đã dọn incremental/nháp trước khi chạy, `psvn` còn 36G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1128 s (`soak-10.log` `4a3a60ac…`, `soak-10-stdout.log` `8ceba416…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s seed `20261226` 7.651.455 ca / 172.917.346 token 0 vi phạm (`fuzz-parse-60s.log` `61b27710…`), lex 30 s seed `20261225` 3.158.528 ca / 56.863.765 token 0 hỏng (`fuzz-lex-30s.log` `68cd8604…`), HTTP parser 60 s 3.984.960 ca, 0 vi phạm (`fuzz-http-60s.log` `d2875424…`).
- **Asset & Release**: tag annotated `v0.52.0` object `c670ca5ccfe41bc01d2322be61a8f3ac845b9e80` trỏ `530fc23f4`; ký Ed25519 14 asset (`release-assets.log` `4f70c8a7…`, `SHA256SUMS` `e1071aa1e33a2924d5e7f6fe5afde78ccffa61d134e721ddb7c966ec7e8989d2`, `channel-stable.json` `8e55137e…`, `.sig` `d72f8317…`; archive Linux `f0500d81…` 9.341.795 B, macOS arm `ea87352a…` 8.320.354 B, macOS x64 `86f9cb62…` 8.970.639 B, Windows `af7cdb47…` 8.999.395 B, VSIX `ffdce9ef…`); `sha256sum -c` 13/13 PASS (`release-check.log` `b9f0e1a4…`); GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T14:08:55Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `b9f0e1a4…`, `dl-diff.log` rỗng); E2E live cài `visup 0.52.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.52.0`, chạy `listbench.vis` `--interp --unlimited-budget` → `16242400`, `release e2e ok` (`live-release-e2e.log` `92d22be9…`).
- **Web**: deploy `build-20261226230933` (`web-deploy.log` `aa9e479e…`), live check PASS (`web-live-check-0520.log` `54c0e685…`): 5 ngữ home 200/23 chỗ `0.52.0`/0 chỗ `0.51.0`/có `int op int`, reference 5 ngữ `ViScript 0.52.0 (phát hành 2026-12-26)`/665/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `f95e204c…` khớp local, search-index `3.237.910 B` sha `d68634e7…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.51-len-0.52` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh `Div`/`Rem`/`FloorDiv`/float/percent/JSON parser/map trong bản này; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.51.0` giữ nguyên. Bench A/B là micro-benchmark interpreter, không đại diện mọi workload. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/eval.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-083-int-binop-fast-path.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.51-len-0.52.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.52.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng** (có thể refactor toàn bộ nếu cần), đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
