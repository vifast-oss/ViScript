<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.24.0` lên `v0.25.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.25.0`** (2026-12-25, `VD-1074`, `ST-1508`..`ST-1510`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.25.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.24.0`. Bản phát hành công khai trước là `v0.24.0` (2026-12-25, `VD-1056`/`VD-1072`/`VD-1073`).

## 1. Tóm tắt thay đổi

- **`bytes.rsplit(bytes, bytes) -> list[bytes]`** (`ST-1508`, `VD-1074`, `ADR-056`) — tách **phải → trái** tại mỗi lần xuất hiện **không chồng**, trả các phần theo **thứ tự ngược** (phần cuối trước), đúng nghĩa Rust `rsplit`:
  - `bytes.rsplit(b"a,b,c", b",")` ⇒ `[b"c", b"b", b"a"]`; dấu cuối sinh phần rỗng đầu (`[b"", b"b", b"a"]`), dấu đầu sinh phần rỗng cuối (`[b"a", b""]`);
  - không khớp/`sep` dài hơn `data` ⇒ `[data]`; `data` rỗng + `sep` khác rỗng ⇒ `[b""]`; chồng lấn không khớp lại (`b"aaa"` với `b"aa"` ⇒ `[b"", b"a"]`, `b"abab"` với `b"aba"` ⇒ `[b"b", b""]`);
  - `sep` rỗng theo nghĩa Rust `rsplit`: `b"abc"` ⇒ `[b"", b"c", b"b", b"a", b""]`, `b""` ⇒ `[b"", b""]`, `b"a"` ⇒ `[b"", b"a", b""]`;
  - vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `bytes.split`, không panic.
- **`bytes.replace_first(bytes, bytes, bytes) -> bytes`** (`ST-1508`, `VD-1074`, `ADR-056`) — thay **đúng lần khớp không chồng đầu tiên** của `old` bằng `new`; không khớp ⇒ nguyên `data`; `old` rỗng ⇒ chèn `new` một lần ở **đầu** (`new + data`, kể cả `data` rỗng); vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên như `bytes.concat`, không panic.
- **`bytes.replace_last(bytes, bytes, bytes) -> bytes`** (`ST-1508`, `VD-1074`, `ADR-056`) — thay **đúng lần khớp không chồng cuối cùng** của `old` bằng `new`; không khớp ⇒ nguyên `data`; `old` rỗng ⇒ nối `new` một lần ở **cuối** (`data + new`, kể cả `data` rỗng); vượt `MAX_BYTES` ⇒ trap tài nguyên.
- Không đổi hành vi các hàm `bytes.*` cũ; không thêm dependency Cargo mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    for x in bytes.rsplit(b"a\x00,,b\xff,,c", b",,"):
        print(bytes.hex(x))
    print(bytes.hex(bytes.replace_first(b"banana", b"na", b"X")))
    print(bytes.hex(bytes.replace_last(b"banana", b"na", b"X")))
    print(bytes.hex(bytes.replace_first(b"ab", b"", b"-")))
    print(bytes.hex(bytes.replace_last(b"ab", b"", b"-")))
```

- Cần tách trái→phải: giữ `bytes.split`/`bytes.split_once`/`bytes.rsplit_once`.
- Cần thay tất cả: giữ `bytes.replace`; nối: giữ `bytes.join`.
- Cần tách/thay trên `str`: giữ `str.rsplit`/`str.replace_first`/`str.replace_last` (đơn vị ký tự Unicode).

## 3. Bất biến & tương thích

- `API-STD = 618` hàm / **35 module** (`618 = 273 Result[_, Error] + 66 Option/T? + 279 không kênh`; lịch sử `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Ba hàm mới đều không kênh lỗi (`276 → 279` không kênh so với `v0.24.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` không thêm `trim`/`splitn`/`replace_n` trong bản này.
- `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.24.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1508`)

- Unit `dispatch::bytes` 11/11 (rsplit đảo/không khớp/sep rỗng/chồng lấn/trần; replace_first/last đầu/cuối/không khớp/old rỗng/trần `MAX_BYTES`).
- E2E `stdlib_it::bytes` `st1508_bytes_rsplit_replace_ends_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`618 = 273 Result + 66 Option + 279 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.25.0`; ghi trong báo cáo R215 và journal.
