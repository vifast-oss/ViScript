<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-068 — `bytes.split_terminator` (v0.37.0)

- **Trạng thái:** chấp nhận (`VD-1098`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`bytes.split`, `bytes.split_inclusive`), `ST-1544`..`ST-1546`

## 1. Bối cảnh

`std/bytes` đã có `split`, `splitn`, `split_inclusive` và `rsplitn`. Thiếu `split_terminator(data, sep)` — tách như `split` nhưng bỏ phần rỗng cuối khi `data` kết thúc bằng `sep` (dùng cho bản ghi có dấu phân cách cuối, như dòng kết thúc bằng newline), giống Rust `str::split_terminator` trên byte.

## 2. Quyết định

Thêm đúng **1 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.split_terminator(data: bytes, sep: bytes) -> list[bytes]` — tách trái→phải theo khớp không chồng của `sep`, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep`, giống Rust `str::split_terminator` trên đơn vị byte:
  - `sep` khác rỗng: `b"a,b,c"`/`b","` ⇒ `[b"a", b"b", b"c"]`; `b"a,b,"`/`b","` ⇒ `[b"a", b"b"]`; `b","`/`b","` ⇒ `[b""]`; `b",,"`/`b","` ⇒ `[b"", b""]`; `b""`/`b","` ⇒ `[]`; không khớp ⇒ `[data]`.
  - `sep` rỗng theo bảng Rust `str::split_terminator`: `b"abc"`/`b""` ⇒ `[b"", b"a", b"b", b"c"]`; `b""`/`b""` ⇒ `[b""]`.
  - Nhị phân thật kể cả `0x00`/`0x80..=0xFF`; không kênh lỗi, không trần mới; vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `bytes.split`.

## 3. Hệ quả

- `API-STD`: `642 → 643` hàm, vẫn **35 module**; `643 = 273 Result + 68 Option + 302 không kênh` (+1 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.36-len-0.37.md` cập nhật `643/35`.
- Triển khai trong module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/split_terminator.rs` để giữ `dispatch/bytes.rs` <1000 dòng (hiện 997).
- Test: unit `dispatch::bytes` (thường/đầu/cuối/liên tiếp/không khớp/`data` rỗng/`sep` rỗng/nhiều byte/nhị phân/vượt trần nếu dựng được), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 643.
