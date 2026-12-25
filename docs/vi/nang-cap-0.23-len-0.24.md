<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.23.0` lên `v0.24.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.24.0`** (2026-12-25, `VD-1072`, `ST-1505`..`ST-1507`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.24.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.23.0`. Bản phát hành công khai trước là `v0.23.0` (2026-12-25, `VD-1056`/`VD-1070`/`VD-1071`).

## 1. Tóm tắt thay đổi

- **`bytes.join(list[bytes], bytes) -> bytes`** (`ST-1505`, `VD-1072`, `ADR-055`) — nối các phần tử `bytes` bằng dấu phân cách:
  - danh sách rỗng ⇒ `b""`; một phần tử ⇒ bản sao phần tử; từ hai phần tử chèn `sep` giữa các phần;
  - tổng độ dài tính bão hoà, vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên như `bytes.concat`, không panic;
  - phần tử không phải `bytes` (vượt kiểu động) ⇒ trap rõ ràng, không panic.
- **`bytes.split_once(bytes, bytes) -> list[bytes]?`** (`ST-1505`, `VD-1072`, `ADR-055`) — tách tại lần xuất hiện **không chồng đầu tiên** của `sep`:
  - khớp ⇒ `Some([b"phần_trước", b"phần_sau"])` đúng 2 phần (giữ phần rỗng ở đầu/cuối); không khớp ⇒ `None`;
  - `sep` rỗng ⇒ `Some([b"", data])`; `data` rỗng + `sep` khác rỗng ⇒ `None` (đúng nghĩa Rust `split_once`).
- **`bytes.rsplit_once(bytes, bytes) -> list[bytes]?`** (`ST-1505`, `VD-1072`, `ADR-055`) — tách tại lần xuất hiện **không chồng cuối cùng** của `sep`:
  - khớp ⇒ `Some([phần_trước, phần_sau])`; không khớp ⇒ `None`;
  - `sep` rỗng ⇒ `Some([data, b""])`; `data` rỗng + `sep` khác rỗng ⇒ `None` (đúng nghĩa Rust `rsplit_once`).
- Không đổi hành vi các hàm `bytes.*` cũ; không thêm dependency Cargo mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    let parts = bytes.split(b"a\x00,,b\xff,a", b",")
    print(bytes.hex(bytes.join(parts, b"-")))
    match bytes.split_once(b"a,,b,,c", b",,"):
        Some(p): print(bytes.hex(p[0]) + "|" + bytes.hex(p[1]))
        None: print("khong-khop")
    match bytes.rsplit_once(b"a,,b,,c", b",,"):
        Some(p): print(bytes.hex(p[0]) + "|" + bytes.hex(p[1]))
        None: print("khong-khop")
```

- Cần tách toàn bộ thành danh sách: giữ `bytes.split` (`ST-1502`).
- Cần thay thế: giữ `bytes.replace` (`ST-1502`).
- Cần tách/thay trên `str`: giữ `str.split_once`/`str.rsplit_once`/`str.join` (đơn vị ký tự Unicode).

## 3. Bất biến & tương thích

- `API-STD = 615` hàm / **35 module** (`615 = 273 Result[_, Error] + 66 Option/T? + 276 không kênh`; lịch sử `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). `split_once`/`rsplit_once` thêm 2 `Option` (64 → 66), `join` thêm 1 hàm không kênh (275 → 276).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` không thêm `rsplit`, `replace_first` hay `trim` trong bản này.
- `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.23.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1505`)

- Unit `dispatch::bytes` 10/10 (join rỗng/1/nhiều/byte nhị phân 0x00/0xFF/trần `MAX_BYTES`/phần tử lạ; split_once/rsplit_once khớp đầu/cuối/giữa/không khớp/sep rỗng/data rỗng/chồng lấn).
- E2E `stdlib_it::bytes` `st1505_bytes_join_split_once_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`615 = 273 Result + 66 Option + 276 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.24.0`; ghi trong báo cáo R214 và journal.
