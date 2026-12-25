<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.26.0` lên `v0.27.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.27.0`** (2026-12-25, `VD-1078`, `ST-1514`..`ST-1516`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.27.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.26.0`. Bản phát hành công khai trước là `v0.26.0` (2026-12-25, `VD-1056`/`VD-1076`/`VD-1077`).

## 1. Tóm tắt thay đổi

- **`bytes.last_index_of(bytes, bytes) -> int?`** (`ST-1514`, `VD-1078`, `ADR-058`) — vị trí **byte** (0-based) của lần xuất hiện **cuối cùng** của `needle` trong `data`:
  - không khớp/`needle` dài hơn `data` ⇒ `None`; `needle` rỗng ⇒ `Some(data.len())` (nghĩa Rust `str::rfind("")`); chồng lấn được phép (`b"aaaa"` với `b"aa"` ⇒ `Some(2)`, `b"aaa"` với `b"aa"` ⇒ `Some(1)`);
  - không cấp phát, tuyến tính, xử lý nhị phân thật kể cả `0x00`/`0xFF`.
- **`bytes.contains(bytes, bytes) -> bool`** (`ST-1514`, `VD-1078`, `ADR-058`) — `true` khi và chỉ khi `needle` là dãy con của `data`; `needle` rỗng ⇒ `true` (kể cả `data` rỗng); `needle` dài hơn `data` ⇒ `false`.
- **`bytes.count(bytes, bytes) -> int`** (`ST-1514`, `VD-1078`, `ADR-058`) — số lần xuất hiện **không chồng** của `needle` theo chiều trái→phải (nghĩa Rust `matches`): `b"aaaa"` với `b"aa"` ⇒ `2`, `b"aaa"` với `b"aa"` ⇒ `1`, `b"banana"` với `b"na"` ⇒ `2`, không khớp ⇒ `0`; `needle` rỗng ⇒ `data.len() + 1` (khớp tại mọi biên byte; `b""` với `b""` ⇒ `1`); không cấp phát theo số lần khớp, không trần mới.
- Không đổi hành vi các hàm `bytes.*` cũ; không thêm dependency Cargo mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    match bytes.last_index_of(b"banana", b"na"):
        Some(i): print(i)
        None: print(-1)
    print(bytes.contains(b"banana", b"nan"))
    print(bytes.count(b"aaaa", b"aa"))
    print(bytes.count(b"abc", b""))
```

Kết quả: `4`, `true`, `2`, `4`.

- Cần vị trí đầu tiên: giữ `bytes.index_of` (offset byte; mẫu rỗng ⇒ `Some(0)`).
- Cần tách/thay/cắt: giữ `bytes.split`/`rsplit`/`join`/`replace*`/`trim*` (từ `v0.23.0`..`v0.26.0`).
- Cần tìm/đếm trên `str` (offset scalar Unicode): dùng `str.find`/`rfind`/`contains`/`count`.

## 3. Bất biến & tương thích

- `API-STD = 624` hàm / **35 module** (`624 = 273 Result[_, Error] + 67 Option/T? + 284 không kênh`; lịch sử `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Ba hàm mới: 1 `Option` (`last_index_of`) + 2 không kênh (`contains`/`count`) (`66 → 67` Option, `282 → 284` không kênh so với `v0.26.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` không thêm `trim_matches` theo mẫu/`splitn`/`replace_n` trong bản này.
- `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.26.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1514`)

- Unit `dispatch::bytes` 13/13 (last_index_of cuối/chồng lấn/rỗng/không khớp/needle dài hơn/byte nhị phân; contains; count không chồng/rỗng/không khớp/byte nhị phân).
- E2E `stdlib_it::bytes` `st1514_bytes_search_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`624 = 273 Result + 67 Option + 284 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.27.0`; ghi trong báo cáo R217 và journal.
