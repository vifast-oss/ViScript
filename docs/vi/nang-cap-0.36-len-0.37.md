<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.36.0` lên `v0.37.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.37.0`** (2026-12-25, `VD-1098`, `ST-1544`..`ST-1546`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.37.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.36.0`. Bản phát hành công khai trước là `v0.36.0` (2026-12-25, `VD-1056`/`VD-1096`/`VD-1097`).

## 1. Tóm tắt thay đổi

Thêm **1 hàm tách bỏ dấu phân cách cuối** vào `std/bytes` (`ST-1544`, `VD-1098`, `ADR-068`):

- **`bytes.split_terminator(data: bytes, sep: bytes) -> list[bytes]`** — tách `data` trái→phải theo từng lần khớp **không chồng** của `sep`, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep`, giống Rust `str::split_terminator` trên đơn vị byte: `b"a,b,c"`/`b","` ⇒ `[b"a", b"b", b"c"]`; `b"a,b,"`/`b","` ⇒ `[b"a", b"b"]`; `b","`/`b","` ⇒ `[b""]`; `b",,"`/`b","` ⇒ `[b"", b""]`; `b""`/`b","` ⇒ `[]`; `sep` rỗng theo bảng Rust `str::split_terminator`: `b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`, `b""` ⇒ `[b""]`; vượt `MAX_LIST_ELEMS` ⇒ trap; nhị phân thật kể cả `0x00`/`0x80..=0xFF`, không kênh lỗi, không trần mới.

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
    in_hex(bytes.split_terminator(b"a,b,c", b","))
    in_hex(bytes.split_terminator(b"a,b,", b","))
    in_hex(bytes.split_terminator(b"abc", b""))
```

Kết quả: `61|62|63`, `61|62`, `|61|62|63`.

## 3. Bất biến & tương thích

- `API-STD = 643` hàm / **35 module** (`643 = 273 Result[_, Error] + 68 Option/T? + 302 không kênh`; lịch sử `v0.36.0`: 642/35, `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +1 không kênh (`split_terminator`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.36.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1544`)

- Unit `dispatch::bytes` 23/23 (`st1544_split_terminator`: thường/đầu/cuối/liên tiếp, không khớp, `data` rỗng, `sep` rỗng, nhiều byte, nhị phân `0x00`/`0xFF`).
- E2E `stdlib_it::bytes` `st1544_bytes_split_terminator_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`643 = 273 Result + 68 Option + 302 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.37.0`; ghi trong báo cáo R227 và journal.
