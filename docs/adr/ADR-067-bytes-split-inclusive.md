<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-067 — `bytes.split_inclusive` (v0.36.0)

- **Trạng thái:** chấp nhận (`VD-1096`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`bytes.split`, `bytes.splitn`), `ST-1541`..`ST-1543`

## 1. Bối cảnh

`std/bytes` đã có `split(data, sep)` (bỏ dấu tách khỏi các phần) và `splitn(data, sep, n)` (giới hạn số phần). Thiếu `split_inclusive(data, sep)` — tách nhưng **giữ `sep` ở cuối mỗi phần** (trừ phần cuối nếu không kết thúc bằng `sep`), hữu ích cho dòng có dấu xuống dòng / bản ghi có dấu phân cách khi cần ghép lại chính xác từng phần.

## 2. Quyết định

Thêm đúng **1 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.split_inclusive(data: bytes, sep: bytes) -> list[bytes]` — tách `data` trái→phải theo từng lần khớp **không chồng** của `sep`, mỗi phần gồm cả `sep` ở cuối (trừ phần cuối còn lại); giống Rust `str::split_inclusive` trên đơn vị byte:
  - `sep` khác rỗng: `b"a,b,c"`/`b","` ⇒ `[b"a,", b"b,", b"c"]`; `b"a,b,"`/`b","` ⇒ `[b"a,", b"b,"]` (không có phần rỗng cuối); `b""`/b","` ⇒ `[]`; không khớp ⇒ `[data]`.
  - `sep` rỗng theo bảng Rust `str::split_inclusive`: `b"abc"`/`b""` ⇒ `[b"", b"a", b"b", b"c"]`; `b""`/`b""` ⇒ `[b""]`.
  - `sep` không khớp/chồng lấn: khớp không chồng trái→phải như `bytes.split`; nhị phân thật kể cả `0x00`/`0x80..=0xFF`; không kênh lỗi, không trần mới; vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `bytes.split`.

## 3. Hệ quả

- `API-STD`: `641 → 642` hàm, vẫn **35 module**; `642 = 273 Result + 68 Option + 301 không kênh` (+1 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.35-len-0.36.md` cập nhật `642/35`.
- Test: unit `dispatch::bytes` (khớp thường/đầu/cuối/liên tiếp, không khớp, `data` rỗng, `sep` rỗng `b"abc"`/`b""`/`b","`, nhiều byte `b"--"`, nhị phân `0x00`/`0xFF`, vượt trần nếu dựng được), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 642. Trước khi thêm vào `crates/vis-runtime/src/stdlib/dispatch/bytes.rs` (991 dòng, trần 1000) phải nén comment cũ để giữ <1000 dòng.
