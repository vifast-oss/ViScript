<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.37.0` lên `v0.38.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.38.0`** (2026-12-25, `VD-1100`, `ST-1547`..`ST-1549`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.38.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.37.0`. Bản phát hành công khai trước là `v0.37.0` (2026-12-25, `VD-1056`/`VD-1098`/`VD-1099`).

## 1. Tóm tắt thay đổi

Thêm bộ **5 vị từ ASCII** vào `std/bytes` (`ST-1547`, `VD-1100`, `ADR-069`), khớp quy ước `str.is_ascii*` và bảng Rust `u8::is_ascii*`:

- **`bytes.is_ascii(data: bytes) -> bool`** — `true` ⇔ mọi byte `< 0x80`; `data` rỗng ⇒ `true`; byte `0x80..=0xFF` bất kỳ ⇒ `false`.
- **`bytes.is_ascii_digit(data: bytes) -> bool`** — `true` ⇔ `data` không rỗng và mọi byte thuộc `0-9`.
- **`bytes.is_ascii_alphabetic(data: bytes) -> bool`** — `true` ⇔ không rỗng và mọi byte thuộc `A-Z`/`a-z`.
- **`bytes.is_ascii_alphanumeric(data: bytes) -> bool`** — `true` ⇔ không rỗng và mọi byte thuộc `0-9`/`A-Z`/`a-z`.
- **`bytes.is_ascii_whitespace(data: bytes) -> bool`** — `true` ⇔ không rỗng và mọi byte thuộc đúng tập Rust `u8::is_ascii_whitespace`: space `0x20`, TAB `0x09`, LF `0x0A`, FF `0x0C`, CR `0x0D`; **không** gồm VT `0x0B`, NUL `0x00`, NBSP `0xA0`, byte `>= 0x80`.

Bốn vị từ nhóm: rỗng ⇒ `false`, một byte sai bất kỳ vị trí ⇒ `false` (dừng ở byte sai đầu tiên). Không trap, không cấp phát, nhị phân thật, không kênh lỗi, không trần mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.is_ascii(b""))
    print(bytes.is_ascii(b"abc\x7f"))
    print(bytes.is_ascii(b"abc\x80"))
    print(bytes.is_ascii_digit(b"123"))
    print(bytes.is_ascii_digit(b""))
    print(bytes.is_ascii_alphabetic(b"aZ"))
    print(bytes.is_ascii_alphanumeric(b"aZ0"))
    print(bytes.is_ascii_whitespace(b" \x09\x0a\x0d\x0c"))
    print(bytes.is_ascii_whitespace(b"\x0b"))
```

Kết quả: `true`, `true`, `false`, `true`, `false`, `true`, `true`, `true`, `false`.

## 3. Bất biến & tương thích

- `API-STD = 648` hàm / **35 module** (`648 = 273 Result[_, Error] + 68 Option/T? + 307 không kênh`; lịch sử `v0.37.0`: 643/35, `v0.36.0`: 642/35, `v0.35.0`: 641/35, `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +5 không kênh (`is_ascii*`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.37.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1547`)

- Unit `dispatch::bytes` 24/24 (`st1547_is_ascii_predicates`: đối chiếu toàn bộ 256 byte cho từng vị từ với bảng Rust, rỗng/trộn/ngưỡng `0x7F`/`0x80`/`0xFF`, whitespace không VT/NUL/NBSP/≥`0x80`).
- E2E `stdlib_it::bytes` `st1547_bytes_is_ascii_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`648 = 273 Result + 68 Option + 307 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.38.0`; ghi trong báo cáo R228 và journal.
