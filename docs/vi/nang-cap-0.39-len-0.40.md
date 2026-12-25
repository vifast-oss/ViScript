<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.39.0` lên `v0.40.0` (bản chuẩn bị phát hành 2026-12-26)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.40.0`** (2026-12-26, `VD-1104`, `ST-1553`..`ST-1555`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.40.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.39.0`. Bản phát hành công khai trước là `v0.39.0` (2026-12-25, `VD-1056`/`VD-1102`/`VD-1103`).

## 1. Tóm tắt thay đổi

Thêm **3 thao tác cơ bản** vào `std/bytes` (`ST-1553`, `VD-1104`, `ADR-071`):

- **`bytes.is_empty(data: bytes) -> bool`** — `true` ⇔ `data` rỗng; không trap.
- **`bytes.repeat(data: bytes, n: int) -> bytes`** — nối `n` bản sao theo byte; `n < 0` trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `b""` với mọi `n >= 0` (kể cả `n` rất lớn, không treo); tổng vượt `MAX_BYTES` (10^7) ⇒ trap tài nguyên (tính `u128` trước khi cấp phát); cùng quy ước `str.repeat`.
- **`bytes.reverse(data: bytes) -> bytes`** — đảo thứ tự byte (`b"abc"` ⇒ `b"cba"`; `b""` ⇒ `b""`; byte `0x00`/`0x80..=0xFF` giữ nguyên); nhị phân thật.
- Không kênh lỗi, không trần mới (ngoài `MAX_BYTES` của repeat).

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.is_empty(b""))
    print(bytes.is_empty(b"a"))
    print(bytes.hex(bytes.repeat(b"ab", 3)))
    print(bytes.hex(bytes.repeat(b"", 999999999999)))
    print(bytes.hex(bytes.reverse(b"abc")))
    print(bytes.hex(bytes.reverse(b"\x00\x80\xff")))
```

Kết quả: `true`, `false`, `616261626162`, ``, `636261`, `ff8000`.

## 3. Bất biến & tương thích

- `API-STD = 657` hàm / **35 module** (`657 = 273 Result[_, Error] + 68 Option/T? + 316 không kênh`; lịch sử `v0.39.0`: 654/35, `v0.38.0`: 648/35, `v0.37.0`: 643/35, `v0.36.0`: 642/35, `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +3 không kênh.
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`), giữ ghim `rusqlite =0.37.0` khi bump `0.40.0`.
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.39.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1553`)

- Unit `dispatch::bytes` 26/26 (`st1553_is_empty_repeat_reverse`: rỗng, lặp 0/nhiều/rỗng `i64::MAX`, `n < 0` Err, vượt `MAX_BYTES` Err, `reverse` thường/nhị phân/đối xứng).
- E2E `stdlib_it::bytes` `st1553_bytes_is_empty_repeat_reverse_parity` parity interp ≡ VM + trap `VS0501` `bytes.repeat` n âm; `stdid_tests` 5/5 (`657 = 273 Result + 68 Option + 316 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.40.0`; ghi trong báo cáo R230 và journal.
