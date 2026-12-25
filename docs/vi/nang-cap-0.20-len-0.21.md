<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.20.0` lên `v0.21.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.21.0`** (2026-12-25, `VD-1066`, `ST-1496`..`ST-1498`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.21.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.20.0`. Bản phát hành công khai trước là `v0.20.0` (2026-12-25, `VD-1056`/`VD-1064`/`VD-1065`).

## 1. Tóm tắt thay đổi

- **`compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`** (`ST-1496`, `VD-1066`, `ADR-052`): thêm 3 hàm nén có chọn mức nén `level` kiểu `int` trong `0..=9` cho ba định dạng đã có:
  - `compress.gzip_encode_level(bytes, int) -> Result[bytes, Error]` — gzip RFC 1952 (`GzEncoder`) với `Compression::new(level)`.
  - `compress.zlib_encode_level(bytes, int) -> Result[bytes, Error]` — zlib RFC 1950 (`ZlibEncoder`) với `Compression::new(level)`.
  - `compress.deflate_encode_level(bytes, int) -> Result[bytes, Error]` — DEFLATE thô RFC 1951 (`DeflateEncoder`) với `Compression::new(level)`.
  - `level` trong `0..=9`: `0` = không nén/stored, `9` = nén tối đa; `6` cho kết quả byte khớp `compress.*_encode(bytes)` hiện có (`Compression::default()`). `level` ngoài `0..=9` (kể cả âm) ⇒ `Err(Error)` dữ liệu `"mức nén phải trong 0..=9"`, không panic/trap và không kẹp ngầm.
  - Các hàm `*_decode` giữ nguyên trần 64 MiB (`COMPRESS_MAX_OUTPUT_BYTES`), lỗi dữ liệu hỏng và quy tắc ba định dạng phân biệt (không nhận dạng chéo).
- Không đổi hành vi `compress.{gzip,zlib,deflate}_encode` (vẫn `Compression::default()`), `*_decode` hay các module khác; không thêm dependency Cargo mới.

## 2. Ví dụ

Chọn mức nén nhỏ/nhanh hoặc tối đa tuỳ dữ liệu:

```python
use std/bytes
use std/compress

fn main():
    let goc = bytes.from_str("ViScript encode_level — nén lặp 0123456789 ".repeat(8))
    match compress.gzip_encode_level(goc, 9):
        Ok(nen):
            match compress.gzip_decode(nen):
                Ok(giai):
                    match bytes.to_str(giai):
                        Ok(s): print(s.len() == goc.len())
                        Err(e): print(e.message)
                Err(e): print(e.message)
        Err(e): print(e.message)
    match compress.deflate_encode_level(goc, 10):
        Ok(x): print("không xảy ra")
        Err(e): print("ngoài 0..=9")
```

- Cần mức mặc định: giữ `compress.gzip_encode`/`zlib_encode`/`deflate_encode`.
- Cần nén không nén (stored) để kiểm thử/đóng gói nhanh: `level = 0`.
- Cần nén tối đa: `level = 9`.

## 3. Bất biến & tương thích

- `API-STD = 608` hàm / **35 module** (`608 = 272 Result[_, Error] + 64 Option/T? + 272 không kênh`; lịch sử `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Ba hàm mới đều trả `Result[bytes, Error]` (thêm 3 `Result`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/compress` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/compress` không thêm streaming, không thêm zip archive hay mức nén ngoài `0..=9`; mức nén chỉ ảnh hưởng encoder, decoder không cần biết mức.
- Các non-goal còn lại của `v0.20.0` giữ nguyên: `base64` chưa streaming; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1496`)

- Unit `dispatch::compress` 9/9 (roundtrip mức 0/1/6/9 cho gzip/zlib/deflate, mức 6 khớp `*_encode` mặc định, mức 9 nhỏ hơn mức 0 trên dữ liệu lặp, `level` -1/10/100/`i64::MAX`/`i64::MIN` ⇒ `Err` dữ liệu, không panic).
- E2E `stdlib_it::st1373_text_compress` 5/5 gồm `st1496_compress_encode_level_roundtrip_va_loi_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`608 = 272 Result + 64 Option + 272 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `fuzz_decode` 2/2.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.21.0`; ghi trong báo cáo R211 và journal.
