<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.35.0` lên `v0.36.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.36.0`** (2026-12-25, `VD-1096`, `ST-1541`..`ST-1543`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.36.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.35.0`. Bản phát hành công khai trước là `v0.35.0` (2026-12-25, `VD-1056`/`VD-1094`/`VD-1095`).

## 1. Tóm tắt thay đổi

Thêm **1 hàm tách giữ dấu phân cách** vào `std/bytes` (`ST-1541`, `VD-1096`, `ADR-067`):

- **`bytes.split_inclusive(data: bytes, sep: bytes) -> list[bytes]`** — tách `data` trái→phải theo từng lần khớp **không chồng** của `sep`, mỗi phần gồm cả `sep` ở cuối (trừ phần cuối còn lại); giống Rust `str::split_inclusive` trên đơn vị byte:
  - `sep` khác rỗng: `b"a,b,c"`/`b","` ⇒ `[b"a,", b"b,", b"c"]`; `b"a,b,"`/`b","` ⇒ `[b"a,", b"b,"]` (không có phần rỗng cuối); `b""`/b","` ⇒ `[]`; không khớp ⇒ `[data]`.
  - `sep` rỗng theo bảng Rust `str::split_inclusive`: `b"abc"`/`b""` ⇒ `[b"", b"a", b"b", b"c"]`; `b""`/`b""` ⇒ `[b""]`.
  - Nhị phân thật kể cả `0x00`/`0x80..=0xFF`, không kênh lỗi, không trần mới, không thêm dependency Cargo mới; vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `bytes.split`.

## 2. Ví dụ

```python
use std/bytes

fn in_hex(parts: list[bytes]):
    var out = ""
    var i = 0
    for x in parts:
        if i > 0:
            out = out + "|"
        out = out + bytes.hex(x)
        i = i + 1
    print(out)

fn main():
    in_hex(bytes.split_inclusive(b"a,b,c", b","))
    in_hex(bytes.split_inclusive(b"a,b,", b","))
    in_hex(bytes.split_inclusive(b"abc", b""))
```

Kết quả: `612c|622c|63`, `612c|622c`, `|61|62|63`.

## 3. Bất biến & tương thích

- `API-STD = 642` hàm / **35 module** (`642 = 273 Result[_, Error] + 68 Option/T? + 301 không kênh`; lịch sử `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +1 không kênh (`split_inclusive`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có `split_terminator`/charset/chuẩn hoá Unicode (chỉ ASCII hoa-thường; byte ≥ `0x80` giữ nguyên); `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.35.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1541`)

- Unit `dispatch::bytes` 22/22 (`st1541_split_inclusive`: thường/đầu/cuối/liên tiếp, không khớp, `data` rỗng, `sep` rỗng `b"abc"`/`b""`/`b","`, nhiều byte `b"--"`, nhị phân `0x00`/`0xFF`, chồng lấn `aaaa`/`aa`).
- E2E `stdlib_it::bytes` `st1541_bytes_split_inclusive_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`642 = 273 Result + 68 Option + 301 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.36.0`; ghi trong báo cáo R226 và journal.
