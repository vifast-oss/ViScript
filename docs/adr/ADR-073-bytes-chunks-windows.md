<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-073 — `bytes.chunks`, `bytes.windows` (v0.42.0)

- **Trạng thái:** chấp nhận (`VD-1108`, 2026-12-26, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes`, `slice::chunks`/`slice::windows` của Rust, `ST-1559`..`ST-1561`

## 1. Bối cảnh

`std/bytes` có `split`/`splitn`/`split_inclusive`/`split_terminator`/`slice` nhưng chưa có chia khối cố định (`chunks`) hay cửa sổ trượt chồng nhau (`windows`) như slice Rust. Người dùng phải tự vòng `slice`/`from_list` hoặc `list[int]`.

## 2. Quyết định

Thêm **2 hàm** vào `std/bytes` (append cuối registry, giữ index cũ; additive, không `vis migrate`), đơn vị byte, nhị phân thật, không kênh lỗi:

- `bytes.chunks(data: bytes, size: int) -> list[bytes]` — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `[]`; `size >= len(data)` ⇒ `[data]`; còn lại chia `data` thành các khối liên tiếp dài `size`, khối cuối có thể ngắn hơn (đúng `slice::chunks`); vượt `MAX_LIST_ELEMS` (10^7) ⇒ trap tài nguyên.
- `bytes.windows(data: bytes, size: int) -> list[bytes]` — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `size > len(data)` (kể cả `data` rỗng) ⇒ `[]`; còn lại trả mọi dãy con dài `size` trượt từng byte (chồng nhau, đúng `slice::windows`), thứ tự trái→phải; vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên.
- Không cấp phát thừa ngoài các phần kết quả, không trần mới ngoài `MAX_LIST_ELEMS`; `data` byte thô kể cả `0x00`/`0x80..=0xFF`.

## 3. Hệ quả

- `API-STD`: `661 → 663` hàm, vẫn **35 module**; `663 = 273 Result + 70 Option + 320 không kênh` (+2 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo; giữ ghim `rusqlite =0.37.0`.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.41-len-0.42.md` cập nhật `663/35`.
- Triển khai module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/chunk_win.rs`; giữ `dispatch/bytes.rs` <1000 dòng (đang 999, nén chú thích khi thêm nhánh).
- Test: unit `bytes/tests/st1559.rs` (size 0/âm trap, rỗng, size=1, size=len, size>len, chia không dư/dư, windows chồng nhau/không khớp size, nhị phân `0x00`/`0xFF`), E2E `stdlib_it::bytes` parity interp≡VM + trap `VS0501`, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 663.
