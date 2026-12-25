<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-051 — `compress.deflate_encode`/`deflate_decode` (v0.20.0)

- **Trạng thái:** chấp nhận (`VD-1064`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `ADR-039` (`std/compress` gzip/zlib), `ST-1373`, `ST-1493`..`ST-1495`

## 1. Bối cảnh

`std/compress` có `gzip_encode`/`gzip_decode` (RFC 1952) và `zlib_encode`/`zlib_decode` (RFC 1950)
trên `bytes` bằng `flate2` (`rust_backend`, 0 unsafe), giải nén theo khối 8 KiB với trần 64 MiB
(`COMPRESS_MAX_OUTPUT_BYTES`) chống zip-bomb. Luồng **DEFLATE thô RFC 1951** (không header zlib/gzip,
không checksum) là lớp nén nền của cả hai định dạng trên, nhưng chưa có hàm công khai; chương trình cần
luồng thô (ví dụ khung HTTP `Content-Encoding: deflate` thô, nhúng trong định dạng khác) phải tự dùng
định dạng khác hoặc không có API.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/compress` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `compress.deflate_encode(bytes) -> Result[bytes, Error]` — nén luồng DEFLATE thô RFC 1951 bằng
  `flate2::write::DeflateEncoder` với `Compression::default()`; không thêm header/trailer zlib/gzip.
- `compress.deflate_decode(bytes) -> Result[bytes, Error]` — giải nén luồng DEFLATE thô bằng
  `flate2::read::DeflateDecoder`, đọc theo khối 8 KiB, đầu ra vượt quá `COMPRESS_MAX_OUTPUT_BYTES` (64 MiB)
  ⇒ `Err(Error)` dữ liệu `"đầu ra vượt trần ... (chống zip-bomb)"`; dữ liệu hỏng ⇒ `Err(Error)` dữ liệu
  `"dữ liệu nén hỏng: ..."`; không panic/trap.

Không thay đổi hành vi `gzip*`/`zlib*`; ba định dạng là phân biệt (không tự nhận dạng chéo). Thêm mẫu
deflate vào fuzz decoder runtime (`dispatch::fuzz_decode`) để kiểm không panic trên dữ liệu đột biến.

## 3. Hệ quả

- `API-STD`: `603 → 605` hàm, vẫn **35 module**; `605 = 269 Result + 64 Option + 272 không kênh`
  (cả hai hàm mới trả `Result[bytes, Error]`).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4,
  `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide
  `docs/vi/nang-cap-0.19-len-0.20.md` cập nhật `605/35`.
- Test: unit `dispatch::compress` (roundtrip rỗng/tiếng Việt/emoji, lỗi dữ liệu, trần 64 MiB, chéo định dạng),
  E2E `stdlib_it` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 605, fuzz decoder runtime.
