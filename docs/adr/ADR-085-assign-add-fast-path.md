<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-085 — Đường nhanh `x = x + rhs` trong `HStmt::Assign` (`v0.54.0`)

- **Trạng thái:** chấp nhận (`VD-1132`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/stmt.rs`, `ST-1595`..`ST-1597`

## 1. Bối cảnh

`x = x + rhs` trên biến `var` đơn đi qua fast path `HStmt::Assign` nhưng vẫn gọi `eval(Bin)` với hai lần tra env/clone ô (`lhs Var` và chèn cuối). Một phương án cache literal vô hướng theo địa chỉ HIR đã thử trong `ST-1595` nhưng bị loại vì `HExpr` tạm/tái dùng địa chỉ gây trả giá trị cũ (lệch `diag_cmp` 2 ca).

## 2. Quyết định

- Trong fast path `HStmt::Assign` (`stmt.rs`), nhận dạng `value = Bin Add(Var(id), rhs)` cho `Var(id)` `Set` không `Opt`/RHS `Call`: giữ đúng thứ tự `vao_expr(Bin)` → `vao_expr(lhs Var)` → nạp ô env → eval RHS → cộng `checked_add` (tràn/rơi kiểu về `builtin::bin`) → charge `Assign` → `kiem_ghi_duoc` → chèn → `ghi_ngoai`; bỏ một lần tra env/clone.
- Không dùng cache theo địa chỉ `Lit`; literal giữ `lit_value` mỗi lần như cũ.
- 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `134 → 128 ms` (**−4,48%**); `opt-bench` (stdout `38995450`): `29 → 28 ms` (**−3,45%**); `showbench46`/`mapbench` 0,00%. stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.54.0/ab-addonly.log`.

## 4. Hệ quả

- Giảm chi phí `x = x + rhs` trên đường nóng; hành vi/trap/budget giữ nguyên. Tài liệu: upgrade guide `docs/vi/nang-cap-0.53-len-0.54.md` (ST-1596).
