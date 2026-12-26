<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.42.0` lên `v0.43.0` (bản chuẩn bị phát hành 2026-12-26)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.43.0`** (2026-12-26, `VD-1110`, `ST-1562`..`ST-1564`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.43.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.42.0`. Bản phát hành công khai trước là `v0.42.0` (2026-12-26, `VD-1056`/`VD-1108`/`VD-1109`).

## 1. Tóm tắt thay đổi

Thêm **2 hàm chia khối chính xác / từ phải sang trái** vào `std/bytes` (`ST-1562`, `VD-1110`, `ADR-074`), đúng ngữ nghĩa `slice::chunks_exact`/`slice::rchunks` của Rust, trên đơn vị byte thô:

- **`bytes.chunks_exact(data: bytes, size: int) -> list[bytes]`** — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `[]`; `size > len(data)` ⇒ `[]`; còn lại trả `floor(len/size)` khối liên tiếp dài đúng `size`, bỏ phần dư cuối. Vượt `MAX_LIST_ELEMS` (10^7) ⇒ trap tài nguyên.
- **`bytes.rchunks(data: bytes, size: int) -> list[bytes]`** — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `[]`; `size >= len(data)` ⇒ `[data]`; còn lại chia từ phải sang trái thành các khối dài `size`, khối đầu tiên (bên trái) có thể ngắn hơn. Vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên.

Nhị phân thật kể cả `0x00`/`0x80..=0xFF`; không cấp phát thừa ngoài các phần kết quả, không kênh lỗi, không trần mới ngoài `MAX_LIST_ELEMS`.

## 2. Ví dụ

```python
use std/bytes

fn main():
    for x in bytes.chunks_exact(b"abcde", 2):
        print(bytes.hex(x))
    for x in bytes.rchunks(b"abcde", 2):
        print(bytes.hex(x))
```

Kết quả: `6162`, `6364` (bỏ dư `65`); `6465`, `6263`, `61` (chia phải→trái, khối đầu ngắn hơn). `bytes.chunks_exact(b"abc", 0)` hoặc `bytes.rchunks(b"abc", -1)` trap `VS0501` nêu tên hàm.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result[_, Error] + 70 Option/T? + 322 không kênh`; lịch sử `v0.42.0`: 663/35, `v0.41.0`: 661/35, `v0.40.0`: 657/35, `v0.39.0`: 654/35, `v0.38.0`: 648/35, `v0.37.0`: 643/35, `v0.36.0`: 642/35, `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +2 không kênh (trả `list[bytes]`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`), giữ ghim `rusqlite =0.37.0` khi bump `0.43.0`.
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có charset/chuẩn hoá Unicode; chưa có iterator/streaming cho `chunks_exact`/`rchunks` (trả `list[bytes]` đầy đủ); chưa có `rchunks_exact`; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.42.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1562`)

- Unit `dispatch::bytes` 29/29 (`st1562_chunks_exact_rchunks`: `size<=0` trap `VS0501` nêu tên hàm; `chunks_exact` rỗng/`size>len`/bỏ dư cuối/đúng size/nhị phân/`i64::MAX`; `rchunks` rỗng/`size>=len`/phải→trái/khối đầu ngắn hơn/nhị phân/`i64::MAX`; vượt `MAX_LIST_ELEMS` trap trước khi cấp phát).
- E2E `stdlib_it::bytes` `st1562_bytes_chunks_exact_rchunks_parity` parity interp ≡ VM + `st1562_bytes_chunks_exact_rchunks_trap` (`VS0501`, exit 101 hai engine); `stdid_tests` 5/5 (`665 = 273 Result + 70 Option + 322 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3; clippy `-D warnings`.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.43.0`; ghi trong báo cáo R233 và journal.
