<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R231: `v0.41.0` — `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` và phát hành `0.x`

- **Round:** R231 (nối R230)
- **Mốc mã**: `5c21b5cf3` (`[ST-00]` `VD-1106`/`ADR-072`, `QUEUE ST-1556..1558`); `3206da481` (`[ST-1556]` 4 hàm tiền tố/hậu tố); `847c9eaa6`, `be3e9df99` (`[ST-1557]` tài liệu 5 ngữ/reference 5 ngữ 661/35 + upgrade guide `0.40→0.41`); `4ba8df5ec`, `3ad1db854526657874ed720d8a56b72f0ba628d7` (`[ST-1558]` chuẩn bị + chốt tài liệu phát hành = tag `v0.41.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.41.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1106`/`VD-1107`): tag annotated `v0.41.0` object `b0f6d3ae99b16c6eb03e03d10bd0eaf62dbb1d03` trỏ `3ad1db854526657874ed720d8a56b72f0ba628d7`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.41.0 14 asset ký Ed25519 (`SHA256SUMS` `81143dcc…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226104740` healthy + live check 5 ngữ/reference 661/`bytes.is_ascii`/`std/time`/wasm `b4f50db1…`/`/healthz` PASS. Bản **additive**, không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.41.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.40.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo `VD-1106`/`ADR-072`, `v0.41.0` là bản additive trên nền `v0.40.0` (`API-STD = 657/35`): thêm 4 hàm tiền tố/hậu tố vào `std/bytes`, khớp ngữ nghĩa `str` (`ST-560`/`VD-646`), đơn vị byte, nhị phân thật:

- `bytes.remove_prefix(data: bytes, prefix: bytes) -> bytes` — khớp đầu ⇒ phần còn lại; không khớp/prefix rỗng ⇒ nguyên `data`; không bao giờ lỗi.
- `bytes.remove_suffix(data: bytes, suffix: bytes) -> bytes` — khớp cuối ⇒ phần còn lại; không khớp/suffix rỗng ⇒ nguyên `data`; không bao giờ lỗi.
- `bytes.strip_prefix(data: bytes, prefix: bytes) -> bytes?` — khớp ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `prefix` rỗng ⇒ `Some(data)`.
- `bytes.strip_suffix(data: bytes, suffix: bytes) -> bytes?` — khớp ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `suffix` rỗng ⇒ `Some(data)`.
- `API-STD = 661/35` (`273 Result + 70 Option + 318 không kênh`); bất biến khác giữ nguyên (`API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, dependency ngoại lệ ADR-043, giữ ghim `rusqlite =0.37.0`). Triển khai module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/affix.rs` (21 dòng), `bytes.rs` 999 dòng, unit test `bytes/tests/st1556.rs` (98 dòng); cache.rs 999 dòng (0 tệp >1000). Minh bạch sổ: ở commit tag `3ad1db854`, `QUEUE` của `ST-1556..ST-1558` có `READY`; R231 ghi `status DONE` kèm `"queue": "READY"`, sổ lật `DONE` sau phát hành.

## 2. Kết quả theo lát

- **ST-1556** (`VD-1106`, `ADR-072`): triển khai `BytesRemovePrefix`/`BytesRemoveSuffix`/`BytesStripPrefix`/`BytesStripSuffix` trong `registry.rs`/`stdlib.rs`/`dispatch/bytes.rs` + module mới `affix.rs`, `API-STD = 661/35`; unit `dispatch::bytes` 27/27 (`st1556_remove_strip_prefix_suffix`), E2E `stdlib_it::bytes` `st1556_bytes_affix_parity` parity interp≡VM, `stdid_tests` 5/5 (`661/273/70/318`), `types_it` 66/66, `fmt_doc_v13` 23/23, `api_dong_bang` 3/3.
- **ST-1557** (`VD-1106`): README/docs overview 5 ngữ, `thu-vien-chuan`/`xu-ly-bytes-va-ma-hoa`, SPEC/COMPATIBILITY/CHANGELOG/VISUP, reference 5 ngữ + static web 661/35, upgrade guide `docs/vi/nang-cap-0.40-len-0.41.md`; `./vis-dev check` PASS (sửa từ khoá `none` trong ví dụ R6 thành `khong-khop`).
- **ST-1558** (`VD-1056`/`VD-1106`/`VD-1107`): bump `0.41.0` (giữ ghim `rusqlite =0.37.0`), cache `0.41.0+v041-2026-12-26-0.41-bytes-remove-strip-prefix-suffix` + khoá ghim `ab47d36e3e9cbe596c25cbe2e39ea93f7aad009494de922010aca5f1c78c763c`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `3ad1db854`** (`/home/ps/vislogs/release-v0.41.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `83ef6bf7…`); clippy `-D warnings` PASS (`clippy-tag.log` `e27ded34…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `e9c7fbc3…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `2adab1e5…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `b4f50db1fee80abe22617bd03eb3271989bf42f3e5b0c1afb46d4ae0090574b0`, thô 4.693.072 B → sau strip 3.977.958 B, gzip-9 đóng gói 1.385.501 B, search-index `3.107.353 B` 219 tài liệu sha `9dbc969b…`; `web-build-tag.log` `7958ce64…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `3c19c02b…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `3ad1db854`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5936/5936 (3 skipped), 222,8 s (`gate-macos-full.log` `5f2c38c7…`; đã dọn `/Users/mps/tmp/vis-*` trước khi chạy); Windows `psvn` full PASS (91 suite `test result: ok`, `WINDOWS_RC=0`; `gate-windows-full.log` `8e8d482a…`, `psvn` còn 32G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1020 s (`soak-10.log` `afdf9cd0…`, `soak-10-stdout.log` `2feed090…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s 7.703.724 ca / 174.097.889 token 0 vi phạm (`fuzz-parse-60s.log` `9115adb5…`), lex 30 s 3.115.776 ca / 56.092.581 token 0 hỏng (`fuzz-lex-30s.log` `7245e289…`), HTTP parser 60 s 3.947.546 ca, 0 vi phạm (`fuzz-http-60s.log` `c176c2fb…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.41.0` object `b0f6d3ae99b16c6eb03e03d10bd0eaf62dbb1d03` trỏ `3ad1db854`; build 4 host + VSIX `3ea5f8b8…`; ký Ed25519 14 asset (`release-assets.log` `78e0fc56…`, `SHA256SUMS` `81143dcc…`, `channel-stable.json` `be7fdc4f…`, `.sig` `27280ac7…`; archive Linux `25b9c798…` 9.334.659 B, macOS arm `42e05df4…` 8.313.135 B, macOS x64 `2678c5b4…` 8.955.526 B, Windows `7393235d…` 8.990.253 B); `sha256sum -c` 13/13 PASS (`release-check.log` `db737387…`); GitHub Release `Latest` 14 asset (`isDraft=false`, `isPrerelease=false`, `publishedAt 2026-12-26T01:47:15Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `db737387…`, `dl-diff.log` rỗng); E2E live cài `visup 0.41.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.41.0`, chạy thử `remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` → `63646566`/`61626364`/`63646566`/`khong-khop`, `release e2e ok` (`live-release-e2e.log` `4d911759…`).
- **Web**: deploy `build-20261226104740` (`web-deploy.log` `816fc615…`), live check PASS (`web-live-check-0410.log` `d4b0dda8…`): 5 ngữ home 200/22 chỗ `0.41.0`/0 chỗ `0.40.0`/có `remove_prefix`, reference 5 ngữ `ViScript 0.41.0 (phát hành 2026-12-26)`/661/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `b4f50db1…` khớp local, search-index `3.107.353 B` sha `9dbc969b…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.40-len-0.41` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. `std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.40.0` giữ nguyên. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-hir/src/stdlib/registry.rs`; `crates/vis-runtime/src/stdlib/{stdlib.rs,dispatch/bytes.rs,dispatch/bytes/affix.rs,dispatch/bytes/tests.rs,dispatch/bytes/tests/st1556.rs,stdid_tests.rs}`; `crates/vis-types/tests/types_it/stdlib_ty.rs`; `crates/vis-cli/tests/{cli_it/fmt_doc_v13.rs,cli_it/st289_version.rs,stdlib_it/bytes.rs}`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `crates/vis-loader/src/cache.rs`; `agent/API-STD.txt`; `docs/adr/ADR-072-bytes-strip-remove-prefix-suffix.md`; docs 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.40-len-0.41.md`; `web/server/static/*/{index.html,guide/reference.html,guide/mini-game.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.41.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): nếu còn thời gian, tiếp tục chu kỳ `v0.42.0` với lát nhỏ an toàn; chốt `VD`/ADR trước khi làm, chạy Pre-Freeze đầy đủ rồi phát hành; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
