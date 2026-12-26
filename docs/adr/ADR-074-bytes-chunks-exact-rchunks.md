<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-074 — `bytes.chunks_exact`, `bytes.rchunks` (v0.43.0)

- **Trạng thái:** chấp nhận (`VD-1110`, 2026-12-26, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes`, `slice::chunks_exact`/`slice::rchunks` của Rust, `ST-1562`..`ST-1564`

## 1. Bối cảnh

`v0.42.0` thêm `bytes.chunks`/`bytes.windows` (ADR-073). Người dùng vẫn thiếu chia khối chính xác bỏ phần dư (`chunks_exact`) và chia khối từ phải sang trái (`rchunks`) như slice Rust.

## 2. Quyết định

Thêm **2 hàm** vào `std/bytes` (append cuối registry; additive, không `vis migrate`), đơn vị byte, nhị phân thật, không kênh lỗi:

- `bytes.chunks_exact(data: bytes, size: int) -> list[bytes]` — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `[]`; `size > len(data)` ⇒ `[]`; còn lại trả `floor(len/size)` khối liên tiếp dài đúng `size`, bỏ phần dư cuối (đúng `slice::chunks_exact`); vượt `MAX_LIST_ELEMS` (10^7) ⇒ trap tài nguyên.
- `bytes.rchunks(data: bytes, size: int) -> list[bytes]` — `size <= 0` ⇒ trap `VS0501` nêu tên hàm; `data` rỗng ⇒ `[]`; `size >= len(data)` ⇒ `[data]`; còn lại chia từ phải sang trái thành các khối dài `size`, khối đầu tiên (bên trái) có thể ngắn hơn (đúng `slice::rchunks`, ví dụ `b"abcde"`, 2 ⇒ `[b"de", b"bc", b"a"]`); vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên.
- Không cấp phát thừa ngoài các phần kết quả; giữ `dispatch/bytes.rs` <1000 dòng (nén chú thích khi thêm nhánh).

## 3. Hệ quả

- `API-STD`: `663 → 665` hàm, vẫn **35 module**; `665 = 273 Result + 70 Option + 322 không kênh` (+2 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo; giữ ghim `rusqlite =0.37.0`.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.42-len-0.43.md` cập nhật `665/35`.
- Triển khai trong `crates/vis-runtime/src/stdlib/dispatch/bytes/chunk_win.rs` (mở rộng) + unit `bytes/tests/st1562.rs`, E2E `stdlib_it/bytes/st1562.rs`.
