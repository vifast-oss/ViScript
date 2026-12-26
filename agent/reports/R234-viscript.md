<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R234: `v0.44.0` — kiến trúc & hiệu năng refactor `stream_pull`

- **Round:** R234 (nối R233)
- **Mốc mã**: `c94dd6348`/`04fb57cc2` (`[ST-00]` `VD-1112`/`ADR-075`, `QUEUE ST-1565..1567`, nén ROADMAP); `826aa78ed` (`[ST-1565]` refactor `stream_pull`); `e0528ceeb` (`[ST-1566]` tài liệu kiến trúc & hiệu năng 5 ngữ); `60eb35691`, `795ffcd54604df07539b9ad2a0a6762781adb40d` (`[ST-1567]` chuẩn bị + chốt tài liệu phát hành = tag `v0.44.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.44.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1112`/`VD-1113`): tag annotated `v0.44.0` object `bbddeee221b4de437db7ffcbd4c23233ad09a255` trỏ `795ffcd54604df07539b9ad2a0a6762781adb40d`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.44.0 14 asset ký Ed25519 (`SHA256SUMS` `a28ca064…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226144727` healthy + live check 5 ngữ/reference 665/`bytes.is_ascii`/`std/time`/wasm `44e28406…`/`/healthz` PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; **chỉ tag `v0.44.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.43.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo chỉ đạo chủ dự án 2026-12-26 (các vòng tiếp theo tập trung cải thiện **kiến trúc và hiệu năng**, có thể refactor toàn bộ nếu cần) và `VD-1112`/`ADR-075`, `v0.44.0` refactor hot path `stream` trong `crates/vis-runtime/src/builtin/stream_pull.rs`:

- `pull_ops(host, src: &mut StreamSrc, ops: &mut [StreamOp], span)` dùng `ops.split_last_mut()` để op cuối và upstream là hai lát cắt mượn rời; bỏ `enum Buoc` dựng mỗi phần tử và clone `Value` callback/`Rc` ở `Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`/`FlatMap`; file gọn hơn (~634 → 563 dòng).
- Giữ nguyên ngữ nghĩa lười/`ST-1409`/trap/reentry; `stream_pull_ops` wrapper giữ chữ ký, `stream_next`/`stream_next_rc` không đổi; 0 `unsafe`, 0 dependency mới; **không đổi API** (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`).
- Đo A/B thật (binary release, `taskset -c 2`, `streambench` mở rộng 2000 vòng `--unlimited-budget`, stdout `94864000`, 5 cặp xen kẽ): median **VM `847 → 819 ms` (−3,31%)**, **interp `1894 → 1840 ms` (−2,85%)**, stdout khớp mọi lượt; 11 bài `vis-bench --runs 2` stdout khớp 11/11, các bài khác trong nhiễu ±1–2 ms; log `ab-stream-pull.log`, `bench-base-all.json`, `bench-new-all.json`.

## 2. Kết quả theo lát

- **ST-1565** (`VD-1112`, `ADR-075`): refactor `stream_pull.rs`; `cargo fmt --check`, `cargo test -p vis-runtime --lib` 500/500 (stream 6/6), clippy `-D warnings` PASS; đo A/B + `vis-bench` như trên.
- **ST-1566** (`VD-1112`): tài liệu kiến trúc & hiệu năng 5 ngữ (upgrade guide `docs/vi/nang-cap-0.43-len-0.44.md`, README/docs overview/SPEC/COMPATIBILITY/CHANGELOG, static web feature `v0.44.0`); `./vis-dev check` PASS; API/reference giữ 665/35.
- **ST-1567** (`VD-1056`/`VD-1112`/`VD-1113`): bump `0.44.0` (giữ ghim `rusqlite =0.37.0`), cache `0.44.0+v044-2026-12-26-0.44-stream-pull-no-clone` + khoá ghim `6fb8150bac3a73131ef6203587b628a355581ea00a8ff4f0ac22955f9e1c0759`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `795ffcd54`** (`/home/ps/vislogs/release-v0.44.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `5566c240…`); clippy `-D warnings` PASS (`clippy-tag.log` `fc4d17eb…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `299cc141…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `c1b3319b…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `44e284062c181a47fc9366eeb2c48c646b355d0b0ac37e571fb41f33192c6f73`, thô 4.696.609 B → sau strip 3.979.843 B, gzip-9 đóng gói 1.385.852 B, search-index `3.149.770 B` 225 tài liệu sha `cab51967…`; `web-build-tag.log` `430d136e…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `cbc53467…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `795ffcd54`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5942/5942 (3 skipped), 215,9 s (`gate-macos-full.log` `09a634bd…`); Windows `psvn` full PASS (91 suite `test result: ok`, `WINDOWS_RC=0`; `gate-windows-full.log` `536693f5…`, `psvn` còn 8,7G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1025 s (`soak-10.log` `7c72c13b…`, `soak-10-stdout.log` `ba13eea0…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s 7.617.626 ca / 172.156.233 token 0 vi phạm (`fuzz-parse-60s.log` `a95a21d0…`), lex 30 s 3.088.896 ca / 55.608.704 token 0 hỏng (`fuzz-lex-30s.log` `dad7a635…`), HTTP parser 60 s 3.994.993 ca, 0 vi phạm (`fuzz-http-60s.log` `5f5e8b6c…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.44.0` object `bbddeee221b4de437db7ffcbd4c23233ad09a255` trỏ `795ffcd54`; build 4 host + VSIX `bda368b2…`; ký Ed25519 14 asset (`release-assets.log` `f0e84a3b…`, `SHA256SUMS` `a28ca064…`, `channel-stable.json` `555c9d12…`, `.sig` `5bc66b4d…`; archive Linux `05253d87…` 9.338.858 B, macOS arm `b0e6cabb…` 8.312.453 B, macOS x64 `24f4aa33…` 8.956.857 B, Windows `1e51e424…` 8.990.294 B); `sha256sum -c` 13/13 PASS (`release-check.log` `07ee2d7b…`); GitHub Release `Latest` 14 asset (`isDraft=false`, `isPrerelease=false`, `publishedAt 2026-12-26T05:46:25Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `07ee2d7b…`, `dl-diff.log` rỗng); E2E live cài `visup 0.44.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.44.0`, chạy thử pipeline stream → `350`, `release e2e ok` (`live-release-e2e.log` `9ce9182c…`).
- **Web**: deploy `build-20261226144727` (`web-deploy.log` `c4a4fd58…`), live check PASS (`web-live-check-0440.log` `5eef781f…`): 5 ngữ home 200/23 chỗ `0.44.0`/0 chỗ `0.43.0`/có `stream_pull`, reference 5 ngữ `ViScript 0.44.0 (phát hành 2026-12-26)`/665/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `44e28406…` khớp local, search-index `3.149.770 B` sha `cab51967…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.43-len-0.44` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor VM dispatch/JSON/map trong bản này; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.43.0` giữ nguyên. Bench A/B là micro-benchmark một pipeline stream, không đại diện mọi workload. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-runtime/src/builtin/stream_pull.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-075-stream-pull-no-clone.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.43-len-0.44.md`; `web/server/static/*/{index.html,guide/reference.html,guide/mini-game.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.44.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng** (có thể refactor toàn bộ nếu cần), đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
