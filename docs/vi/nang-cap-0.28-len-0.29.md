<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.28.0` lên `v0.29.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.29.0`** (2026-12-25, `VD-1082`, `ST-1520`..`ST-1522`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.29.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.28.0`. Bản phát hành công khai trước là `v0.28.0` (2026-12-25, `VD-1056`/`VD-1080`/`VD-1081`).

## 1. Tóm tắt thay đổi

Thêm **3 hàm tiện ích cắt khoảng trắng ASCII** vào `std/bytes` (`ST-1520`, `VD-1082`, `ADR-060`), đúng tập khoảng trắng ASCII của Rust `u8::is_ascii_whitespace` = `{0x20 space, 0x09 TAB, 0x0A LF, 0x0C FF, 0x0D CR}` (không gồm `0x0B` VT, `0x00`, `0x85`, `0xA0` hay byte ≥ `0x80`):

- **`bytes.trim_ascii(data: bytes) -> bytes`** — bỏ mọi byte khoảng trắng ASCII ở **đầu và cuối**; `data` rỗng ⇒ `b""`; toàn bộ là khoảng trắng ⇒ `b""`.
- **`bytes.trim_ascii_start(data: bytes) -> bytes`** — chỉ bỏ ở **đầu**.
- **`bytes.trim_ascii_end(data: bytes) -> bytes`** — chỉ bỏ ở **cuối**.
- Không kênh lỗi, không đổi kích thước (`kết quả.len() <= data.len()`), tuyến tính, xử lý nhị phân thật kể cả `0x00`/`0xFF` (không cắt), chỉ `Vec` kết quả, không thêm dependency Cargo mới, không cần trần tài nguyên mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.hex(bytes.trim_ascii(b" \x09\x0a\x0c\x0dab\xff \x09\x0a\x0c\x0d")))
    print(bytes.hex(bytes.trim_ascii_start(b" \x09\x0a\x0c\x0dab\xff \x09\x0a\x0c\x0d")))
    print(bytes.hex(bytes.trim_ascii_end(b" \x09\x0a\x0c\x0dab\xff \x09\x0a\x0c\x0d")))
    print(bytes.hex(bytes.trim_ascii(b" \x0bab\x00\x0b ")))
```

Kết quả: `6162ff`, `6162ff20090a0c0d`, `20090a0c0d6162ff`, `0b6162000b`.

- Cần cắt theo **tập byte tuỳ ý**: dùng `bytes.trim`/`trim_start`/`trim_end` (từ `v0.26.0`).
- Cần cắt lặp theo **mẫu dãy byte**: dùng `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` (từ `v0.28.0`).
- Cần tìm/đếm: giữ `bytes.last_index_of`/`contains`/`count` (từ `v0.27.0`).

## 3. Bất biến & tương thích

- `API-STD = 630` hàm / **35 module** (`630 = 273 Result[_, Error] + 67 Option/T? + 290 không kênh`; lịch sử `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Ba hàm mới đều không kênh lỗi (`287 → 290` không kênh so với `v0.28.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` không thêm `splitn`/`replace_n` trong bản này.
- `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.28.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1520`)

- Unit `dispatch::bytes` 15/15 (space/TAB/LF/FF/CR hai đầu/đầu/cuối, `0x0B`/`0x00`/`0xFF`/`0x85`/`0xA0` không bị cắt, toàn bộ khoảng trắng ⇒ `b""`, rỗng ⇒ `b""`).
- E2E `stdlib_it::bytes` `st1520_bytes_trim_ascii_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`630 = 273 Result + 67 Option + 290 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.29.0`; ghi trong báo cáo R219 và journal.
