<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.30.0` lên `v0.31.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.31.0`** (2026-12-25, `VD-1086`, `ST-1526`..`ST-1528`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.31.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.30.0`. Bản phát hành công khai trước là `v0.30.0` (2026-12-25, `VD-1056`/`VD-1084`/`VD-1085`).

## 1. Tóm tắt thay đổi

Thêm **3 hàm xử lý chữ cái ASCII** vào `std/bytes` (`ST-1526`, `VD-1086`, `ADR-062`), đúng ngữ nghĩa Rust `[u8]::eq_ignore_ascii_case` và chuyển hoa/thường ASCII:

- **`bytes.eq_ignore_ascii_case(a: bytes, b: bytes) -> bool`** — `true` khi và chỉ khi `a.len() == b.len()` và mọi cặp byte khớp sau khi hạ ASCII `A-Z` (`0x41..=0x5A`) về `a-z` (`0x61..=0x7A`); byte không phải chữ cái ASCII phải giống hệt (kể cả `0x40` `@`, `0x5B` `[`, `0x7F`, `0x80..=0xFF`); `b""` với `b""` ⇒ `true`, khác độ dài ⇒ `false`.
- **`bytes.to_ascii_lowercase(data: bytes) -> bytes`** — bản sao `data` với mọi byte `0x41..=0x5A` đổi thành `+0x20` (`a-z`); mọi byte khác giữ nguyên; kết quả cùng độ dài (`<= MAX_BYTES`), không cần trần mới.
- **`bytes.to_ascii_uppercase(data: bytes) -> bytes`** — bản sao `data` với mọi byte `0x61..=0x7A` đổi thành `-0x20` (`A-Z`); mọi byte khác giữ nguyên; kết quả cùng độ dài.
- Cả ba tuyến tính, nhị phân thật, không kênh lỗi, không thêm dependency Cargo mới, không trần tài nguyên mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.hex(bytes.to_ascii_lowercase(b"AbC\x00\xff")))
    print(bytes.hex(bytes.to_ascii_uppercase(b"AbC\x00\xff")))
    print(bytes.eq_ignore_ascii_case(b"AbC", b"aBc"))
    print(bytes.eq_ignore_ascii_case(b"abc", b"abd"))
```

Kết quả: `61626300ff`, `41424300ff`, `true`, `false`.

## 3. Bất biến & tương thích

- `API-STD = 635` hàm / **35 module** (`635 = 273 Result[_, Error] + 67 Option/T? + 295 không kênh`; lịch sử `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Ba hàm mới đều không kênh lỗi (`292 → 295` không kênh so với `v0.30.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có `charset`/chuẩn hoá Unicode (chỉ ASCII hoa-thường; byte ≥ `0x80` giữ nguyên); chưa có `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.30.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1526`)

- Unit `dispatch::bytes` 17/17 (A-Z/a-z, byte biên `@`/`[`/`0x00`/`0x7F`/`0x80`/`0xFF`, rỗng, khác độ dài, byte ≥ `0x80` không đổi).
- E2E `stdlib_it::bytes` `st1526_bytes_ascii_case_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`635 = 273 Result + 67 Option + 295 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.31.0`; ghi trong báo cáo R221 và journal.
