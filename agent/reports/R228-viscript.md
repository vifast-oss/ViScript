<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R228: `v0.38.0` — `bytes.is_ascii*` và phát hành `0.x`

- **Round:** R228 (nối R227)
- **Mốc mã**: `eab0d0d39` (`[ST-00]` `VD-1100`/`ADR-069`, `QUEUE ST-1547..1549`); `1554e6ebe` (`[ST-1547]` `bytes.is_ascii*` 5 vị từ); `62f7aeab7` (`[ST-1548]` tài liệu 5 ngữ/reference 5 ngữ 648/35 + upgrade guide `0.37→0.38`); `ec7e8fa92`, `c2e79186d`, `27601903ea54b043fe4e30867a710f9c9c68ca98` (`[ST-1549]` chuẩn bị + chốt tài liệu phát hành = tag `v0.38.0`).
- **Ngày:** 2026-12-25
- **Trạng thái:** **`v0.38.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1100`/`VD-1101`): tag annotated `v0.38.0` object `977c5b4b8be0adc4d0a3fd0be8c191fb438fd02a` trỏ `27601903ea54b043fe4e30867a710f9c9c68ca98`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.38.0 14 asset ký Ed25519 (`SHA256SUMS` `83635d58…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226073446` healthy + live check 5 ngữ/reference 648/`bytes.is_ascii`/`std/time`/wasm `8603e982…`/`/healthz` PASS. Bản **additive**, không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.38.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.37.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo `VD-1100`/`ADR-069`, `v0.38.0` là bản additive trên nền `v0.37.0` (`API-STD = 643/35`): thêm 5 vị từ ASCII vào `std/bytes`:

- `bytes.is_ascii(data: bytes) -> bool` — `true` ⇔ mọi byte `< 0x80`; `data` rỗng ⇒ `true`; byte `0x80..=0xFF` bất kỳ ⇒ `false`.
- `bytes.is_ascii_digit(data: bytes) -> bool` — không rỗng và mọi byte thuộc `0-9`.
- `bytes.is_ascii_alphabetic(data: bytes) -> bool` — không rỗng và mọi byte thuộc `A-Z`/`a-z`.
- `bytes.is_ascii_alphanumeric(data: bytes) -> bool` — không rỗng và mọi byte thuộc `0-9`/`A-Z`/`a-z`.
- `bytes.is_ascii_whitespace(data: bytes) -> bool` — không rỗng và mọi byte thuộc đúng tập Rust `u8::is_ascii_whitespace`: space `0x20`, TAB `0x09`, LF `0x0A`, FF `0x0C`, CR `0x0D`; **không** gồm VT `0x0B`, NUL `0x00`, NBSP `0xA0`, byte `>= 0x80`.
- Bốn vị từ nhóm theo quy ước `str.is_ascii*`: rỗng ⇒ `false`; một byte sai bất kỳ vị trí ⇒ `false`; nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 648/35` (`273 Result + 68 Option + 307 không kênh`); bất biến khác giữ nguyên (`API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, dependency ngoại lệ ADR-043). Triển khai trong module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/ascii_pred.rs` (23 dòng) để `bytes.rs` giữ **999 dòng** (<1000; `repl.rs` 975; `cache.rs` 990), unit test tách `bytes/tests/st1547.rs` (65 dòng) giữ 0 tệp >1000. Minh bạch sổ: ở commit tag `27601903e`, `QUEUE` của `ST-1547..ST-1549` có `READY`; R228 ghi `status DONE` kèm `"queue": "READY"`, sổ lật `DONE` sau phát hành.

## 2. Kết quả theo lát

- **ST-1547** (`VD-1100`, `ADR-069`): triển khai 5 `BytesIsAscii*` trong `registry.rs`/`stdlib.rs`/`dispatch/bytes.rs` + module `ascii_pred.rs`, `API-STD = 648/35`; unit `dispatch::bytes` 24/24 (`st1547_is_ascii_predicates`: đối chiếu toàn bộ 256 byte cho từng vị từ với bảng Rust, rỗng/trộn/ngưỡng `0x7F`/`0x80`/`0xFF`, whitespace không VT/NUL/NBSP/≥`0x80`), E2E `stdlib_it::bytes` `st1547_bytes_is_ascii_parity` parity interp≡VM, `stdid_tests` 5/5 (`648/273/68/307`), `types_it` 66/66, `fmt_doc_v13` 23/23, `api_dong_bang` 3/3.
- **ST-1548** (`VD-1100`): README/docs overview 5 ngữ, `thu-vien-chuan`/`xu-ly-bytes-va-ma-hoa`, SPEC/COMPATIBILITY/CHANGELOG/VISUP, reference 5 ngữ + static web 648/35, upgrade guide `docs/vi/nang-cap-0.37-len-0.38.md`; `./vis-dev check` PASS.
- **ST-1549** (`VD-1056`/`VD-1100`/`VD-1101`): bump `0.38.0` (giữ ghim `rusqlite =0.37.0`), cache `0.38.0+v038-2026-12-25-0.38-bytes-is-ascii` + khoá ghim `00359975b86e40572bc6665b7d6b048101badce27dd76cabcb900da34a0ab25a`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `27601903e`** (`/home/ps/vislogs/release-v0.38.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `f4202968…`); clippy `-D warnings` PASS (`clippy-tag.log` `855bd84c…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `a35c827a…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `c45bf262…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `8603e9825ee2e78b406169e56498a0fc7f645dac8f7bd201a55b89ba04df7b4c`, thô 4.698.153 B → sau strip 3.978.004 B, gzip-9 đóng gói 1.385.627 B, search-index `3.066.162 B` 213 tài liệu sha `14790cd5…`; `web-build-tag.log` `051c231a…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `6a69b1c8…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `27601903e`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5930/5930 (3 skipped), 228,8 s (`gate-macos-full.log` `9bdcd7bc…`; đã dọn `/Users/mps/tmp/vis-*` trước khi chạy); Windows `psvn` full PASS (91 suite `test result: ok`, `WINDOWS_RC=0`; `gate-windows-full.log` `e5a98468…`, `psvn` còn 59G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1021 s (`soak-10.log` `5740ea22…`, `soak-10-stdout.log` `44c25b21…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2; không flake).
- **Fuzz ngắn**: parser 60 s 7.585.306 ca / 171.428.089 token 0 vi phạm (`fuzz-parse-60s.log` `0611aeda…`), lex 30 s 3.106.048 ca / 55.916.543 token 0 hỏng (`fuzz-lex-30s.log` `09016261…`), HTTP parser 60 s 3.995.051 ca, 0 vi phạm (`fuzz-http-60s.log` `f3058ff6…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.38.0` object `977c5b4b8be0adc4d0a3fd0be8c191fb438fd02a` trỏ `27601903e`; build 4 host + VSIX `a1322b81…`; ký Ed25519 14 asset (`release-assets.log` `fe182feb…`, `SHA256SUMS` `83635d58…`, `channel-stable.json` `ab9308e6…`, `.sig` `f081d75e…`; archive Linux `e1dea729…` 9.335.009 B, macOS arm `c3e66e17…` 8.309.190 B, macOS x64 `42589581…` 8.954.144 B, Windows `c4b3c9a7…` 8.987.399 B); `sha256sum -c` 13/13 PASS (`release-check.log` `e7e3b576…`); GitHub Release `Latest` 14 asset (`isDraft=false`, `isPrerelease=false`, `publishedAt 2026-12-25T22:34:23Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `e7e3b576…`, `dl-diff.log` rỗng); E2E live cài `visup 0.38.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.38.0`, chạy thử `is_ascii*` → `true`/`true`/`false`/`true`/`true`/`false`, `release e2e ok` (`live-release-e2e.log` `6186f423…`).
- **Web**: deploy `build-20261226073446` (`web-deploy.log` `50a60fe0…`), live check PASS (`web-live-check-0380.log` `8ec9fbf6…`): 5 ngữ home 200/22 chỗ `0.38.0`/0 chỗ `0.37.0`/có `is_ascii`, reference 5 ngữ `ViScript 0.38.0`/648/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `8603e982…` khớp local, search-index `3.066.162 B` sha `14790cd5…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.37-len-0.38` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. `std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.37.0` giữ nguyên. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-hir/src/stdlib/registry.rs`; `crates/vis-runtime/src/stdlib/{stdlib.rs,dispatch/bytes.rs,dispatch/bytes/ascii_pred.rs,dispatch/bytes/tests.rs,dispatch/bytes/tests/st1547.rs,stdid_tests.rs}`; `crates/vis-types/tests/types_it/stdlib_ty.rs`; `crates/vis-cli/tests/{cli_it/fmt_doc_v13.rs,cli_it/st289_version.rs,stdlib_it/bytes.rs}`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `crates/vis-loader/src/cache.rs`; `agent/API-STD.txt`; `docs/adr/ADR-069-bytes-is-ascii.md`; docs 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.37-len-0.38.md`; `web/server/static/*/{index.html,guide/reference.html,guide/mini-game.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-25-v0.38.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): nếu còn thời gian, tiếp tục chu kỳ `v0.39.0` với lát nhỏ an toàn; chốt `VD`/ADR trước khi làm, chạy Pre-Freeze đầy đủ rồi phát hành; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
