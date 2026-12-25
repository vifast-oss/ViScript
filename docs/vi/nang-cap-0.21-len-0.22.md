<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.21.0` lên `v0.22.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.22.0`** (2026-12-25, `VD-1068`, `ST-1499`..`ST-1501`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.22.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.21.0`. Bản phát hành công khai trước là `v0.21.0` (2026-12-25, `VD-1056`/`VD-1066`/`VD-1067`).

## 1. Tóm tắt thay đổi

- **`base64.encode_url_str`/`decode_url_str`** (`ST-1499`, `VD-1068`, `ADR-053`): biến thể URL-safe RFC 4648 §5 (bảng `A-Za-z0-9-_`, **không padding**) cho kiểu `str`, đồng nhất với `encode_url_bytes`/`decode_url_bytes` (`bytes`) và `encode_url`/`decode_url` (`list[int]`):
  - `base64.encode_url_str(s: str) -> str` — mã hoá UTF-8 bytes của `s`; kết quả trùng `base64.encode_url_bytes(bytes.from_str(s))`; không kênh lỗi.
  - `base64.decode_url_str(s: str) -> Result[str, Error]` — giải mã URL-safe, cùng quy tắc padding/bit đệm/lỗi/thông điệp như `decode_url`/`decode_url_bytes`, rồi kiểm UTF-8 nghiêm ngặt; byte không phải UTF-8 ⇒ `Err(Error)` dữ liệu `"base64: byte giải mã không phải UTF-8"`. Không panic/trap dữ liệu sai.
- Không đổi hành vi các hàm `base64.*` cũ; không thêm dependency Cargo mới.

## 2. Ví dụ

Trước `v0.22.0`, muốn mã hoá URL-safe cho `str` phải đổi qua `bytes.from_str` rồi `bytes.to_str`; từ `v0.22.0`:

```python
use std/base64

fn main():
    let token = base64.encode_url_str("ViScript URL-safe tiếng Việt")
    print(token)
    match base64.decode_url_str(token):
        Ok(s): print(s == "ViScript URL-safe tiếng Việt")
        Err(e): print(e.message)
    match base64.decode_url_str("_w"):
        Ok(s): print(s)
        Err(e): print("UTF-8 không hợp lệ")
```

- Cần bảng chuẩn có padding cho `str`: giữ `base64.encode_str`/`decode_str` (`ST-975`).
- Cần `bytes` hoặc `list[int]`: giữ `encode_url_bytes`/`decode_url_bytes` (`ST-1489`) hoặc `encode_url`/`decode_url`.
- Quy tắc decoder URL-safe (padding/bit đệm/ký tự) giống hệt `decode_url`.

## 3. Bất biến & tương thích

- `API-STD = 610` hàm / **35 module** (`610 = 273 Result[_, Error] + 64 Option/T? + 273 không kênh`; lịch sử `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới: `decode_url_str` thêm 1 `Result`, `encode_url_str` thêm 1 hàm không kênh lỗi.
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/base64` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/base64` không thêm streaming; vẫn không có hàm nén/mã hoá khác ngoài các hàm hiện có.
- Các non-goal còn lại của `v0.21.0` giữ nguyên: `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1499`)

- Unit `dispatch::base64` 9/9 (roundtrip `str` rỗng/Unicode/emoji/byte cần `-`/`_`, khớp `encode_url_bytes`/`decode_url_bytes`, `Zg==` → `f`, lỗi ký tự/bit đệm/UTF-8 invalid không panic).
- E2E `stdlib_it::bytes` `st1499_base64_url_str_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`610 = 273 Result + 64 Option + 273 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `fuzz_decode` 2/2.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.22.0`; ghi trong báo cáo R212 và journal.
