<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R221: `v0.31.0` — `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` và phát hành `0.x`

- **Round:** R221 (nối R220)
- **Mốc mã**: `10c9cf402` (`[ST-00]` `VD-1086`/`ADR-062`, `QUEUE ST-1526..1528`); `fb8ce3427` (`[ST-1526]` 3 hàm ASCII case); `f1e2ac699` (`[ST-1527]` tài liệu 5 ngữ/reference 5 ngữ 635/35 + upgrade guide `0.30→0.31`); `89454291e` (`[ST-1528]` chuẩn bị phát hành `0.31.0`), `66885099fe61a26bb12d383cc51d10701d3c7242` (`[ST-1528]` chốt tài liệu phát hành = tag `v0.31.0`).
- **Ngày:** 2026-12-25
- **Trạng thái:** **`v0.31.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1086`/`VD-1087`): tag annotated `v0.31.0` object `33a7b745cbe682da86bf06509a3542ad417d536b` trỏ `66885099fe61a26bb12d383cc51d10701d3c7242`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.31.0 14 asset ký Ed25519 (`SHA256SUMS` `958f8711…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226010835` healthy + live check 5 ngữ/reference 635/`bytes.eq_ignore_ascii_case`/`bytes.to_ascii_lowercase`/`bytes.to_ascii_uppercase`/`std/time`/wasm `a5b40bb8…`/`/healthz` PASS. Bản **additive**, không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.31.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.30.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo `VD-1086`/`ADR-062`, `v0.31.0` là bản additive trên nền `v0.30.0` (`API-STD = 632/35`): thêm 3 hàm xử lý chữ cái ASCII vào `std/bytes`:

- `bytes.eq_ignore_ascii_case(a: bytes, b: bytes) -> bool` — `true` khi và chỉ khi `a.len() == b.len()` và mọi cặp byte khớp sau khi hạ ASCII `A-Z`/`a-z`; byte không phải chữ cái ASCII phải giống hệt (kể cả `@`, `[`, `0x7F`, `0x80..=0xFF`); `b""` với `b""` ⇒ `true`, khác độ dài ⇒ `false`.
- `bytes.to_ascii_lowercase(data: bytes) -> bytes` — bản sao với `A-Z` → `a-z`; mọi byte khác giữ nguyên; cùng độ dài.
- `bytes.to_ascii_uppercase(data: bytes) -> bytes` — bản sao với `a-z` → `A-Z`; mọi byte khác giữ nguyên; cùng độ dài.
- Cả ba tuyến tính, nhị phân thật, không kênh lỗi, không trần mới. `API-STD = 635/35` (`273 Result + 67 Option + 295 không kênh`); bất biến khác giữ nguyên (`API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, dependency ngoại lệ ADR-043). Minh bạch sổ: ở commit tag `66885099f`, `QUEUE` của `ST-1526..ST-1528` có `READY` ở cột trạng thái; R221 ghi `status DONE` kèm `"queue": "READY"`, sổ lật `DONE` ở commit sau phát hành.

## 2. Kết quả theo lát

- **ST-1526** (`VD-1086`, `ADR-062`): triển khai 3 hàm trong `registry.rs`/`stdlib.rs`/`dispatch/bytes.rs`, `API-STD = 635/35`; unit `dispatch::bytes` 17/17 (`st1526_ascii_case`), E2E `st1526_bytes_ascii_case_parity` parity interp≡VM, `stdid_tests` 5/5 (`635/273/67/295`), `types_it` 233/233, `fmt_doc_v13` 23/23, `api_dong_bang` 3/3.
- **ST-1527** (`VD-1086`): README/docs overview 5 ngữ, `thu-vien-chuan`/`xu-ly-bytes-va-ma-hoa`, SPEC/COMPATIBILITY/CHANGELOG/VISUP, reference 5 ngữ + static web 635/35, upgrade guide `docs/vi/nang-cap-0.30-len-0.31.md`; `./vis-dev check` PASS.
- **ST-1528** (`VD-1056`/`VD-1086`/`VD-1087`): bump `0.31.0` (Cargo/workspace/web/vscode/tests), cache `0.31.0+v031-2026-12-25-0.31-bytes-ascii-case` + khoá ghim `fbfff0bd1ca0f8e51abfabe488961bfd330519812a5e01db5afa1491244d952a`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `66885099f`** (`/home/ps/vislogs/release-v0.31.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `d106b106…`); clippy `-D warnings` PASS (`clippy-tag.log` `2fa0b47b…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `c97be522…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `f1b68269…`); `bin/vis-targets --wasm` PASS (`targets-wasm.log` `d9a13080…`); `bin/vis-web-build --apply` PASS (wasm `a5b40bb8d73afa21c14be15ab829b4fc8d9cf1bd0e4cc59c049459e9711389a0`, sau strip `3.970.755 B`, gzip-9 `1.384.061 B`, search-index `2.963.005 B` 199 tài liệu; `web-build-tag.log` `79cda414…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `c61268e9…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `66885099f`**: Linux local PASS (gate/clippy/vis-diff/workspace); macOS `mps` full PASS ngay lần đầu 5915/5915 (3 skipped) 574,1 s (`gate-macos-full.log` `9e93f79c…`, `gate-macos-stdout.log` `747f2954…`, WASI 30/30); Windows `psvn` full PASS (stdout 91 suite `test result: ok`, `WINDOWS_RC=0`; `gate-windows-stdout.log` `5ccd8053…`, `psvn` còn 131G trống).
- **Soak 10 vòng**: lần đầu PASS 10/10 OK 1008 s (`soak-10.log` `4917b365…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2).
- **Fuzz ngắn**: parser 60 s 7.774.559 ca / 175.607.097 token 0 vi phạm (`fuzz-parse-60s.log` `392de85f…`), lex 30 s 3.146.240 ca / 56.640.779 token 0 hỏng (`fuzz-lex-30s.log` `812af6ac…`), HTTP parser 60 s 3.990.216 ca 0 vi phạm (`fuzz-http-60s.log` `72a1be9a…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.31.0` object `33a7b745cbe682da86bf06509a3542ad417d536b` trỏ `66885099f`; build 4 host + VSIX `f21b3086…`; ký Ed25519 14 asset (`release-assets.log` `5b52e737…`, `SHA256SUMS` `958f8711…`, `channel-stable.json` `3af7a940…`, `.sig` `49c8d2e7…`; archive Linux `e3c39d00…` 9.330.841 B, macOS arm `af0c1862…` 8.306.674 B, macOS x64 `72248789…` 8.947.973 B, Windows `680e1ebc…` 8.982.844 B); `sha256sum -c` 13/13 PASS (`release-check.log` `11146a7e…`); GitHub Release `Latest` 14 asset (`isDraft=false`, `isPrerelease=false`, `publishedAt 2026-12-25T16:08:10Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `11146a7e…`, `dl-diff.log` rỗng); E2E live cài `visup 0.31.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.31.0`, chạy thử `to_ascii_lowercase` → `616263007f80ff7a7a405b`, `to_ascii_uppercase` → `414243007f80ff5a5a607b`, `eq_ignore_ascii_case(b"AbC", b"aBc")` → `true`, `b"abc"`/`b"abd"` → `false`, `b"\x00\xff"`/`b"\x00\xfe"` → `false`, `release e2e ok` (`live-release-e2e.log` `94ac6345…`).
- **Web**: deploy `build-20261226010835` (`web-deploy.log` `214cd0bd…`), live check PASS (`web-live-check-0310.log` `ef0f5424…`): 5 ngữ home 200/22 chỗ `0.31.0`/0 chỗ `0.30.0`/có `eq_ignore_ascii_case`+`to_ascii_lowercase`, reference 5 ngữ `ViScript 0.31.0`/635/`bytes.eq_ignore_ascii_case`/`bytes.to_ascii_lowercase`/`bytes.to_ascii_uppercase`/`std/time`, `/healthz {"ok":true}`, wasm sha `a5b40bb8…` khớp local, search-index `2.963.005 B` sha `c99118b3…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.30-len-0.31` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. `std/bytes` không thêm charset/chuẩn hoá Unicode, `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.30.0` giữ nguyên. Không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-hir/src/stdlib/registry.rs`; `crates/vis-runtime/src/stdlib/{stdlib.rs,dispatch/bytes.rs,dispatch/bytes/tests.rs,stdid_tests.rs}`; `crates/vis-types/tests/types_it/stdlib_ty.rs`; `crates/vis-cli/tests/{cli_it/fmt_doc_v13.rs,cli_it/st289_version.rs,stdlib_it/bytes.rs}`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `crates/vis-loader/src/cache.rs`; `agent/API-STD.txt`; `docs/adr/ADR-062-bytes-ascii-case.md`; docs 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.30-len-0.31.md`; `web/server/static/*/{index.html,guide/reference.html,guide/mini-game.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-25-v0.31.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): nếu còn thời gian, tiếp tục chu kỳ `v0.32.0` với lát nhỏ an toàn — cân nhắc nhóm `bytes.rsplitn`/`bytes.split_inclusive`/`bytes.split_terminator` (non-goal còn lại) hoặc `bytes.is_ascii*`/`starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` (cặp so khớp ASCII mới thêm), hoặc tối ưu hiệu năng có đo / ổn định hoá flake; chốt `VD`/ADR trước khi làm, chạy Pre-Freeze đầy đủ rồi phát hành; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
