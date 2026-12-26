<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.40.0` lên `v0.41.0` (bản chuẩn bị phát hành 2026-12-26)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.41.0`** (2026-12-26, `VD-1106`, `ST-1556`..`ST-1558`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.41.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.40.0`. Bản phát hành công khai trước là `v0.40.0` (2026-12-26, `VD-1056`/`VD-1104`/`VD-1105`).

## 1. Tóm tắt thay đổi

Thêm **4 hàm tiền tố/hậu tố** vào `std/bytes` (`ST-1556`, `VD-1106`, `ADR-072`), khớp ngữ nghĩa `str.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` (`ST-560`/`VD-646`), trên đơn vị byte thô:

- **`bytes.remove_prefix(data: bytes, prefix: bytes) -> bytes`** — nếu `data` bắt đầu bằng `prefix` (kể cả `prefix` rỗng) trả phần còn lại sau `prefix`; không khớp ⇒ trả nguyên `data`; không bao giờ lỗi.
- **`bytes.remove_suffix(data: bytes, suffix: bytes) -> bytes`** — nếu `data` kết thúc bằng `suffix` (kể cả `suffix` rỗng) trả phần còn lại trước `suffix`; không khớp ⇒ trả nguyên `data`; không bao giờ lỗi.
- **`bytes.strip_prefix(data: bytes, prefix: bytes) -> bytes?`** — khớp ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `prefix` rỗng ⇒ `Some(data)`.
- **`bytes.strip_suffix(data: bytes, suffix: bytes) -> bytes?`** — khớp ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `suffix` rỗng ⇒ `Some(data)`.

Nhị phân thật kể cả `0x00`/`0x80..=0xFF`; không cấp phát thừa ngoài bản sao kết quả, không kênh lỗi, không trần mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.hex(bytes.remove_prefix(b"abcdef", b"ab")))
    print(bytes.hex(bytes.remove_prefix(b"abcdef", b"zz")))
    print(bytes.hex(bytes.remove_suffix(b"abcdef", b"ef")))
    match bytes.strip_prefix(b"abcdef", b"ab"):
        Some(x): print(bytes.hex(x))
        None: print("khong-khop")
    match bytes.strip_suffix(b"abcdef", b"zz"):
        Some(x): print(bytes.hex(x))
        None: print("khong-khop")
```

Kết quả: `63646566`, `616263646566`, `61626364`, `63646566`, `khong-khop`.

## 3. Bất biến & tương thích

- `API-STD = 661` hàm / **35 module** (`661 = 273 Result[_, Error] + 70 Option/T? + 318 không kênh`; lịch sử `v0.40.0`: 657/35, `v0.39.0`: 654/35, `v0.38.0`: 648/35, `v0.37.0`: 643/35, `v0.36.0`: 642/35, `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +2 `Option` +2 không kênh.
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`), giữ ghim `rusqlite =0.37.0` khi bump `0.41.0`.
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.40.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1556`)

- Unit `dispatch::bytes` 27/27 (`st1556_remove_strip_prefix_suffix`: khớp/không khớp/rỗng/data rỗng/prefix dài hơn/nhiều byte/nhị phân `0x00`/`0xFF`/đối chiếu `remove_*` với `strip_*`).
- E2E `stdlib_it::bytes` `st1556_bytes_affix_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`661 = 273 Result + 70 Option + 318 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.41.0`; ghi trong báo cáo R231 và journal.
