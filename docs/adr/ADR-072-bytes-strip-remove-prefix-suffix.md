<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-072 — `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` (v0.41.0)

- **Trạng thái:** chấp nhận (`VD-1106`, 2026-12-26, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes`, `std/str.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`, `ST-1556`..`ST-1558`

## 1. Bối cảnh

`std/str` đã có cặp `remove_prefix`/`remove_suffix` (không lỗi, không khớp trả nguyên chuỗi) và `strip_prefix`/`strip_suffix` (trả `Option[str]`), nhưng `std/bytes` chưa có bốn thao tác này dù đã có `starts_with`/`ends_with`. Người dùng `bytes` phải tự kiểm + `slice`/`from_list`.

## 2. Quyết định

Thêm **4 hàm** vào `std/bytes` (append cuối registry, giữ index cũ; additive, không `vis migrate`), đơn vị byte, nhị phân thật:

- `bytes.remove_prefix(data: bytes, prefix: bytes) -> bytes` — nếu `data` bắt đầu bằng `prefix` (kể cả `prefix` rỗng) trả phần còn lại sau `prefix`; không khớp ⇒ trả **nguyên** `data`; không bao giờ lỗi.
- `bytes.remove_suffix(data: bytes, suffix: bytes) -> bytes` — nếu `data` kết thúc bằng `suffix` (kể cả `suffix` rỗng) trả phần còn lại trước `suffix`; không khớp ⇒ trả **nguyên** `data`; không bao giờ lỗi.
- `bytes.strip_prefix(data: bytes, prefix: bytes) -> bytes?` — khớp ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `prefix` rỗng ⇒ `Some(data)`.
- `bytes.strip_suffix(data: bytes, suffix: bytes) -> bytes?` — khớp ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `suffix` rỗng ⇒ `Some(data)`.

Khớp ngữ nghĩa `str.strip_prefix`/`strip_suffix` và `str.remove_prefix`/`remove_suffix` (`ST-560`/`VD-646`), trên byte thô không UTF-8; không cấp phát thừa ngoài bản sao kết quả, không kênh lỗi, không trần mới.

## 3. Hệ quả

- `API-STD`: `657 → 661` hàm, vẫn **35 module**; `661 = 273 Result + 70 Option + 318 không kênh` (+2 `Option`, +2 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo; giữ ghim `rusqlite =0.37.0`.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.40-len-0.41.md` cập nhật `661/35`.
- Triển khai module mới `crates/vis-runtime/src/stdlib/dispatch/bytes/affix.rs`; giữ `dispatch/bytes.rs` <1000 dòng (đang 997, nén chú thích khi thêm nhánh).
- Test: unit `bytes/tests/st1556.rs` (khớp/không khớp/rỗng/data rỗng/prefix dài hơn/nhiều byte/nhị phân `0x00`/`0xFF`/đối chiếu `remove_*` với `strip_*`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 661.
