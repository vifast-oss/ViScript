<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R281: `v0.91.0` — bốn tính năng lớn: `std/decimal`, HTTP multipart nhị phân, GET bytes theo redirect, nhãn vòng lặp

- **Round:** R281 (nối R280)
- **Mốc mã**: `[ST-1706]`..`[ST-1711]` (`VD-1207`..`VD-1211`, `ADR-122`..`ADR-125`, `QUEUE ST-1706..ST-1711`); `a3dd940dd` (code/tests/bump/cache), `52476bc2a` (tài liệu 5 ngữ/web/reference/ADR/sổ), `ed41b6f9d` (chốt tài liệu phát hành = tag `v0.91.0`).
- **Ngày:** 2026-12-30
- **Trạng thái:** **`v0.91.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1207`..`VD-1211`): tag annotated `v0.91.0` object `3090184ad2bc30a623b2991ffce94aff7c56541e` trỏ `ed41b6f9d2946ac6485df02d9677f832b9f5439e`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `6e86d75f84850767037b0ea9c28f54cae2c208a16614ec402e7db36e7741774b`, publishedAt `2026-12-30T02:04:39Z`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261230110617` + live check 22/22 + browser QA PASS.

## 1. Bối cảnh & phạm vi

- `std/decimal` (`ST-1706`, `VD-1207`, `ADR-122`): module thứ 36, 16 hàm (`parse`/`from_int`/`from_parts`/`to_str`/`to_float`/`add`/`sub`/`mul`/`div`/`round`/`neg`/`abs`/`cmp`/`is_zero`/`scale`/`mantissa`) trên bản ghi dựng sẵn `Decimal { mantissa: int, scale: int }` (`RecId(4)`), `mantissa / 10^scale`, scale `0..=18`, chuẩn hoá bỏ số 0 thừa, làm tròn nửa ra xa 0, tràn/chia 0/sai dữ liệu ⇒ `Err(Error)`; chưa literal/operator hạng nhất.
- HTTP multipart nhị phân (`ST-1707`, `VD-1208`, `ADR-123`): `http.parse_multipart_bytes(str, bytes)`/`http.multipart_encode(list[MultipartPart], str)` với bản ghi `MultipartPart { name, filename, content_type, body: bytes }` (`RecId(5)`), giữ nguyên byte, trần 8 MiB/1024 phần, boundary/CTL ⇒ `Err`; `parse_multipart` văn bản cũ giữ nguyên.
- GET bytes theo redirect (`ST-1708`, `VD-1208`, `ADR-124`): `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout`; theo tối đa 5 redirect, trả map `{status, headers, body: bytes}` mã cuối kể cả 4xx/5xx/304, gzip chỉ 2xx, thiếu `Location` trả mã gốc, quá 5 ⇒ `Err`, H1/H2 sync + async `DayDuBytes.theo_huong`, cap fail-closed.
- Nhãn vòng lặp (`ST-1709`, `VD-1209`, `ADR-125`): `ten: for/while/loop` + `break ten`/`continue ten`; kiểm tĩnh nhãn đang mở trong cùng hàm (reset ở biên hàm/lambda), parity interp ≡ VM, giữ `defer`/`scope`; VM `loop_ends: HashMap<usize,(usize,bool)>` để `continue` nhãn cắt iterator vòng trong.
- Bất biến: `API-STD = 685/36` (`685 = 286 Result + 70 Option + 329 không kênh`), `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, 0 dep Cargo ngoài workspace mới (ngoại lệ ADR-043), ghim `rusqlite =0.37.0`; nhãn cache `0.91.0+v091-2026-12-30-0.91-decimal-multipart-redirect-labels`, khoá `539cdb957983ec156be14ff4f1acb1e70079b24704caa4471f4e476b5b874e9d`.

## 2. Kết quả theo lát

- **ST-1706**: code/unit test `decimal.rs` + parity interp ≡ VM `st1706_decimal_parity`.
- **ST-1707**: code/unit test multipart nhị phân `http_multipart.rs` + parity `st1707_multipart_bytes_parity`.
- **ST-1708**: code/test redirect sync+async (`bytes_follow.rs`, `bytes_follow_tests.rs` 3 ca, `async_http_tests.rs` 1 ca; `vis-http --lib` 4 test redirect PASS).
- **ST-1709**: code/test nhãn vòng lặp `st1709_nhan_vong_break_continue_parity` + lỗi tĩnh nhãn lạ; `vis-interp --lib` 36/36, `vis-vm --lib` 49/49, `vis-runtime --lib` 503/503, `vis-types --test types_it` 233/233.
- **ST-1710**: bump `0.91.0` workspace/web/vscode/tests + cache label/key; tài liệu 5 ngữ/reference 5 ngữ 685/36, upgrade guide `docs/vi/nang-cap-0.90-tinh-nang-0.91.md`, ADR-122..125, CHANGELOG/COMPATIBILITY/SPEC/VISUP/static web; `./vis-dev check` PASS.
- **ST-1711**: Pre-Freeze trên `ed41b6f9d`, tag/push `main`+tag, build 4 host + VSIX, ký 14 asset Ed25519, GitHub Release `Latest`, tải lại verify + E2E live, deploy web + live check + browser QA, sổ sau phát hành `VD-1211`/R281.

## 3. Bằng chứng cổng & phát hành

- **Local `ed41b6f9d`**: `./vis-dev check` PASS (`73503691…`); clippy workspace `-D warnings` PASS (`5aaa4793…`); `./vis-dev gate --fast` PASS (`b37ab9bb…`); `vis-diff 100k lech=0` seed `3523158054`, 90,7 s (`322f1062…`); `cargo test --workspace --no-fail-fast` PASS 6015 passed/0 failed/5 ignored (`744fa3d2…`); `vis-targets --wasm` PASS (`d9a13080…`: core PASS=49 EXPECTED_RED=0, sqlite PASS=47 EXPECTED_RED=2, sem 390/390, suite 30/30, conformance 404×2); `vis-web-build --apply` PASS (`47d283c9…`: wasm thô 4.787.646 B → strip 4.052.195 B sha `5d94a9de…`, gzip-9 1.407.211 B đóng gói 1.407.220 B, search-index 3.693.910 B 322 tài liệu sha `d904cf01…`, dist `SHA256SUMS` `9eeffe2e…`); web-sync/docs-check/state-check/report-check PASS; release-assets self-test PASS (`6bc41b36…`).
- **3-OS full**: macOS `mps` PASS 5981/5981 (3 slow, 3 skipped), nextest 218,0 s, tổng 584,6 s (`gate-macos-full.log` `10e7d571…`); Windows `psvn` PASS 5870 passed/0 failed/4 ignored + host_conformance ×2 + targets (`gate-windows-full.log` `d1d77c49…`); Linux local.
- **Soak & fuzz**: soak 10/10 OK 1056 s không flake (`soak-10.log` `cb57c177…`, stdout `e46955a5…`). Fuzz ngắn: parser 60 s seed 20261230 7.605.933 ca/171.860.458 token 0 vi phạm (`584c30f3…`); lex 30 s seed 20261230 3.074.816 ca/55.331.170 token 0 hỏng, 25/25 kind (`1a6567e9…`); HTTP 60 s 18.483.093 ca 0 vi phạm (`0cc90ced…`).
- **Asset & Release**: tag annotated `v0.91.0` object `3090184ad2bc30a623b2991ffce94aff7c56541e` → `ed41b6f9d2946ac6485df02d9677f832b9f5439e`; 14 asset ký Ed25519 (`SHA256SUMS` `6e86d75f…`, `channel-stable.json` `a32dbea4…`, `.sig` `04d0539d…`, `release-assets.log` `bb2cee8a…`); `sha256sum -c` PASS 13/13 (`301738b9…`); `gh release create --latest --verify-tag` PASS, `publishedAt 2026-12-30T02:04:39Z`; tải lại 14 asset verify 13/13 (`dl-verify.log` `301738b9…`); E2E live `install.sh` (`sha256=db195934…`) → `visup/vis 0.91.0`, smoke `std/decimal` + nhãn vòng lặp ra `dec=9.375`/`nhan=10` (`91cc41d6…`).
- **Web**: deploy `build-20261230110617` (`web-deploy.log` `14d0f2da…`); live check PASS 22/22 (`ef4036a9…`): 5 ngữ home 200/22 chỗ `0.91.0`/0 chỗ `0.90.0`, reference 5 ngữ 685/`std/decimal`/`std/time`/`/healthz`, wasm `5d94a9de…` 4.052.195 B khớp local, search-index 3.693.910 B sha `d904cf01…` khớp local, redirect en/ko 302; browser QA live PASS (`82d7971d…`): playground chạy `std/decimal` + nhãn vòng lặp ra `dec=9.375`/`nhan=10`, không stderr; `/ko/guide/reference` 685 + `std/decimal`.

## 4. Non-goal & giới hạn trung thực

`Decimal` chưa literal/operator hạng nhất/JSON/Show; `http.request_bytes*`/`get_resp_bytes*` không tự redirect (dùng biến thể redirect mới); multipart chưa streaming/upload dòng lớn; `get_bytes*` chỉ GET; chưa TLS/HTTP2 server; chưa `Future[T]`/`Iterator[T]`/`for await`, `@cfg`/`@json`, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage lcov, ViShell job control; **chưa chạy soak 24h/fuzz 8h** cho bản này (chạy soak 10 vòng + fuzz ngắn theo Pre-Freeze).

## 5. Tệp thay đổi chính

`crates/vis-runtime/src/stdlib/dispatch/decimal.rs`; `crates/vis-runtime/src/stdlib/http_multipart.rs`; `crates/vis-http/src/bytes_follow.rs` + `bytes_follow_tests.rs` + `async_http/*`; parser/HIR/tyck/bytecode/interp/VM nhãn vòng lặp; `crates/vis-cli/tests/stdlib_it/st1706_tinh_nang_v091.rs`; `crates/vis-cli/tests/lang_it/st1709_nhan_vong.rs`; `agent/API-STD.txt`; docs 5 ngữ/reference 5 ngữ; `docs/vi/nang-cap-0.90-tinh-nang-0.91.md`; `docs/adr/ADR-122..125`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; `agent/JOURNAL/2026-12-30-v0.91.0-release.md`; `/home/ps/vislogs/release-v0.91.0/`.

## 6. Việc tiếp theo

`v0.91.0` đã phát hành xong (`ST-1711`/`VD-1211` DONE); bảo toàn bất biến `API-STD 685/36` và các cổng, không tag `1.0.0`, không retag tag cũ; tiếp tục chuỗi `0.x` bằng các vòng cải tiến thực tế; để dành soak 24h/fuzz 8h cho mốc `1.0.0`.
