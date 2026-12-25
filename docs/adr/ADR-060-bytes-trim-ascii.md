<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-060 — `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` (v0.29.0)

- **Trạng thái:** chấp nhận (`VD-1082`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-057` `bytes.trim*` theo tập byte), Rust `[u8]::trim_ascii*`, `ST-1520`..`ST-1522`

## 1. Bối cảnh

`bytes.trim`/`trim_start`/`trim_end` cắt theo **tập byte** do người dùng truyền (`cutset`). Trường hợp phổ biến bỏ khoảng trắng ASCII quanh dữ liệu nhị phân (bản ghi dòng, ô CSV thô, token) hiện phải viết `bytes.trim(data, b" \t\r\n\x0c")` mỗi lần; dễ quên `\x0c` hoặc hiểu nhầm `\x0b`. Rust đã có họ `[u8]::trim_ascii*` làm chuẩn ngữ nghĩa.

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`), dùng đúng tập **khoảng trắng ASCII** của Rust `u8::is_ascii_whitespace` = `{0x20 space, 0x09 TAB, 0x0A LF, 0x0C FF, 0x0D CR}` (không gồm `0x0B` VT, `0x00`, `0x85`, `0xA0` hay byte ≥ `0x80`):

- `bytes.trim_ascii(data: bytes) -> bytes` — bỏ mọi byte khoảng trắng ASCII ở **đầu và cuối** `data`; `data` rỗng ⇒ `b""`; toàn bộ là khoảng trắng ⇒ `b""`.
- `bytes.trim_ascii_start(data: bytes) -> bytes` — chỉ bỏ ở **đầu**.
- `bytes.trim_ascii_end(data: bytes) -> bytes` — chỉ bỏ ở **cuối**.

Ba hàm không kênh lỗi, không đổi kích thước (`kết quả.len() <= data.len()`), tuyến tính, xử lý nhị phân thật kể cả `0x00`/`0xFF` (không cắt), chỉ `Vec` kết quả, không cần trần tài nguyên mới.

## 3. Hệ quả

- `API-STD`: `627 → 630` hàm, vẫn **35 module**; `630 = 273 Result + 67 Option + 290 không kênh` (+3 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.28-len-0.29.md` cập nhật `630/35`.
- Test: unit `dispatch::bytes` (space/TAB/LF/FF/CR hai đầu/đầu/cuối, `0x0B`/`0x00`/`0xFF`/`0x85`/`0xA0` không bị cắt, toàn bộ khoảng trắng ⇒ `b""`, rỗng ⇒ `b""`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 630.
