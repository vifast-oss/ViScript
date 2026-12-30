<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-123 — HTTP multipart nhị phân (`v0.91.0`)

- **Trạng thái:** chấp nhận (`VD-1208`, 2026-12-30, Agent 0/2 theo `VD-1056`; `ST-1707`)
- **Liên quan:** `crates/vis-runtime/src/stdlib/http_multipart.rs`, `crates/vis-hir/src/stdlib/{registry,ty}.rs`, `crates/vis-types/src/lower/builtins.rs`, `crates/vis-types/src/lower/co_so.rs`, `crates/vis-types/src/tyck/hop/resolve.rs`, `crates/vis-cli/tests/stdlib_it/st1706_tinh_nang_v091.rs`

## 1. Bối cảnh

`http.parse_multipart` (`ST-1449`, `ST-1461`) chỉ nhận thân UTF-8 và trả map `body: str`, không dùng được cho tệp upload nhị phân thực tế (ảnh, PDF, gzip…). Chưa có hàm encode multipart nào.

## 2. Quyết định

- Thêm bản ghi dựng sẵn `MultipartPart { name: str, filename: str, content_type: str, body: bytes }` (`RecId(5)`).
- Thêm 2 hàm: `http.parse_multipart_bytes(content_type, body: bytes) -> Result[list[MultipartPart], Error]` và `http.multipart_encode(parts: list[MultipartPart], boundary: str) -> Result[bytes, Error]`.
- Dùng chung parser `parse_raw` với `parse_multipart` văn bản (boundary RFC 2046, preamble/epilogue, `Content-Disposition: form-data`, `filename*` RFC 5987, obs-fold, trần 8 MiB thân, 64 KiB/100 header mỗi phần, 1024 phần); parser trả `body: bytes` nguyên vẹn kể cả NUL/không-UTF-8. Encoder kiểm boundary/CTL (`\0`, `\r`, `\n` trong name/filename/content_type ⇒ `Err`), quote `"`/`\` theo kiểu RFC, trần 8 MiB/1024 phần.
- `parse_multipart` cũ và bản ghi `MultipartPart`/kiểu tương ứng đăng ký trong HIR/tyck; không đổi `parse_multipart`, `parse_multipart()` vẫn UTF-8 nghiêm ngặt.

## 3. Hệ quả

- Thêm 2 hàm Result vào `API-STD` (685/36), mô hình lỗi Result 284→286; test `st1707_multipart_bytes_parity` kiểm byte NUL/UTF-8/nhiều phần/round-trip/lỗi boundary/content-type + parity interp ≡ VM.
