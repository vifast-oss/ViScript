<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BỐI CẢNH NHANH — ViScript (một tệp cho Agent 0 chat-only)

> **Dùng thế nào:** dán toàn bộ tệp này vào cuộc trò chuyện mới của agent phân tích chỉ trò chuyện (không đọc repo). Nó tự chứa: bối cảnh, trạng thái, bất biến, quyết định đã chốt và bằng chứng. Đường dẫn chỉ để truy nguyên, không bắt buộc mở.
> **Cập nhật:** 2026-12-30 (`VD-945..VD-1210`) · **Người gửi:** Agent 2/Builder · **Trạng thái:** **`v0.91.0` ĐÃ PHÁT HÀNH** (`2026-12-30`, `VD-1056`/`VD-1207`..`VD-1210`; `ST-1706`..`ST-1711`; 4 tính năng lớn additive, `API-STD = 685/36`; Pre-Freeze/tag/Release/deploy chạy trên đúng commit phát hành ở `ST-1711`/`VD-1211`). Bản công khai hiện hành vẫn là `v0.90.0` (`2026-12-26`, tag `0020d3af…` → `6ae37edfd`, Release `Latest` 14 asset ký).
> **Cảnh báo:** chỉ quyết định đã ghi trong `agent/DECISIONS.md` mới có hiệu lực; đề xuất mới phải qua phiếu Agent 0 (hoặc ghi `VD` của phiên chính theo uỷ quyền hiện hành).

## 0. Đọc nhanh 3 phút

- **ViScript** là ngôn ngữ lập trình kiểu tĩnh viết bằng Rust, cú pháp gọn, đơn vị đo trong kiểu, chẩn đoán 5 ngữ (`vi/en/ja/zh/ko`), runtime VM + interpreter, playground WebAssembly và website máy chủ viết bằng ViScript. Workspace 24 crate / 5 tầng DAG; 0 `unsafe`.
- **`v0.91.0` (phát hành 2026-12-30)** gồm **bốn tính năng lớn** (`ST-1706`..`ST-1709`, `VD-1207`..`VD-1209`, `ADR-122`..`ADR-125`):
  - **`std/decimal`** (`ADR-122`): module thứ 36, 16 hàm thập phân chính xác trên bản ghi `Decimal { mantissa: int, scale: int }` (`mantissa / 10^scale`, scale `0..=18`, chuẩn hoá bỏ số 0 thừa, làm tròn nửa ra xa 0, tràn/chia 0/sai dữ liệu ⇒ `Err(Error)`); chưa literal/operator hạng nhất.
  - **HTTP multipart nhị phân** (`ADR-123`): `http.parse_multipart_bytes(str, bytes)`/`http.multipart_encode(list[MultipartPart], str)` với `MultipartPart { name: str, filename: str, content_type: str, body: bytes }`, giữ nguyên byte, trần 8 MiB/1024 phần.
  - **GET bytes theo redirect** (`ADR-124`): `http.get_resp_bytes_redirect(str)`/`http.get_resp_bytes_redirect_timeout(str, int)` — theo tối đa 5 redirect, trả map `{status, headers, body: bytes}` mã cuối kể cả 4xx/5xx/304, gzip 2xx, thiếu `Location` trả mã gốc, quá 5 ⇒ `Err`, H1/H2 sync + async `DayDuBytes.theo_huong`, cap fail-closed.
  - **Nhãn vòng lặp** (`ADR-125`): `ten: for/while/loop` + `break ten`/`continue ten`; kiểm tĩnh nhãn đang mở trong cùng hàm, parity interp ≡ VM, giữ `defer`/`scope`; VM `loop_ends: HashMap<usize,(usize,bool)>` để `continue` nhãn cắt iterator vòng trong.
  - Test parity `st1706_decimal_parity`, `st1707_multipart_bytes_parity`, `st1709_nhan_vong_break_continue_parity` + lỗi tĩnh nhãn lạ; `vis-http --lib` 4 test redirect sync/async PASS; `vis-runtime --lib` 503/503, `vis-interp --lib` 36/36, `vis-vm --lib` 49/49, `vis-types --test types_it` 233/233 PASS.
- **Bất biến `main`**: `API-STD = 685/36` (`685 = 286 Result + 70 Option + 329 không kênh`), `API-CODES = 59`, catalog `MsgId` 631, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` + `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`, `R8 = 37/40`, max `src/` 999 dòng (`crates/vis-loader/src/cache.rs`; `bytes.rs` 999), 0 tệp >1.000 dòng.
- **Cuốn sổ**: `QUEUE.md` **2109** hàng (cuối `ST-1711` READY), `DECISIONS.md` tới `VD-1210` (`DECISIONS-INDEX` 1198 mục), báo cáo `reports/R281-viscript.md`, upgrade guide `docs/vi/nang-cap-0.90-tinh-nang-0.91.md`, tài liệu 5 ngữ/reference 5 ngữ 685/36.

## 1. Bằng chứng đã đo (log ngoài repo `/home/ps/vislogs/release-v0.91.0/`)

- **Đã chạy trên nhánh làm việc:** `./vis-dev check` PASS (fmt, clippy, rustdoc, R1..R11, self-test, report-check, docs-check, doc-examples, readme-examples 55/55, web-sync reference 5 ngữ 685 hàm); `./vis-dev gate --fast` PASS (L0 test + smoke + web-lessons 145/145); `vis-http --lib` 4 test redirect PASS; `vis-interp --lib` 36/36; `vis-vm --lib` 49/49; `vis-runtime --lib` 503/503; `vis-types --test types_it` 233/233; test parity mới PASS; cache key mới `539cdb957983ec156be14ff4f1acb1e70079b24704caa4471f4e476b5b874e9d`.
- **Chờ `ST-1711`/`VD-1211` trên đúng commit phát hành:** `gate --fast`, clippy `-D warnings`, `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`), `cargo test --workspace --no-fail-fast`, `vis-targets`/`--wasm`, `vis-web-build --apply` + `web-sync-check.py` + `docs-check` + `state-check` + `check_report --all`, browser QA, soak 10/10, fuzz ngắn parser/lex/HTTP, 3-OS native full (`ps`/`mps`/`psvn`), build 4 host + VSIX, ký 14 asset Ed25519, tag annotated `v0.91.0` + push `main`/tag, GitHub Release `Latest`, tải lại verify + E2E live, deploy web + live check.

## 2. Quyết định mới (`VD-1207..VD-1210`)

- `VD-1207`/`ADR-122`: `std/decimal` 16 hàm thập phân chính xác (`Decimal { mantissa, scale }`, scale `0..=18`, chuẩn hoá, half-away-from-zero, `Err` dữ liệu). `ST-1706`.
- `VD-1208`/`ADR-123`/`ADR-124`: HTTP multipart nhị phân `parse_multipart_bytes`/`multipart_encode` (`MultipartPart`, giữ nguyên byte) + GET bytes theo redirect `get_resp_bytes_redirect*` (tối đa 5 redirect, trả mã cuối, gzip 2xx, sync H1/H2 + async). `ST-1707`/`ST-1708`.
- `VD-1209`/`ADR-125`: nhãn vòng lặp `ten: for/while/loop` + `break ten`/`continue ten`, kiểm tĩnh nhãn, parity interp ≡ VM, giữ `defer`/`scope`. `ST-1709`.
- `VD-1210`/`ST-1710`: tài liệu 5 ngữ/reference 5 ngữ 685/36, upgrade guide, ADR-122..125, bump `0.91.0`, cache label `0.91.0+v091-2026-12-30-0.91-decimal-multipart-redirect-labels` + khoá `539cdb95…`; `ST-1711` phát hành + `VD-1211` sau phát hành.
- Quyết định cũ giữ hiệu lực: `VD-1054` **không dùng `1.0.0`**; `VD-1056` chuỗi phát hành `0.x`; không retag `v0.1.0..v0.90.0`; `VD-1279`/`VD-129` đổi nhãn cache là có chủ ý; `VD-142` không sửa `agent/archive/**`.

## 3. Non-goal/giới hạn còn lại (trung thực)

- `Decimal` chưa literal/operator hạng nhất, chưa tự `Show`/JSON; mantissa 64-bit ~19 chữ số có nghĩa, scale `0..=18`, không `NaN`/`Infinity`.
- HTTP: `request_bytes*`/`get_resp_bytes*` không tự redirect (dùng biến thể redirect mới); multipart chưa streaming/upload dòng lớn `http.serve` chưa TLS/HTTP2.
- Ngôn ngữ/tooling: `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`/`for await`, `@cfg`/`@json`, named/default args std, coherence/orphan/object-safety, plugin bytes streaming, debugger DAP/coverage lcov, ViShell job control, bounded blocking pool; `std/bytes` chưa charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip/mức ngoài `0..=9`.
- **Chưa chạy soak 24h/fuzz 8h cho bản này** (chỉ soak 10 vòng + fuzz ngắn theo Pre-Freeze); không tuyên bố cổng chưa chạy.

## 4. Việc tiếp theo

1. `ST-1711`/`VD-1211`: chạy Pre-Freeze đầy đủ trên đúng commit phát hành (3-OS full, gate/clippy/vis-diff 100k/workspace/targets-wasm, web-build, soak 10 vòng, fuzz ngắn, browser QA), tag annotated `v0.91.0` + push `main`/tag (thường, không `--force`, không retag), build 4 host + VSIX, ký 14 asset Ed25519, GitHub Release `Latest`, tải lại verify + E2E live, deploy web + live check, cập nhật sổ/journal/báo cáo `R281`/`VD-1211`.
2. Giữ bất biến `API-STD = 685/36`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, `R8 = 37/40`, max `src/` <1000 dòng, 0 dep Cargo mới, ghim `rusqlite =0.37.0`; parity interp ≡ VM; tài liệu 5 ngữ/reference nếu đổi bề mặt.
3. Tuyệt đối không tag `1.0.0`, không retag `v0.1.0..v0.90.0`, không tuyên bố khống cổng chưa chạy; sau phát hành `v0.91.0` tiếp tục các vòng cải tiến thực tế (kế hoạch `0.x`).
