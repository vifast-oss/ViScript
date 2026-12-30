<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-122 — `std/decimal`: số thập phân chính xác dạng bản ghi (`v0.91.0`)

- **Trạng thái:** chấp nhận (`VD-1207`, 2026-12-30, Agent 0/2 theo `VD-1056`; `ST-1706`)
- **Liên quan:** `crates/vis-runtime/src/stdlib/dispatch/decimal.rs`, `crates/vis-hir/src/stdlib/{registry,ty}.rs`, `crates/vis-types/src/lower/builtins.rs`, `crates/vis-types/src/lower/co_so.rs`, `crates/vis-types/src/tyck/hop/resolve.rs`, `crates/vis-cli/tests/stdlib_it/st1706_tinh_nang_v091.rs`

## 1. Bối cảnh

Người dùng thực tế cần tính tiền tệ/kế toán chính xác; `float` IEEE-754 gây sai số nhị phân (`0.1 + 0.2 != 0.3`), còn `int` tự quản scale dễ sai. Trước `v0.91.0`, `Decimal` là non-goal nhiều bản.

## 2. Quyết định

- Thêm module thứ 36 `std/decimal` với 16 hàm: `parse`, `from_int`, `from_parts`, `to_str`, `to_float`, `add`, `sub`, `mul`, `div`, `round`, `neg`, `abs`, `cmp`, `is_zero`, `scale`, `mantissa`.
- Biểu diễn bằng bản ghi dựng sẵn `Decimal { mantissa: int, scale: int }` (`RecId(4)`), giá trị `mantissa / 10^scale`, `scale ∈ 0..=18`, chuẩn hoá bỏ số 0 thừa (`0` luôn `(0, 0)`). Mọi hàm chuẩn hoá lại đầu vào bản ghi dựng tay.
- Làm tròn **nửa ra xa 0** (`round_div`); tràn `i64`, scale ngoài `0..=18`, chuỗi sai, chia 0 ⇒ `Err(Error)` dữ liệu (không trap/panic). `decimal.cmp` trả `-1/0/1`, `decimal.to_float` xấp xỉ `f64`.
- Không đổi `Value` (32B), `API-CODES`, `VBC1`, ABI, lock; 0 `unsafe`, 0 dependency mới; `JSON`/literal/operator là non-goal (bản ghi thường).

## 3. Hệ quả

- `API-STD` 665→685 (16 hàm decimal + 4 HTTP khác ở ADR-123/124), module 35→36; mô hình lỗi `685 = 286 Result + 70 Option + 329 không kênh`.
- Test `st1706_decimal_parity` kiểm 16 hàm + lỗi dữ liệu + parity interp ≡ VM; unit test trong `decimal.rs`. Tài liệu 5 ngữ/reference 5 ngữ 685/36 + upgrade guide `docs/vi/nang-cap-0.90-tinh-nang-0.91.md`.
