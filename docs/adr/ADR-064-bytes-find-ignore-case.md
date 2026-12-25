<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-064 — `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` (v0.33.0)

- **Trạng thái:** chấp nhận (`VD-1090`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-062` `eq_ignore_ascii_case`, `ADR-063` `starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`, `index_of`/`contains`), `ST-1532`..`ST-1534`

## 1. Bối cảnh

`std/bytes` đã có `index_of`/`contains`, `eq_ignore_ascii_case` (`v0.31.0`) và so khớp đầu/cuối không phân biệt hoa-thường (`v0.32.0`); còn thiếu tìm/kiểm dãy con **không phân biệt hoa-thường ASCII** cho token giao thức, header, đường dẫn ASCII. Cần bổ sung đúng một cặp `find`/`contains` đồng bộ ngữ nghĩa `eq_ignore_ascii_case`, không cấp phát, an toàn nhị phân.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.find_ignore_ascii_case(data: bytes, needle: bytes) -> int?` — trả vị trí **byte** (0-based) của lần khớp đầu tiên của `needle` trong `data` theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`); `needle` rỗng ⇒ `Some(0)`; `needle` dài hơn `data` hoặc không khớp ⇒ `None`.
- `bytes.contains_ignore_ascii_case(data: bytes, needle: bytes) -> bool` — `true` khi `needle` rỗng hoặc có ít nhất một vị trí khớp theo quy tắc trên; ngược lại `false`.

Hai hàm **không cấp phát**, không kênh lỗi, không trần mới, nhị phân thật; duyệt cửa sổ trượt trái→phải, mỗi cửa sổ so khớp `eq_ignore_ascii_case` (tệ nhất `O(n·m)` với `m = needle.len()`, thực tế tuyến tính cho mẫu ngắn; không đổi độ phức tạp của `bytes.index_of` vốn cũng duyệt cửa sổ). Không thêm dependency Cargo.

## 3. Hệ quả

- `API-STD`: `637 → 639` hàm, vẫn **35 module**; `639 = 273 Result + 68 Option + 298 không kênh` (+1 `Option`, +1 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.32-len-0.33.md` cập nhật `639/35`.
- Test: unit `dispatch::bytes` (khớp đầu/giữa/cuối, không khớp, `needle` rỗng/dài hơn, byte biên `@`/`[`/`0x00`/`0x7F`/`0x80..=0xFF`, nhiều lần khớp trả vị trí đầu), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 639.
