<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.31.0` lên `v0.32.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.32.0`** (2026-12-25, `VD-1088`, `ST-1529`..`ST-1531`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.32.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.31.0`. Bản phát hành công khai trước là `v0.31.0` (2026-12-25, `VD-1056`/`VD-1086`/`VD-1087`).

## 1. Tóm tắt thay đổi

Thêm **2 hàm so khớp đầu/cuối không phân biệt hoa-thường ASCII** vào `std/bytes` (`ST-1529`, `VD-1088`, `ADR-063`):

- **`bytes.starts_with_ignore_ascii_case(data: bytes, prefix: bytes) -> bool`** — `true` khi `data.len() >= prefix.len()` và `data[..prefix.len()]` khớp `prefix` theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte không phải chữ cái ASCII phải giống hệt kể cả `@`, `[`, `0x00`, `0x7F`, `0x80..=0xFF`); `prefix` rỗng ⇒ `true` kể cả `data` rỗng.
- **`bytes.ends_with_ignore_ascii_case(data: bytes, suffix: bytes) -> bool`** — `true` khi `data.len() >= suffix.len()` và `data[data.len()-suffix.len()..]` khớp `suffix` theo `eq_ignore_ascii_case`; `suffix` rỗng ⇒ `true` kể cả `data` rỗng.
- Cả hai tuyến tính theo phần so khớp, không cấp phát, không kênh lỗi, không trần mới, không thêm dependency Cargo mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.starts_with_ignore_ascii_case(b"Content-Type", b"content-type"))
    print(bytes.starts_with_ignore_ascii_case(b"Content-Type", b"contents"))
    print(bytes.starts_with_ignore_ascii_case(b"abc", b""))
    print(bytes.ends_with_ignore_ascii_case(b"text/plain; charset=UTF-8", b"charset=utf-8"))
```

Kết quả: `true`, `false`, `true`, `true`.

## 3. Bất biến & tương thích

- `API-STD = 637` hàm / **35 module** (`637 = 273 Result[_, Error] + 67 Option/T? + 297 không kênh`; lịch sử `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới đều không kênh lỗi (`295 → 297` không kênh so với `v0.31.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có `contains_ignore_ascii_case`/charset/chuẩn hoá Unicode (chỉ ASCII hoa-thường; byte ≥ `0x80` giữ nguyên); chưa có `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.31.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1529`)

- Unit `dispatch::bytes` 18/18 (khớp/không khớp đầu/cuối, độ dài ngắn/dài hơn, rỗng, byte biên `@`/`[`/`0x00`/`0x7F`/`0x80..=0xFF`).
- E2E `stdlib_it::bytes` `st1529_bytes_ignore_case_ends_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`637 = 273 Result + 67 Option + 297 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.32.0`; ghi trong báo cáo R222 và journal.
