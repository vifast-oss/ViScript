<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-056 — `bytes.rsplit`/`bytes.replace_first`/`bytes.replace_last` (v0.25.0)

- **Trạng thái:** chấp nhận (`VD-1074`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-054`, `ADR-055`), `str.rsplit`/`str.replace_first`/`str.replace_last`, `ST-1508`..`ST-1510`

## 1. Bối cảnh

`v0.23.0`/`v0.24.0` đã thêm `bytes.split`/`replace`/`join`/`split_once`/`rsplit_once`, nhưng `std/bytes` vẫn thiếu `rsplit`, `replace_first`, `replace_last` (đều đã có bên `std/str`). Chương trình xử lý dữ liệu nhị phân vẫn phải đổi qua `bytes.list` hoặc tự viết vòng lặp.

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.rsplit(bytes, bytes) -> list[bytes]` — tách **phải → trái** tại mỗi lần xuất hiện **không chồng**, trả các phần theo thứ tự ngược (phần cuối trước); không khớp/`sep` dài hơn `data` ⇒ `[data]`; `data` rỗng + `sep` khác rỗng ⇒ `[b""]`; `sep` rỗng theo nghĩa Rust `rsplit` (`b"abc"` ⇒ `[b"", b"c", b"b", b"a", b""]`, `b""` ⇒ `[b"", b""]`); vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên như `bytes.split`, không panic.
- `bytes.replace_first(bytes, bytes, bytes) -> bytes` — thay **đúng lần khớp không chồng đầu tiên** của `old` bằng `new`; không khớp ⇒ nguyên `data`; `old` rỗng ⇒ chèn `new` một lần ở **đầu** (`new + data`, kể cả `data` rỗng); vượt `MAX_BYTES` ⇒ trap tài nguyên như `bytes.concat`, không panic.
- `bytes.replace_last(bytes, bytes, bytes) -> bytes` — thay **đúng lần khớp không chồng cuối cùng** của `old` bằng `new`; không khớp ⇒ nguyên `data`; `old` rỗng ⇒ nối `new` một lần ở **cuối** (`data + new`, kể cả `data` rỗng); vượt `MAX_BYTES` ⇒ trap tài nguyên.

## 3. Hệ quả

- `API-STD`: `615 → 618` hàm, vẫn **35 module**; `618 = 273 Result + 66 Option + 279 không kênh` (cả ba hàm không kênh lỗi; lỗi tài nguyên là trap runtime như `bytes.concat`/`bytes.split`).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.24-len-0.25.md` cập nhật `618/35`.
- Test: unit `dispatch::bytes` (rsplit đảo/không khớp/sep rỗng/chồng lấn/trần; replace_first/last đầu/cuối/không khớp/old rỗng/trần), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 618.
