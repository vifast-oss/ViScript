<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.33.0` lên `v0.34.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.34.0`** (2026-12-25, `VD-1092`, `ST-1535`..`ST-1537`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.34.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.33.0`. Bản phát hành công khai trước là `v0.33.0` (2026-12-25, `VD-1056`/`VD-1090`/`VD-1091`).

## 1. Tóm tắt thay đổi

Thêm **1 hàm đếm số lần xuất hiện không phân biệt hoa-thường ASCII** vào `std/bytes` (`ST-1535`, `VD-1092`, `ADR-065`):

- **`bytes.count_ignore_ascii_case(data: bytes, needle: bytes) -> int`** — số lần xuất hiện **không chồng** trái→phải của `needle` trong `data` theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `@`, `[`, `0x00`, `0x7F`, `0x80..=0xFF`); sau mỗi lần khớp quét tiếp **sau** phần vừa khớp (`b"aaaa"`/`b"aa"` ⇒ `2`, `b"aaa"`/`b"aa"` ⇒ `1`); `needle` rỗng ⇒ `data.len() + 1` (`b""` ⇒ `1`, như `bytes.count`); không khớp/`needle` dài hơn ⇒ `0`.
- Không cấp phát, không kênh lỗi, không trần mới, không thêm dependency Cargo mới, nhị phân thật; duyệt cửa sổ trượt trái→phải (`O(n·m)` tệ nhất với `m = needle.len()`).

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.count_ignore_ascii_case(b"Banana", b"an"))
    print(bytes.count_ignore_ascii_case(b"aaaa", b"AA"))
    print(bytes.count_ignore_ascii_case(b"aaa", b"aa"))
    print(bytes.count_ignore_ascii_case(b"abc", b""))
    print(bytes.count_ignore_ascii_case(b"", b""))
    print(bytes.count_ignore_ascii_case(b"abc", b"abcd"))
```

Kết quả: `2`, `2`, `1`, `4`, `1`, `0`.

## 3. Bất biến & tương thích

- `API-STD = 640` hàm / **35 module** (`640 = 273 Result[_, Error] + 68 Option/T? + 299 không kênh`; lịch sử `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +1 không kênh (`count_ignore_ascii_case`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có tìm tất cả vị trí/charset/chuẩn hoá Unicode (chỉ ASCII hoa-thường; byte ≥ `0x80` giữ nguyên); chưa có `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.33.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1535`)

- Unit `dispatch::bytes` 20/20 (không chồng `aaaa`/`aa` ⇒ 2, `aaa`/`aa` ⇒ 1, khớp hỗn hợp hoa-thường, `needle` rỗng ⇒ `len+1`, `b""` ⇒ 1, không khớp/dài hơn ⇒ 0, byte biên `@`/`[`/`0x00`/`0x7F`/`0x80..=0xFF`).
- E2E `stdlib_it::bytes` `st1535_bytes_count_ignore_case_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`640 = 273 Result + 68 Option + 299 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.34.0`; ghi trong báo cáo R224 và journal.
