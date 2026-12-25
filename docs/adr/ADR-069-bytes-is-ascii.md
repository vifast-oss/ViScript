<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-069 — `bytes.is_ascii*` (v0.38.0)

- **Trạng thái:** chấp nhận (`VD-1100`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes`, `std/str.is_ascii*`, `ST-1547`..`ST-1549`

## 1. Bối cảnh

`std/str` đã có `is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`, nhưng `std/bytes` chưa có vị từ ASCII nào ngoài `eq_ignore_ascii_case`/`find_ignore_ascii_case`/`count_ignore_ascii_case`. Người dùng `bytes` (HTTP header, tên miền, dữ liệu nhị phân cần kiểm an toàn ASCII) phải chuyển `list[int]` hoặc `str` mất nhị phân. Cần bộ vị từ ASCII trực tiếp trên `bytes`, nhị phân thật kể cả `0x80..=0xFF`.

## 2. Quyết định

Thêm **5 hàm** vào `std/bytes` (append cuối registry, giữ index cũ; additive, không `vis migrate`):

- `bytes.is_ascii(data: bytes) -> bool` — `true` ⇔ **mọi** byte `< 0x80`; `data` rỗng ⇒ `true` (mệnh đề "mọi byte đều ASCII" đúng với rỗng, giống `str.is_ascii("")`); byte `0x80..=0xFF` bất kỳ ⇒ `false`.
- `bytes.is_ascii_digit(data: bytes) -> bool` — `true` ⇔ `data` **không rỗng** và mọi byte thuộc `0-9` (`0x30..=0x39`).
- `bytes.is_ascii_alphabetic(data: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `A-Z`/`a-z`.
- `bytes.is_ascii_alphanumeric(data: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `0-9`/`A-Z`/`a-z`.
- `bytes.is_ascii_whitespace(data: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc đúng tập ASCII whitespace của Rust `u8::is_ascii_whitespace`: `0x20` space, `0x09` TAB, `0x0A` LF, `0x0C` FF, `0x0D` CR; **không** gồm `0x0B` VT, `0x00`, `0xA0`, `>= 0x80` (khớp `str.is_ascii_whitespace` và `bytes.trim_ascii`).
- Bốn vị từ nhóm (`digit`/`alphabetic`/`alphanumeric`/`whitespace`) theo đúng quy ước `str.is_ascii_*`: rỗng ⇒ `false`, trộn một byte sai ở bất kỳ vị trí nào ⇒ `false`, dừng ở byte sai đầu tiên; không trap, không cấp phát, nhị phân thật.

## 3. Hệ quả

- `API-STD`: `643 → 648` hàm, vẫn **35 module**; `648 = 273 Result + 68 Option + 307 không kênh` (+5 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.37-len-0.38.md` cập nhật `648/35`.
- Triển khai trong module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/ascii_pred.rs` để giữ `dispatch/bytes.rs` <1000 dòng (đang 999).
- Test: unit `dispatch::bytes` (so khớp Rust trên toàn bộ 256 byte cho từng vị từ + rỗng + chuỗi trộn + ngưỡng `0x7F`/`0x80`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 648.
