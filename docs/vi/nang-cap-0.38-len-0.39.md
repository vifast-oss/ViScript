<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.38.0` lên `v0.39.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.39.0`** (2026-12-25, `VD-1102`, `ST-1550`..`ST-1552`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.39.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.38.0`. Bản phát hành công khai trước là `v0.38.0` (2026-12-25, `VD-1056`/`VD-1100`/`VD-1101`).

## 1. Tóm tắt thay đổi

Thêm **6 vị từ phân loại ASCII** vào `std/bytes` (`ST-1550`, `VD-1102`, `ADR-070`), cùng quy ước bốn vị từ nhóm của `v0.38.0` (không rỗng, mọi byte thuộc nhóm, rỗng ⇒ `false`, byte `>= 0x80` ⇒ `false`), khớp Rust `u8::is_ascii_*`:

- **`bytes.is_ascii_hexdigit(data: bytes) -> bool`** — `0-9`, `A-F`, `a-f`.
- **`bytes.is_ascii_lowercase(data: bytes) -> bool`** — `a-z`.
- **`bytes.is_ascii_uppercase(data: bytes) -> bool`** — `A-Z`.
- **`bytes.is_ascii_control(data: bytes) -> bool`** — `0x00..=0x1F` hoặc `0x7F`.
- **`bytes.is_ascii_graphic(data: bytes) -> bool`** — `0x21..=0x7E` (không gồm space `0x20`).
- **`bytes.is_ascii_punctuation(data: bytes) -> bool`** — byte in được không phải chữ/số (`is_ascii_graphic && !is_ascii_alphanumeric`).

Không trap, không cấp phát, dừng ở byte sai đầu tiên, nhị phân thật, không kênh lỗi, không trần mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.is_ascii_hexdigit(b"0aF"))
    print(bytes.is_ascii_hexdigit(b""))
    print(bytes.is_ascii_lowercase(b"abc"))
    print(bytes.is_ascii_uppercase(b"ABC"))
    print(bytes.is_ascii_control(b"\x00\x1f\x7f"))
    print(bytes.is_ascii_control(b"\x20"))
    print(bytes.is_ascii_graphic(b"!~"))
    print(bytes.is_ascii_graphic(b" "))
    print(bytes.is_ascii_punctuation(b"!@#"))
    print(bytes.is_ascii_punctuation(b"a"))
```

Kết quả: `true`, `false`, `true`, `true`, `true`, `false`, `true`, `false`, `true`, `false`.

## 3. Bất biến & tương thích

- `API-STD = 654` hàm / **35 module** (`654 = 273 Result[_, Error] + 68 Option/T? + 313 không kênh`; lịch sử `v0.38.0`: 648/35, `v0.37.0`: 643/35, `v0.36.0`: 642/35, `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +6 không kênh (`is_ascii_*` lớp phân loại).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`), giữ ghim `rusqlite =0.37.0` khi bump `0.39.0`.
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.38.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1550`)

- Unit `dispatch::bytes` 25/25 (`st1550_is_ascii_class_predicates`: đối chiếu toàn bộ 256 byte cho từng vị từ với `u8::is_ascii_*`, rỗng, mẫu trộn, biên `0x20`/`0x21`/`0x7E`/`0x7F`/`0x80`).
- E2E `stdlib_it::bytes` `st1550_bytes_is_ascii_class_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`654 = 273 Result + 68 Option + 313 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.39.0`; ghi trong báo cáo R229 và journal.
