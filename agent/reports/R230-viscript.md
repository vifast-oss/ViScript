<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R230: `v0.40.0` — `bytes.is_empty`/`repeat`/`reverse` và phát hành `0.x`

- **Round:** R230 (nối R229)
- **Mốc mã**: `c22b1178f` (`[ST-00]` `VD-1104`/`ADR-071`, `QUEUE ST-1553..1555`); `4af4c48e2` (`[ST-1553]` `bytes.is_empty`/`repeat`/`reverse`); `d042e8440` (`[ST-1554]` tài liệu 5 ngữ/reference 5 ngữ 657/35 + upgrade guide `0.39→0.40`); `e26960f44`, `1c026ff8fa4675e8d0edf56661e1dfe7d26aa142` (`[ST-1555]` chuẩn bị + chốt tài liệu phát hành = tag `v0.40.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.40.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1104`/`VD-1105`): tag annotated `v0.40.0` object `0d250043839a233cef15a41d77bafa62cacaee52` trỏ `1c026ff8fa4675e8d0edf56661e1dfe7d26aa142`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.40.0 14 asset ký Ed25519 (`SHA256SUMS` `69098db8…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226094803` healthy + live check 5 ngữ/reference 657/`bytes.is_empty`/`std/time`/wasm `56abf6c0…`/`/healthz` PASS. Bản **additive**, không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.40.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.39.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo `VD-1104`/`ADR-071`, `v0.40.0` là bản additive trên nền `v0.39.0` (`API-STD = 654/35`): thêm 3 thao tác cơ bản vào `std/bytes`:

- `bytes.is_empty(data: bytes) -> bool` — `true` ⇔ `data` rỗng; không trap, không kênh lỗi.
- `bytes.repeat(data: bytes, n: int) -> bytes` — nối `n` bản sao theo byte; `n < 0` ⇒ trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `b""` với mọi `n >= 0` (kể cả `n` rất lớn, không treo); tổng byte vượt `MAX_BYTES` (10^7) ⇒ trap tài nguyên (tính bằng `u128` trước khi cấp phát); cùng quy ước `str.repeat`.
- `bytes.reverse(data: bytes) -> bytes` — đảo thứ tự byte (`b"abc"` ⇒ `b"cba"`; `b""` ⇒ `b""`; byte `0x00`/`0x80..=0xFF` giữ nguyên); nhị phân thật.
- Không kênh lỗi, không trần mới (ngoài `MAX_BYTES` của repeat); `API-STD = 657/35` (`273 Result + 68 Option + 316 không kênh`); bất biến khác giữ nguyên (`API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, dependency ngoại lệ ADR-043, giữ ghim `rusqlite =0.37.0`). Triển khai module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/ops.rs` (48 dòng), `bytes.rs` 997 dòng, unit test `bytes/tests/st1553.rs` (55 dòng); cache.rs 997 dòng (0 tệp >1000). Minh bạch sổ: ở commit tag `1c026ff8f`, `QUEUE` của `ST-1553..ST-1555` có `READY`; R230 ghi `status DONE` kèm `"queue": "READY"`, sổ lật `DONE` sau phát hành.

## 2. Kết quả theo lát

- **ST-1553** (`VD-1104`, `ADR-071`): triển khai `BytesIsEmpty`/`BytesRepeat`/`BytesReverse` trong `registry.rs`/`stdlib.rs`/`dispatch/bytes.rs` + module mới `ops.rs`, `API-STD = 657/35`; unit `dispatch::bytes` 26/26 (`st1553_is_empty_repeat_reverse`: rỗng, lặp 0/nhiều/rỗng `i64::MAX`, `n < 0` Err, vượt `MAX_BYTES` Err, `reverse` thường/nhị phân/đối xứng), E2E `stdlib_it::bytes` `st1553_bytes_is_empty_repeat_reverse_parity` parity interp≡VM + trap `VS0501` `bytes.repeat` n âm, `stdid_tests` 5/5 (`657/273/68/316`), `types_it` 66/66, `fmt_doc_v13` 23/23, `api_dong_bang` 3/3.
- **ST-1554** (`VD-1104`): README/docs overview 5 ngữ, `thu-vien-chuan`/`xu-ly-bytes-va-ma-hoa`, SPEC/COMPATIBILITY/CHANGELOG/VISUP, reference 5 ngữ + static web 657/35, upgrade guide `docs/vi/nang-cap-0.39-len-0.40.md`; `./vis-dev check` PASS.
- **ST-1555** (`VD-1056`/`VD-1104`/`VD-1105`): bump `0.40.0` (giữ ghim `rusqlite =0.37.0`), cache `0.40.0+v040-2026-12-26-0.40-bytes-is-empty-repeat-reverse` + khoá ghim `87a9a162edcc3b274cb494f9e399eddccd0fd9a6642537cb87346a0292e7a97c`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `1c026ff8f`** (`/home/ps/vislogs/release-v0.40.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `eb42ea99…`); clippy `-D warnings` PASS (`clippy-tag.log` `ba1a83bc…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `1aa461c0…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `fbf18f05…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `56abf6c0be41fb4302192b53c4c32511e20457c3a6e2b797c17e833c5d0f0c10`, thô 4.699.004 B → sau strip 3.980.537 B, gzip-9 đóng gói 1.385.887 B, search-index `3.092.976 B` 217 tài liệu sha `d585ede1…`; `web-build-tag.log` `b5524c00…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `2cee1e12…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `1c026ff8f`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5934/5934 (3 skipped), 227,4 s (`gate-macos-full.log` `f0b742f0…`; đã dọn `/Users/mps/tmp/vis-*` trước khi chạy); Windows `psvn` full PASS (91 suite `test result: ok`, `WINDOWS_RC=0`; `gate-windows-full.log` `0d86f496…`, `psvn` còn 41G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1020 s (`soak-10.log` `b3b79360…`, `soak-10-stdout.log` `c4b8cd5f…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s 7.683.633 ca / 173.643.262 token 0 vi phạm (`fuzz-parse-60s.log` `7d9499db…`), lex 30 s 3.114.240 ca / 56.063.980 token 0 hỏng (`fuzz-lex-30s.log` `22015104…`), HTTP parser 60 s 3.962.626 ca, 0 vi phạm (`fuzz-http-60s.log` `15353436…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.40.0` object `0d250043839a233cef15a41d77bafa62cacaee52` trỏ `1c026ff8f`; build 4 host + VSIX `3ae24898…`; ký Ed25519 14 asset (`release-assets.log` `55cc4269…`, `SHA256SUMS` `69098db8…`, `channel-stable.json` `22013568…`, `.sig` `6d74b1da…`; archive Linux `a67c0660…` 9.331.984 B, macOS arm `4489a445…` 8.309.806 B, macOS x64 `aef04cd4…` 8.953.134 B, Windows `dfb6d599…` 8.987.535 B); `sha256sum -c` 13/13 PASS (`release-check.log` `85b32b3c…`); GitHub Release `Latest` 14 asset (`isDraft=false`, `isPrerelease=false`, `publishedAt 2026-12-26T00:43:27Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `85b32b3c…`, `dl-diff.log` rỗng); E2E live cài `visup 0.40.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.40.0`, chạy thử `is_empty`/`repeat`/`reverse` → `true`/`false`/`616261626162`/(rỗng)/`636261`/`ff8000`, `release e2e ok` (`live-release-e2e.log` `45beaec7…`).
- **Web**: deploy `build-20261226094803` (`web-deploy.log` `132e1b00…`), live check PASS (`web-live-check-0400.log` `2141ab62…`): 5 ngữ home 200/22 chỗ `0.40.0`/0 chỗ `0.39.0`, reference 5 ngữ `ViScript 0.40.0`/657/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `56abf6c0…` khớp local, search-index `3.092.976 B` sha `d585ede1…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.39-len-0.40` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. `std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.39.0` giữ nguyên. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-hir/src/stdlib/registry.rs`; `crates/vis-runtime/src/stdlib/{stdlib.rs,dispatch/bytes.rs,dispatch/bytes/ops.rs,dispatch/bytes/tests.rs,dispatch/bytes/tests/st1553.rs,stdid_tests.rs}`; `crates/vis-types/tests/types_it/stdlib_ty.rs`; `crates/vis-cli/tests/{cli_it/fmt_doc_v13.rs,cli_it/st289_version.rs,stdlib_it/bytes.rs}`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `crates/vis-loader/src/cache.rs`; `agent/API-STD.txt`; `docs/adr/ADR-071-bytes-is-empty-repeat-reverse.md`; docs 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.39-len-0.40.md`; `web/server/static/*/{index.html,guide/reference.html,guide/mini-game.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.40.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): nếu còn thời gian, tiếp tục chu kỳ `v0.41.0` với lát nhỏ an toàn; chốt `VD`/ADR trước khi làm, chạy Pre-Freeze đầy đủ rồi phát hành; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
