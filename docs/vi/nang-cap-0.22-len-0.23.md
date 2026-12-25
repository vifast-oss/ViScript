<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.22.0` lên `v0.23.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.23.0`** (2026-12-25, `VD-1070`, `ST-1502`..`ST-1504`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.23.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.22.0`. Bản phát hành công khai trước là `v0.22.0` (2026-12-25, `VD-1056`/`VD-1068`/`VD-1069`).

## 1. Tóm tắt thay đổi

- **`bytes.split(bytes, bytes) -> list[bytes]`** (`ST-1502`, `VD-1070`, `ADR-054`) — tách `data` tại mọi lần xuất hiện **không chồng** của `sep` theo thứ tự trái → phải, **giữ các phần rỗng**:
  - `bytes.split(b"a,,b", b",")` ⇒ `[b"a", b"", b"b"]`; `bytes.split(b"aa", b"a")` ⇒ `[b"", b"", b""]`;
  - không khớp ⇒ `[data]`; `bytes.split(b"", b",")` ⇒ `[b""]`;
  - `sep` rỗng ⇒ tách thành từng byte một (`b"abc"` ⇒ `[b"a", b"b", b"c"]`, `b""` ⇒ `[]`), đồng nhất quy ước `str.split` tách theo scalar;
  - kết quả vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `list.concat`/`bytes.concat`, không panic.
- **`bytes.replace(bytes, bytes, bytes) -> bytes`** (`ST-1502`, `VD-1070`, `ADR-054`) — thay mọi lần xuất hiện **không chồng** của `old` bằng `new` theo thứ tự trái → phải:
  - không khớp ⇒ trả nguyên `data`; `bytes.replace(b"aaa", b"aa", b"b")` ⇒ `b"ba"`;
  - `old` rỗng ⇒ chèn `new` tại mọi biên byte kể cả đầu/cuối (`len(data)+1` lần, đồng nhất `str.replace` với `from` rỗng): `bytes.replace(b"ab", b"", b"-")` ⇒ `b"-a-b-"`;
  - kết quả vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên như `bytes.concat`/`str.replace`, không panic.
- Không đổi hành vi các hàm `bytes.*` cũ; không thêm dependency Cargo mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    let parts = bytes.split(b"a\x00,,b\xff,a", b",")
    print(str(parts.len()))
    for p in parts:
        print(bytes.hex(p))
    print(bytes.hex(bytes.replace(b"a,,b", b",,", b"XX")))
    print(bytes.hex(bytes.replace(b"ab", b"", b"-")))
```

- Cần tách/thay trên `str`: giữ `str.split`/`str.replace` (đơn vị ký tự Unicode).
- Cần chuyển `bytes` sang `list[int]`/`str`: giữ `bytes.list`/`bytes.to_str` (`bytes.to_str` UTF-8 nghiêm ngặt).
- Cả hai hàm mới xử lý **nhị phân** thật (byte `0x00..=0xFF`), không cần chuỗi UTF-8.

## 3. Bất biến & tương thích

- `API-STD = 612` hàm / **35 module** (`612 = 273 Result[_, Error] + 64 Option/T? + 275 không kênh`; lịch sử `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới đều không kênh lỗi; lỗi tài nguyên là trap runtime như phép ghép hiện có.
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` không thêm các hàm khác (`split_once`/`rsplit`/`replace_first`/`trim`) trong bản này.
- `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.22.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1502`)

- Unit `dispatch::bytes` 9/9 (tách/thay nhị phân có `0x00`/`0xFF`, phần rỗng, sep/old rỗng, chồng lấn, không khớp, không panic).
- E2E `stdlib_it::bytes` `st1502_bytes_split_replace_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`612 = 273 Result + 64 Option + 275 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.23.0`; ghi trong báo cáo R213 và journal.
