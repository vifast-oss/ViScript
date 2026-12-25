<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-058 — `bytes.last_index_of`/`contains`/`count` (v0.27.0)

- **Trạng thái:** chấp nhận (`VD-1078`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-054`..`ADR-057`), `bytes.index_of`, `str.find`/`rfind`/`count`/`contains`, `ST-1514`..`ST-1516`

## 1. Bối cảnh

`std/bytes` đã có `bytes.index_of(data, needle) -> int?` (vị trí đầu tiên, offset byte) nhưng chưa có tìm từ phải, kiểm tra chứa hay đếm số lần xuất hiện không chồng. Chương trình xử lý dữ liệu nhị phân phải tự quét `bytes.slice`/`bytes.split` hoặc chuyển sang `str` (không an toàn với byte không phải UTF-8).

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.last_index_of(data: bytes, needle: bytes) -> int?` — vị trí **byte** (0-based) của lần xuất hiện **cuối cùng** của `needle` trong `data`; không khớp/`needle` dài hơn `data` ⇒ `None`; `needle` rỗng ⇒ `Some(data.len())` (nghĩa Rust `str::rfind("")`); chồng lấn được phép (`b"aaaa"` với `b"aa"` ⇒ `Some(2)`, `b"aaa"` với `b"aa"` ⇒ `Some(1)`); không cấp phát, tuyến tính, không panic.
- `bytes.contains(data: bytes, needle: bytes) -> bool` — `true` khi và chỉ khi `needle` là dãy con của `data`; `needle` rỗng ⇒ `true` (kể cả `data` rỗng); `needle` dài hơn `data` ⇒ `false`.
- `bytes.count(data: bytes, needle: bytes) -> int` — số lần xuất hiện **không chồng** của `needle` theo chiều trái→phải (nghĩa Rust `matches`): `b"aaaa"` với `b"aa"` ⇒ `2`; `b"aaa"` với `b"aa"` ⇒ `1`; `b"banana"` với `b"na"` ⇒ `2`; không khớp ⇒ `0`; `needle` rỗng ⇒ `data.len() + 1` (khớp tại mọi biên byte, kể cả đầu/cuối; `b""` với `b""` ⇒ `1`); không cấp phát theo số lần khớp, không trần mới.

Ba hàm không có kênh lỗi `Result`; `last_index_of` có `Option[int]`, `contains` trả `bool`, `count` trả `int`.

## 3. Hệ quả

- `API-STD`: `621 → 624` hàm, vẫn **35 module**; `624 = 273 Result + 67 Option + 284 không kênh` (+1 hàm `Option`, +2 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.26-len-0.27.md` cập nhật `624/35`.
- Test: unit `dispatch::bytes` (tìm cuối, chồng lấn, `needle` rỗng, không khớp, `needle` dài hơn; contains; count không chồng/byte nhị phân `0x00`/`0xFF`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 624.
