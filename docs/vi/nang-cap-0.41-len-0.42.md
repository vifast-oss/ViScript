<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.41.0` lên `v0.42.0` (bản chuẩn bị phát hành 2026-12-26)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.42.0`** (2026-12-26, `VD-1108`, `ST-1559`..`ST-1561`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.42.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.41.0`. Bản phát hành công khai trước là `v0.41.0` (2026-12-26, `VD-1056`/`VD-1106`/`VD-1107`).

## 1. Tóm tắt thay đổi

Thêm **2 hàm chia khối / cửa sổ trượt** vào `std/bytes` (`ST-1559`, `VD-1108`, `ADR-073`), đúng ngữ nghĩa `slice::chunks`/`slice::windows` của Rust, trên đơn vị byte thô:

- **`bytes.chunks(data: bytes, size: int) -> list[bytes]`** — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `[]`; `size >= len(data)` ⇒ `[data]`; còn lại chia `data` thành các khối liên tiếp dài `size`, khối cuối có thể ngắn hơn. Vượt `MAX_LIST_ELEMS` (10^7) ⇒ trap tài nguyên.
- **`bytes.windows(data: bytes, size: int) -> list[bytes]`** — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `size > len(data)` (kể cả `data` rỗng) ⇒ `[]`; còn lại trả mọi dãy con dài `size` trượt từng byte (chồng nhau), thứ tự trái→phải. Vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên.

Nhị phân thật kể cả `0x00`/`0x80..=0xFF`; không cấp phát thừa ngoài các phần kết quả, không kênh lỗi, không trần mới ngoài `MAX_LIST_ELEMS`.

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
    in_hex(bytes.chunks(b"abcdef", 2))
    in_hex(bytes.chunks(b"abc", 5))
    in_hex(bytes.chunks(b"", 1))
    in_hex(bytes.windows(b"abcde", 3))
    in_hex(bytes.windows(b"abc", 5))
```

Kết quả: `6162|6364|6566`, `616263`, một dòng trống, `616263|626364|636465`, một dòng trống. `bytes.chunks(b"abc", 0)` hoặc `bytes.windows(b"abc", -1)` trap `VS0501` nêu tên hàm.

## 3. Bất biến & tương thích

- `API-STD = 663` hàm / **35 module** (`663 = 273 Result[_, Error] + 70 Option/T? + 320 không kênh`; lịch sử `v0.41.0`: 661/35, `v0.40.0`: 657/35, `v0.39.0`: 654/35, `v0.38.0`: 648/35, `v0.37.0`: 643/35, `v0.36.0`: 642/35, `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +2 không kênh (trả `list[bytes]`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`), giữ ghim `rusqlite =0.37.0` khi bump `0.42.0`.
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có charset/chuẩn hoá Unicode; chưa có iterator/streaming cho `chunks`/`windows` (trả `list[bytes]` đầy đủ); `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.41.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1559`)

- Unit `dispatch::bytes` 28/28 (`st1559_chunks_windows`: `size<=0` trap `VS0501` nêu tên hàm; `chunks` rỗng/size=1/size=len/size>len/chia dư/không dư/nhị phân `0x00`/`0xFF`/`i64::MAX`; `windows` rỗng/size>len/size=len/size=1/chồng nhau trái→phải/nhị phân; vượt `MAX_LIST_ELEMS` trap trước khi cấp phát).
- E2E `stdlib_it::bytes` `st1559_bytes_chunks_windows_parity` parity interp ≡ VM + `st1559_bytes_chunks_windows_trap` (`VS0501`, exit 101 hai engine); `stdid_tests` 5/5 (`663 = 273 Result + 70 Option + 320 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3; clippy `-D warnings`.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.42.0`; ghi trong báo cáo R232 và journal.
