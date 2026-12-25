<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-071 — `bytes.is_empty`, `bytes.repeat`, `bytes.reverse` (v0.40.0)

- **Trạng thái:** chấp nhận (`VD-1104`, 2026-12-26, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes`, `std/str.is_empty`/`repeat`/`reverse`, `ST-1553`..`ST-1555`

## 1. Bối cảnh

`std/str` đã có `is_empty`, `repeat`, `reverse`; `std/bytes` chưa có ba thao tác cơ bản này. Người dùng `bytes` phải làm thủ công `bytes.len(b) == 0`, lặp `bytes.concat` hoặc `bytes.list`/`bytes.from_list` để đảo. Cần ba hàm trực tiếp trên `bytes`, nhị phân thật, cùng ngữ nghĩa tiện lợi của `str` nhưng theo byte (không grapheme/Unicode).

## 2. Quyết định

Thêm **3 hàm** vào `std/bytes` (append cuối registry, giữ index cũ; additive, không `vis migrate`):

- `bytes.is_empty(data: bytes) -> bool` — `true` ⇔ `data` rỗng (độ dài 0); không trap, không kênh lỗi.
- `bytes.repeat(data: bytes, n: int) -> bytes` — nối `n` bản sao `data` (đơn vị byte; `data` rỗng ⇒ `b""` với mọi `n >= 0`, kể cả `n` rất lớn, không treo); `n < 0` ⇒ trap `VS0501` nêu tên hàm; tổng byte vượt `MAX_BYTES` (10^7) ⇒ trap tài nguyên "kết quả quá lớn" (tính bằng `u128` trước khi cấp phát); cùng quy ước `str.repeat`.
- `bytes.reverse(data: bytes) -> bytes` — đảo thứ tự byte (`b"abc"` ⇒ `b"cba"`; `b""` ⇒ `b""`; byte `0x00`/`0x80..=0xFF` giữ nguyên giá trị); nhị phân thật, không kênh lỗi, không trần mới.

## 3. Hệ quả

- `API-STD`: `654 → 657` hàm, vẫn **35 module**; `657 = 273 Result + 68 Option + 316 không kênh` (+3 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo; giữ ghim `rusqlite =0.37.0`.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.39-len-0.40.md` cập nhật `657/35`.
- Triển khai trong module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/ops.rs`; giữ `dispatch/bytes.rs` <1000 dòng (đang 995).
- Test: unit `bytes/tests/st1553.rs` (rỗng, lặp 0/1/nhiều, `n < 0` không panic/không treo, `data` rỗng với `n` lớn, vượt `MAX_BYTES` trap, đảo thường/nhị phân/đối xứng `reverse(reverse)=gốc`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 657.
