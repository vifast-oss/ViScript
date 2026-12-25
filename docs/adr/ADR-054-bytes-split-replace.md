<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-054 — `bytes.split`/`bytes.replace` (v0.23.0)

- **Trạng thái:** chấp nhận (`VD-1070`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ST-521`, `ST-531`, `ST-1489`), `str.split`/`str.replace`, `ST-1502`..`ST-1504`

## 1. Bối cảnh

`std/bytes` có `slice`, `concat`, `starts_with`, `ends_with`, `index_of`, `hex`, `from_hex`, đọc/ghi số nguyên LE/BE, nhưng chưa có `split`/`replace`. Chương trình tách dòng/bản ghi hoặc thay dãy byte thường phải đổi sang `bytes.list`/`list[int]` hoặc `bytes.to_str` (chỉ chạy được với UTF-8), làm mất tính chất nhị phân của `bytes`.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.split(bytes, bytes) -> list[bytes]` — tách `data` tại mọi lần xuất hiện **không chồng** của `sep` theo thứ tự trái → phải, **giữ các phần rỗng** (`b"a,,b"` với `b","` ⇒ `[b"a", b"", b"b"]`; `b"aa"` với `b"a"` ⇒ `[b"", b"", b""]`; `b""` với `b","` ⇒ `[b""]`; không khớp ⇒ `[b"a"]`); `sep` rỗng ⇒ tách thành từng byte một (`b"abc"` ⇒ `[b"a", b"b", b"c"]`, `b""` ⇒ `[]`), đồng nhất quy ước `str.split` tách theo scalar. Kết quả vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `list.concat`/`bytes.concat`, không panic.
- `bytes.replace(bytes, bytes, bytes) -> bytes` — thay mọi lần xuất hiện **không chồng** của `old` bằng `new` theo thứ tự trái → phải; không khớp ⇒ trả nguyên `data`; `old` rỗng ⇒ chèn `new` tại mọi biên byte kể cả đầu/cuối (`len(data)+1` lần, đồng nhất `str.replace` với `from` rỗng). Kết quả vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên như `bytes.concat`/`str.replace`, không panic.

## 3. Hệ quả

- `API-STD`: `610 → 612` hàm, vẫn **35 module**; `612 = 273 Result + 64 Option + 275 không kênh` (cả hai hàm không kênh lỗi; lỗi tài nguyên là trap runtime như các phép ghép hiện có).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.22-len-0.23.md` cập nhật `612/35`.
- Test: unit `dispatch::bytes` (tách/thay nhị phân có byte 0xFF, rỗng, không khớp, sep/old rỗng, chồng lấn, giới hạn), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 612.
