<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-065 — `bytes.count_ignore_ascii_case` (v0.34.0)

- **Trạng thái:** chấp nhận (`VD-1092`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-064` `find_ignore_ascii_case`/`contains_ignore_ascii_case`, `bytes.count`), `ST-1535`..`ST-1537`

## 1. Bối cảnh

`std/bytes` đã có `count` (phân biệt hoa-thường), `find_ignore_ascii_case` và `contains_ignore_ascii_case` (`v0.33.0`); thiếu phép **đếm số lần xuất hiện không chồng** theo ASCII ignore-case để hoàn tất nhóm tìm/đếm. Cần ngữ nghĩa đồng bộ `bytes.count` nhưng hạ ASCII `A-Z`/`a-z`, không cấp phát.

## 2. Quyết định

Thêm đúng **1 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.count_ignore_ascii_case(data: bytes, needle: bytes) -> int` — số lần xuất hiện **không chồng** trái→phải của `needle` trong `data` theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`); sau mỗi lần khớp quét tiếp **sau** phần vừa khớp (`b"aaaa"`/`b"aa"` ⇒ `2`); `needle` rỗng ⇒ `data.len() + 1` (`b""` ⇒ `1`, như `bytes.count`); không khớp/`needle` dài hơn ⇒ `0`.

Không cấp phát, không kênh lỗi, không trần mới, nhị phân thật; duyệt cửa sổ trượt (`O(n·m)` tệ nhất với `m = needle.len()`). Không thêm dependency Cargo.

## 3. Hệ quả

- `API-STD`: `639 → 640` hàm, vẫn **35 module**; `640 = 273 Result + 68 Option + 299 không kênh` (+1 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.33-len-0.34.md` cập nhật `640/35`.
- Test: unit `dispatch::bytes` (khớp không chồng, chồng lấn không đếm lại, `needle` rỗng, không khớp/dài hơn, byte biên `@`/`[`/`0x00`/`0x7F`/`0x80..=0xFF`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 640.
