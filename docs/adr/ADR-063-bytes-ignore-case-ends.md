<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-063 — `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` (v0.32.0)

- **Trạng thái:** chấp nhận (`VD-1088`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-062` `eq_ignore_ascii_case`/`to_ascii_*`, `starts_with`/`ends_with`), `ST-1529`..`ST-1531`

## 1. Bối cảnh

`std/bytes` đã có `starts_with`/`ends_with` (phân biệt hoa-thường) và từ `v0.31.0` có `eq_ignore_ascii_case` cho toàn chuỗi. Tách prefix/suffix kiểu HTTP header (`Content-Type:`, `charset=`) hoặc token giao thức cần so khớp đầu/cuối không phân biệt hoa-thường ASCII mà không phải cắt chuỗi rồi so sánh; thao tác này tuyến tính, không cấp phát, an toàn nhị phân.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.starts_with_ignore_ascii_case(data: bytes, prefix: bytes) -> bool` — `true` khi `data.len() >= prefix.len()` và `data[..prefix.len()]` khớp `prefix` theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`); `prefix` rỗng ⇒ `true` kể cả `data` rỗng.
- `bytes.ends_with_ignore_ascii_case(data: bytes, suffix: bytes) -> bool` — `true` khi `data.len() >= suffix.len()` và `data[data.len()-suffix.len()..]` khớp `suffix` theo `eq_ignore_ascii_case`; `suffix` rỗng ⇒ `true` kể cả `data` rỗng.

Cả hai tuyến tính theo độ dài phần so khớp, không cấp phát, không kênh lỗi, không trần mới, không thêm dependency Cargo.

## 3. Hệ quả

- `API-STD`: `635 → 637` hàm, vẫn **35 module**; `637 = 273 Result + 67 Option + 297 không kênh` (+2 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.31-len-0.32.md` cập nhật `637/35`.
- Test: unit `dispatch::bytes` (prefix/suffix khớp/không, độ dài ngắn/dài hơn, rỗng, byte biên `@`/`[`/`0x00`/`0x7F`/`0x80..=0xFF`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 637.
