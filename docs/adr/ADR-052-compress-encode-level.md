<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-052 — `compress.{gzip,zlib,deflate}_encode_level` (v0.21.0)

- **Trạng thái:** chấp nhận (`VD-1066`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `ADR-039` (`std/compress` gzip/zlib), `ADR-051` (deflate thô), `ST-1373`, `ST-1493`, `ST-1496`..`ST-1498`

## 1. Bối cảnh

`std/compress` có gzip/zlib (`ST-1373`) và DEFLATE thô (`ST-1493`) với `Compression::default()` cố định
(tương đương mức 6 của flate2). Chương trình cần đánh đổi tốc độ/kích thước (lưu trữ mức 0 hoặc nén tối đa
mức 9) không có API công khai, trong khi `flate2` đã hỗ trợ `Compression::new(0..=9)` sẵn trong workspace.

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/compress` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `compress.gzip_encode_level(bytes, level) -> Result[bytes, Error]` — gzip RFC 1952 (`GzEncoder`) với `Compression::new(level)`.
- `compress.zlib_encode_level(bytes, level) -> Result[bytes, Error]` — zlib RFC 1950 (`ZlibEncoder`) với `Compression::new(level)`.
- `compress.deflate_encode_level(bytes, level) -> Result[bytes, Error]` — DEFLATE thô RFC 1951 (`DeflateEncoder`) với `Compression::new(level)`.

Quy tắc `level`: kiểu `int` trong `0..=9` (`0` = không nén/stored, `9` = nén tối đa; `6` tương đương
`Compression::default()` của các hàm `*_encode` hiện có); ngoài `0..=9` ⇒ `Err(Error)` dữ liệu
`"mức nén phải trong 0..=9"` (không panic/trap, không kẹp ngầm). Các hàm `*_decode` giữ nguyên trần 64 MiB
(`COMPRESS_MAX_OUTPUT_BYTES`), lỗi dữ liệu hỏng và quy tắc ba định dạng phân biệt (không nhận dạng chéo).

## 3. Hệ quả

- `API-STD`: `605 → 608` hàm, vẫn **35 module**; `608 = 272 Result + 64 Option + 272 không kênh`
  (cả ba hàm mới trả `Result[bytes, Error]`).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4,
  `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide
  `docs/vi/nang-cap-0.20-len-0.21.md` cập nhật `608/35`.
- Test: unit `dispatch::compress` (roundtrip mức 0/1/6/9 cho 3 định dạng, `level` -1/10 ⇒ `Err` dữ liệu,
  `level=6` khớp `*_encode` mặc định), E2E `stdlib_it` parity interp≡VM,
  `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 608.
