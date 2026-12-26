<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R235: `v0.45.0` — kiến trúc & hiệu năng nội suy chuỗi ghi trực tiếp buffer (`show_into`)

- **Round:** R235 (nối R234)
- **Mốc mã**: `31cf08cd7` (`[ST-00]` `VD-1114`/`ADR-076`, `QUEUE ST-1568..1570`, nén ROADMAP); `2d38202cc` (`[ST-1568]` tối ưu nội suy chuỗi: `Value::show_into`, `push_str`/`show_into` trực tiếp ở frame/sync interpreter, Show byte-identical); `e7d741a61` (`[ST-1569]` tài liệu kiến trúc & hiệu năng 5 ngữ, upgrade guide `docs/vi/nang-cap-0.44-len-0.45.md`, static web feature); `80033631c`, `e0b52e242`, `e0b52e242dac22025b112a593e1aedb53556d619` (`[ST-1570]` chuẩn bị + chốt tài liệu phát hành = tag `v0.45.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.45.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1114`/`VD-1115`): tag annotated `v0.45.0` object `006fc52860d65b3030038676647f9f1afb1fbedc` trỏ `e0b52e242dac22025b112a593e1aedb53556d619`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.45.0 14 asset ký Ed25519 (`SHA256SUMS` `0702cb79…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226160707` healthy + live check 5 ngữ/reference 665/`bytes.is_ascii`/`std/time`/wasm `5bb3c06e…`/`/healthz` PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; **chỉ tag `v0.45.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.44.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo chỉ đạo chủ dự án 2026-12-26 (các vòng tiếp theo tập trung cải thiện **kiến trúc và hiệu năng**, có thể refactor toàn bộ nếu cần) và `VD-1114`/`ADR-076`, `v0.45.0` tối ưu đường nội suy chuỗi của interpreter:

- Công khai `Value::show_into(&self, out: &mut String)` trong `crates/vis-core/src/value/show_eq.rs` (dùng lại hàm ST-960 ghi trực tiếp `Show` vào buffer đích; không đổi định dạng Show).
- `crates/vis-interp/src/frame/proc_expr.rs`: `Work::InterpParts`/`InterpPartVal` nối trực tiếp `push_str`/`show_into` vào buffer tích luỹ thay cho `format!("{out}{s}")`/`format!("{out}{piece}")` mỗi mảnh (bỏ cấp phát + sao chép lại buffer).
- `crates/vis-interp/src/interp/eval.rs`: đường synchronous dùng `v.show_into(&mut out)` thay `out.push_str(&v.show())`.
- Giữ nguyên 100% semantics: `InterpPart::Str`/`Expr`/`ExprSpec` (spec vẫn qua `dinh_dang`), thứ tự ghép, trap/lỗi, `Show` byte-identical; VM `fast_interp` không đổi; 0 `unsafe`, 0 dependency mới; **không đổi API** (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`).
- Đo A/B thật (binary release, `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, vòng 2.000.000 `let s = "k{i}"`, stdout `14888890`, 5 cặp xen kẽ A=baseline `v0.44.0` vs B=refactor): median **interp `567 → 530 ms` (−6,53%)**, stdout khớp mọi lượt; log `ab-interp.log` (`472b43fa…`). Đây là micro-benchmark một vòng nội suy chuỗi, không đại diện mọi workload; VM không đi qua đường nội suy này (giữ `fast_interp` riêng).

## 2. Kết quả theo lát

- **ST-1568** (`VD-1114`, `ADR-076`): công khai `Value::show_into`, refactor frame/sync interpreter; `cargo fmt --check` PASS, `cargo test -p vis-core --lib` 207/207 PASS, clippy `-D warnings` PASS; đo A/B như trên.
- **ST-1569** (`VD-1114`): tài liệu kiến trúc & hiệu năng 5 ngữ (upgrade guide `docs/vi/nang-cap-0.44-len-0.45.md`, README/docs overview/SPEC/COMPATIBILITY/CHANGELOG, static web feature `v0.45.0`); `./vis-dev check` PASS; API/reference giữ 665/35.
- **ST-1570** (`VD-1056`/`VD-1114`/`VD-1115`): bump `0.45.0` (giữ ghim `rusqlite =0.37.0`), cache `0.45.0+v045-2026-12-26-0.45-interpolation-buffer-fast-path` + khoá ghim `efe07e42c2f843db1dc8ed94bdf7f4c8bf2b04908133fd648d51bc4df8881448`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `e0b52e242`** (`/home/ps/vislogs/release-v0.45.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `8d3ba025…`); clippy `-D warnings` PASS (`clippy-tag.log` `f4e34651…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `871ad541…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `62a65c30…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `5bb3c06e81b9681c3e6fa09df9150c050e260c264cea73895d53817fe119b180`, thô 4.701.161 B → sau strip 3.980.255 B, gzip-9 đóng gói 1.385.366 B, search-index `3.157.449 B` 227 tài liệu sha `c51e0a8c…`; `web-build-tag.log` `1e817acc…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `5405ff2f…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `e0b52e242`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5942/5942 (3 skipped), 227,5 s (`gate-macos-full.log` `f93624c8…`); Windows `psvn` `bin/vis-gate-windows --full` lần 1 đủ 91 suite test PASS nhưng `vis-targets` đỏ do đĩa `C:` đầy 0 B (`gate-windows-full-first-diskfull.log` `13dbec05…`), đã dọn `target/*/incremental`/`vis-host-wasm/target` (giải phóng 67G) rồi chạy lại full PASS (`gate-windows-full.log` `88a9b959…`, 91 suite, `WINDOWS_RC=0`).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1021 s (`soak-10.log` `b2cd7e39…`, `soak-10-stdout.log` `1c927bf9…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s seed `20261226` 7.729.559 ca / 174.681.867 token 0 vi phạm (`fuzz-parse-60s.log` `80630556…`), lex 30 s seed `20261225` 3.086.592 ca / 55.567.805 token 0 hỏng (`fuzz-lex-30s.log` `30d6a1e1…`), HTTP parser 60 s 3.967.595 ca, 0 vi phạm (`fuzz-http-60s.log` `1b7c81b4…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.45.0` object `006fc52860d65b3030038676647f9f1afb1fbedc` trỏ `e0b52e242`; ký Ed25519 14 asset (`release-assets.log` `2bbf6823…`, `SHA256SUMS` `0702cb79a8079170c0d3baf79b327e91981df5a26abbbbc9e788d903250473af`, `channel-stable.json` `c4b600f7…`, `.sig` `8addffe0…`; archive Linux `f8b4c710…` 9.338.429 B, macOS arm `b39010df…` 8.313.134 B, macOS x64 `99b41d7d…` 8.957.284 B, Windows `27705b25…` 8.990.047 B, VSIX `6e994c3f…`); `sha256sum -c` 13/13 PASS (`release-check.log` `31006e1f…`); GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T07:06:19Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `31006e1f…`, `dl-diff.log` rỗng); E2E live cài `visup 0.45.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.45.0`, chạy mẫu nội suy `let s = "k{i}"` vòng 100.000 → `588890`, `release e2e ok` (`live-release-e2e.log` `b8be916d…`).
- **Web**: deploy `build-20261226160707` (`web-deploy.log` `a3cb8f94…`), live check PASS (`web-live-check-0450.log` `85f93a15…`): 5 ngữ home 200/23 chỗ `0.45.0`/0 chỗ `0.44.0`/có `show_into`, reference 5 ngữ `ViScript 0.45.0 (phát hành 2026-12-26)`/665/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `5bb3c06e…` khớp local, search-index `3.157.449 B` sha `c51e0a8c…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.44-len-0.45` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor VM dispatch/JSON/map trong bản này; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.44.0` giữ nguyên. Bench A/B là micro-benchmark một vòng nội suy, không đại diện mọi workload. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-core/src/value/show_eq.rs`; `crates/vis-interp/src/frame/proc_expr.rs`; `crates/vis-interp/src/interp/eval.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-076-interpolation-buffer-fast-path.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.44-len-0.45.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.45.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng** (có thể refactor toàn bộ nếu cần), đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
