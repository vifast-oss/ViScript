<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R281: `v0.91.0` — bốn tính năng lớn: `std/decimal`, HTTP multipart nhị phân, GET bytes theo redirect, nhãn vòng lặp

- **Round:** R281 (nối R280)
- **Mốc mã**: `[ST-1706]`..`[ST-1710]` (`VD-1207`..`VD-1210`, `ADR-122`..`ADR-125`), `QUEUE ST-1706..ST-1711`.
- **Ngày:** 2026-12-30
- **Trạng thái:** **CHUẨN BỊ PHÁT HÀNH `v0.91.0`** — chờ `ST-1711`/`VD-1211` (Pre-Freeze, tag annotated `v0.91.0`, Release 14 asset ký, deploy web + live check; báo cáo cập nhật sau phát hành).

## 1. Bối cảnh & phạm vi

- `std/decimal` (`ST-1706`, `ADR-122`): 16 hàm thập phân chính xác trên `Decimal { mantissa: int, scale: int }` (`scale 0..=18`), chuẩn hoá, làm tròn nửa ra xa 0, lỗi dữ liệu/tràn/chia 0 ⇒ `Err`; chưa literal/operator hạng nhất.
- HTTP multipart nhị phân (`ST-1707`, `ADR-123`): `http.parse_multipart_bytes(str, bytes)`/`http.multipart_encode(list[MultipartPart], str)`, bản ghi `MultipartPart { name, filename, content_type, body: bytes }`, giữ nguyên byte, trần 8 MiB/1024 phần.
- GET bytes theo redirect (`ST-1708`, `ADR-124`): `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout`, tối đa 5 redirect, trả mã cuối kể cả 4xx/5xx/304, gzip 2xx, H1/H2 sync + async `DayDuBytes.theo_huong`.
- Nhãn vòng lặp (`ST-1709`, `ADR-125`): `ten: for/while/loop` + `break ten`/`continue ten`, kiểm tĩnh nhãn, parity interp ≡ VM, giữ `defer`/`scope`.
- Bất biến: `API-STD = 685/36` (`685 = 286 Result + 70 Option + 329 không kênh`), `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, 0 dep Cargo ngoài workspace mới, ghim `rusqlite =0.37.0`.

## 2. Kết quả theo lát

- **ST-1706**: code/test decimal (`decimal.rs`, `st1706_decimal_parity`).
- **ST-1707**: code/test multipart nhị phân (`http_multipart.rs`, `st1707_multipart_bytes_parity`).
- **ST-1708**: code/test redirect sync+async (`bytes_follow.rs`, `bytes_follow_tests.rs`, `async_http_tests.rs`).
- **ST-1709**: code/test nhãn vòng lặp (`st1709_nhan_vong.rs`).
- **ST-1710**: tài liệu 5 ngữ/reference 5 ngữ 685/36, upgrade guide, ADR-122..125, bump 0.91.0, cache key `539cdb95…`.
- **ST-1711**: Pre-Freeze + phát hành (sẽ điền bằng chứng đo được sau khi chạy).

## 3. Bằng chứng cổng & phát hành

- Chờ Pre-Freeze trên đúng commit phát hành; sẽ ghi log/kết quả thật (gate/clippy/vis-diff/workspace/targets/web-build/soak/fuzz/3-OS/asset E2E/web live).

## 4. Non-goal & giới hạn trung thực

- `Decimal` chưa literal/operator hạng nhất/JSON; HTTP streaming/TLS server; `Future[T]`/`Iterator[T]`/`for await`, `@cfg`/`@json`, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control; chưa soak 24h/fuzz 8h cho bản này.

## 5. Tệp thay đổi chính

`crates/vis-runtime/src/stdlib/dispatch/decimal.rs`; `crates/vis-runtime/src/stdlib/http_multipart.rs`; `crates/vis-http/src/bytes_follow.rs` + `async_http/*`; parser/HIR/tyck/bytecode/interp/VM nhãn vòng lặp; `crates/vis-cli/tests/stdlib_it/st1706_tinh_nang_v091.rs`; `crates/vis-cli/tests/lang_it/st1709_nhan_vong.rs`; `agent/API-STD.txt`; docs 5 ngữ/reference 5 ngữ; `docs/vi/nang-cap-0.90-tinh-nang-0.91.md`; `docs/adr/ADR-122..125`; `CHANGELOG.md`; `docs/SPEC.md`; `docs/COMPATIBILITY.md`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`.

## 6. Việc tiếp theo

Hoàn tất `ST-1711`/`VD-1211`: Pre-Freeze trên đúng commit phát hành, tag annotated `v0.91.0` + push `main`/tag, build 4 host + VSIX, ký 14 asset Ed25519, GitHub Release `Latest`, tải lại verify + E2E live, deploy web + live check, cập nhật sổ sau phát hành.
