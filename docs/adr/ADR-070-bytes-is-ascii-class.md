<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-070 — `bytes.is_ascii_*` lớp phân loại (v0.39.0)

- **Trạng thái:** chấp nhận (`VD-1102`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`is_ascii*` từ `v0.38.0`), `std/str.is_ascii*`, `ST-1550`..`ST-1552`

## 1. Bối cảnh

`v0.38.0` thêm 5 vị từ ASCII cơ bản (`is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`) vào `std/bytes`. Còn thiếu các lớp phân loại ASCII phổ biến khác của Rust `u8::is_ascii_*` (`is_ascii_hexdigit`, `is_ascii_lowercase`, `is_ascii_uppercase`, `is_ascii_control`, `is_ascii_graphic`, `is_ascii_punctuation`) để kiểm dữ liệu byte không cần chuyển sang `str`/`list[int]`.

## 2. Quyết định

Thêm **6 hàm** vào `std/bytes` (append cuối registry, giữ index cũ; additive, không `vis migrate`), cùng quy ước bốn vị từ nhóm của `v0.38.0` (không rỗng, mọi byte thuộc nhóm; rỗng ⇒ `false`; byte `>= 0x80` không thuộc nhóm nào; không trap, không cấp phát, dừng ở byte sai đầu tiên):

- `bytes.is_ascii_hexdigit(data: bytes) -> bool` — mọi byte thuộc `0-9`, `A-F`, `a-f` (`u8::is_ascii_hexdigit`).
- `bytes.is_ascii_lowercase(data: bytes) -> bool` — mọi byte thuộc `a-z` (`u8::is_ascii_lowercase`).
- `bytes.is_ascii_uppercase(data: bytes) -> bool` — mọi byte thuộc `A-Z` (`u8::is_ascii_uppercase`).
- `bytes.is_ascii_control(data: bytes) -> bool` — mọi byte thuộc `0x00..=0x1F` hoặc `0x7F` (`u8::is_ascii_control`).
- `bytes.is_ascii_graphic(data: bytes) -> bool` — mọi byte thuộc `0x21..=0x7E` (in được, không gồm space `0x20`, `u8::is_ascii_graphic`).
- `bytes.is_ascii_punctuation(data: bytes) -> bool` — mọi byte in được không phải chữ/số (`is_ascii_graphic && !is_ascii_alphanumeric`; đúng tập `u8::is_ascii_punctuation`: `! " # $ % & ' ( ) * + , - . / : ; < = > ? @ [ \ ] ^ _ ` { | } ~`).

## 3. Hệ quả

- `API-STD`: `648 → 654` hàm, vẫn **35 module**; `654 = 273 Result + 68 Option + 313 không kênh` (+6 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo; giữ ghim `rusqlite =0.37.0`.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.38-len-0.39.md` cập nhật `654/35`.
- Mở rộng `crates/vis-runtime/src/stdlib/dispatch/bytes/ascii_pred.rs`; giữ `dispatch/bytes.rs` <1000 dòng (đang 999, nén chú thích khi thêm nhánh).
- Test: unit đối chiếu toàn bộ 256 byte với `u8::is_ascii_*` cho 6 vị từ + rỗng + chuỗi trộn + ngưỡng `0x20`/`0x21`/`0x7E`/`0x7F`/`0x80`, E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 654.
