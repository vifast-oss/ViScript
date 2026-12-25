<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-062 — `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` (v0.31.0)

- **Trạng thái:** chấp nhận (`VD-1086`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-061` `splitn`/`replace_n`, `ADR-060` `trim_ascii*`), Rust `[u8]::eq_ignore_ascii_case`, nguyên tắc ASCII-only (`u8::is_ascii_whitespace`), `ST-1526`..`ST-1528`

## 1. Bối cảnh

`std/str` có so sánh/chuẩn hoá hoa-thường nhưng `std/bytes` (dữ liệu nhị phân thô: header HTTP, hex, token ASCII) chưa có phép so sánh không phân biệt hoa-thường theo ASCII hay chuyển hoa/thường ASCII. Các thao tác này chỉ tác động chữ cái ASCII `A-Z`/`a-z`, giữ nguyên mọi byte khác (kể cả `0x00`, `0x80..=0xFF`), tuyến tính, không kênh lỗi — đúng ngữ nghĩa Rust `[u8]::eq_ignore_ascii_case` và chuyển ASCII của `u8`.

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.eq_ignore_ascii_case(a: bytes, b: bytes) -> bool` — `true` khi và chỉ khi `a.len() == b.len()` và mọi cặp byte khớp sau khi hạ ASCII `A-Z` (`0x41..=0x5A`) về `a-z` (`0x61..=0x7A`); byte không phải chữ cái ASCII phải giống hệt (kể cả `0x40` `@`, `0x5B` `[`, `0x7F`, `0x80..=0xFF`); `b""` với `b""` ⇒ `true`, khác độ dài ⇒ `false`.
- `bytes.to_ascii_lowercase(data: bytes) -> bytes` — bản sao `data` với mọi byte `0x41..=0x5A` đổi thành `+0x20` (`a-z`); mọi byte khác giữ nguyên; kết quả cùng độ dài (`<= MAX_BYTES`), không cần trần mới.
- `bytes.to_ascii_uppercase(data: bytes) -> bytes` — bản sao `data` với mọi byte `0x61..=0x7A` đổi thành `-0x20` (`A-Z`); mọi byte khác giữ nguyên; kết quả cùng độ dài.

Cả ba tuyến tính, nhị phân thật, không kênh lỗi, không thêm dependency Cargo.

## 3. Hệ quả

- `API-STD`: `632 → 635` hàm, vẫn **35 module**; `635 = 273 Result + 67 Option + 295 không kênh` (+3 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.30-len-0.31.md` cập nhật `635/35`.
- Test: unit `dispatch::bytes` (A-Z/a-z, byte biên `@`/`[`/`0x00`/`0x7F`/`0x80`/`0xFF`, rỗng, khác độ dài), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 635.
