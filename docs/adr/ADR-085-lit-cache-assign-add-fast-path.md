<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-085 — Cache literal vô hướng + đường nhanh `x = x + rhs` (`v0.54.0`)

- **Trạng thái:** chấp nhận (`VD-1132`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp.rs`, `crates/vis-interp/src/interp/eval.rs`, `crates/vis-interp/src/interp/stmt.rs`, `ST-1595`..`ST-1597`

## 1. Bối cảnh

`HExpr::Lit` gọi `lit_value` mỗi lần eval ⇒ literal `int`/`float`/`bool`/`char`/size/duration/percent bị giải mã lại mỗi vòng; `x = x + rhs` trên biến `var` đơn đi qua `eval(Bin)` với hai lần tra env/clone ô (`lhs Var` và chèn cuối).

## 2. Quyết định

- `Interp` thêm `lit_cache: FnvMap<usize, Value>` (khoá địa chỉ `HExpr::Lit` ổn định trong HIR); `HExpr::Lit` với `Int/Float/Bool/Char/Size/Duration/Percent` giải mã một lần rồi tái dùng; literal `Str`/`Bytes`/`Path` giữ giải mã mỗi lần để tránh clone sâu.
- Trong fast path `HStmt::Assign` (`Var(id)` `Set` không `Opt`/RHS `Call`), nhận dạng `value = Bin Add(Var(id), rhs)`: giữ đúng thứ tự `vao_expr(Bin)` → `vao_expr(lhs Var)` → nạp ô → eval RHS → cộng `checked_add` (tràn/rơi kiểu về `builtin::bin`) → charge `Assign` → `kiem_ghi_duoc` → chèn → `ghi_ngoai`; bỏ một lần tra env/clone.
- 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `132 → 126 ms` (**−4,55%**); `showbench46` `521 → 515 ms` (−1,15%, biến động lớn — không tuyên bố); `opt-bench`/`mapbench` 0,00%. stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.54.0/ab-lit-add.log`.

## 4. Hệ quả

- Giảm giải mã literal vô hướng lặp lại và chi phí `x = x + rhs` trên đường nóng; hành vi/trap/budget giữ nguyên. Tài liệu: upgrade guide `docs/vi/nang-cap-0.53-len-0.54.md` (ST-1596).
