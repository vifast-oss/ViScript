<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.19.0` lên `v0.20.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.20.0`** (2026-12-25, `VD-1064`, `ST-1493`..`ST-1495`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.20.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.19.0`. Bản phát hành công khai trước là `v0.19.0` (2026-12-25, `VD-1056`/`VD-1062`/`VD-1063`).

## 1. Tóm tắt thay đổi

- **`compress.deflate_encode`/`deflate_decode`** (`ST-1493`, `VD-1064`, `ADR-051`): bổ sung **luồng DEFLATE thô RFC 1951** (không header zlib/gzip, không checksum) cho `std/compress`, hoàn thiện họ nén với gzip/zlib đã có từ `v0.13.0`.
  - `compress.deflate_encode(b: bytes) -> Result[bytes, Error]` — nén DEFLATE thô bằng `flate2` `DeflateEncoder` (`Compression::default`).
  - `compress.deflate_decode(b: bytes) -> Result[bytes, Error]` — giải nén DEFLATE thô bằng `DeflateDecoder`, đọc theo khối 8 KiB, đầu ra giới hạn **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) để chống zip-bomb; dữ liệu hỏng ⇒ `Err(Error)` dữ liệu (`dữ liệu nén hỏng: ...`), vượt trần ⇒ `Err(Error)` dữ liệu (`đầu ra vượt trần ... (chống zip-bomb)`); không panic/trap.
  - Ba định dạng `gzip`/`zlib`/`deflate` là **phân biệt**, không tự nhận dạng chéo (dùng sai decoder cho dữ liệu định dạng khác trả `Err(Error)` dữ liệu, không panic).
- **Fuzz decoder runtime** (`ST-1493`): `dispatch::fuzz_decode` thêm mẫu DEFLATE thô được nén từ văn bản lặp và kiểm `deflate_decode` trên dữ liệu đột biến/ngẫu nhiên (không panic/Abort).
- Không đổi hành vi `gzip_encode`/`gzip_decode`/`zlib_encode`/`zlib_decode`; không thêm dependency Cargo mới (`flate2` đã có trong workspace).

## 2. Ví dụ

Trước `v0.20.0` chỉ có gzip/zlib; từ `v0.20.0` có thể nén/giải nén luồng DEFLATE thô RFC 1951:

```python
use std/bytes
use std/compress

fn main():
    let goc = bytes.from_str("ViScript deflate thô RFC 1951 — tiếng Việt 🇻🇳")
    match compress.deflate_encode(goc):
        Ok(nen):
            print(bytes.len(nen) > 0)
            match compress.deflate_decode(nen):
                Ok(giai):
                    match bytes.to_str(giai):
                        Ok(s): print(s == "ViScript deflate thô RFC 1951 — tiếng Việt 🇻🇳")
                        Err(e): print(e.message)
                Err(e): print(e.message)
        Err(e): print(e.message)
```

- Cần định dạng có header/checksum: giữ `compress.gzip_encode`/`gzip_decode` (RFC 1952, `MultiGzDecoder`) hoặc `compress.zlib_encode`/`zlib_decode` (RFC 1950).
- Không đổi quy tắc lỗi/trần 64 MiB của các hàm `std/compress` cũ.

## 3. Bất biến & tương thích

- `API-STD = 605` hàm / **35 module** (`605 = 269 Result[_, Error] + 64 Option/T? + 272 không kênh`; lịch sử `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới đều trả `Result[bytes, Error]` (thêm 2 `Result`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/compress`/`std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/compress` không thêm streaming, không thêm zip archive/đọc nhiều member hay mức nén tuỳ biến (`Compression::default` cố định).
- Các non-goal còn lại của `v0.19.0` giữ nguyên: `base64` chưa streaming; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1493`)

- Unit `dispatch::compress` 7/7 (deflate roundtrip rỗng/tiếng Việt/emoji/byte nhị phân, lỗi dữ liệu, vượt trần 64 MiB, chéo định dạng gzip/zlib/deflate đều `Err`).
- E2E `stdlib_it::st1373_text_compress` 4/4 gồm `st1493_compress_deflate_roundtrip_va_loi_parity` (parity interp ≡ VM); `stdid_tests` 5/5 (`605 = 269 Result + 64 Option + 272 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `fuzz_decode` 2/2 với mẫu deflate mới; `host_parity` 15/15.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.20.0`; ghi trong báo cáo R210 và journal.
