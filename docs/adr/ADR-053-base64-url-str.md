<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-053 — `base64.encode_url_str`/`decode_url_str` (v0.22.0)

- **Trạng thái:** chấp nhận (`VD-1068`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `ADR-050` (`base64.encode_url_bytes`/`decode_url_bytes`), `ST-1489`, `ST-1499`..`ST-1501`

## 1. Bối cảnh

`std/base64` có `encode_str`/`decode_str` (bảng chuẩn có padding) và `encode_url_bytes`/`decode_url_bytes` (URL-safe không padding cho `bytes`), nhưng chưa có biến thể URL-safe nhận/trả `str` trực tiếp. Chương trình xử lý token/URL-safe từ `str` phải đổi qua `bytes.from_str`/`bytes.to_str` hoặc `list[int]`.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/base64` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `base64.encode_url_str(str) -> str` — mã hoá UTF-8 bytes của `str` bằng bảng URL-safe RFC 4648 §5 (`A-Za-z0-9-_`), không padding; kết quả trùng `base64.encode_url_bytes(bytes.from_str(s))`; không kênh lỗi (mọi `str` hợp lệ).
- `base64.decode_url_str(str) -> Result[str, Error]` — giải mã bằng bảng URL-safe, cùng quy tắc padding/bit đệm/lỗi/thông điệp như `decode_url`/`decode_url_bytes`, rồi kiểm UTF-8 nghiêm ngặt; byte không phải UTF-8 ⇒ `Err(Error)` dữ liệu `"base64: byte giải mã không phải UTF-8"`. Không panic/trap dữ liệu sai.

## 3. Hệ quả

- `API-STD`: `608 → 610` hàm, vẫn **35 module**; `610 = 273 Result + 64 Option + 273 không kênh` (`decode_url_str` thêm 1 `Result`, `encode_url_str` thêm 1 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.21-len-0.22.md` cập nhật `610/35`.
- Test: unit `dispatch::base64` (roundtrip `str` Unicode/emoji/rỗng, khớp `encode_url_bytes`/`decode_url_bytes`, lỗi ký tự/padding/bit đệm/UTF-8), E2E `stdlib_it` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 610.
