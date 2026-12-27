<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-094 — Đường nhanh gán ghép `x += rhs` trên biến đơn (`v0.63.0`)

- **Trạng thái:** chấp nhận (`VD-1150`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/stmt.rs`, `ST-1622`..`ST-1624`

## 1. Bối cảnh

`HStmt::Assign` đã có đường nhanh cho `x = x + rhs` (`ST-1595`) và chuỗi `+=` `str` (`ST-1293`), nhưng gán ghép `x += rhs` trên biến `var` đơn kiểu số vẫn rơi xuống đường tổng quát `lvalue_get` → eval RHS → `builtin::bin` → `charge` → `lvalue_set` (kiểm quyền ghi + `env.borrow_mut().insert` + `ghi_ngoai`). Trong `showbench46` và `mapbench`, `tong += ...`/`s += ...`/`j += 1` chạy 100.000–500.000 lần.

## 2. Quyết định

- Trong `HStmt::Assign`, trước nhánh đường dài, thêm đường nhanh khi `op == AssignOp::Add` và `target` là `HExpr::Var { sym: Some(id), .. }`: giữ đúng thứ tự (1) kiểm ô tồn tại (`t0566`), (2) eval RHS (mỗi nút tự charge/`vao_expr` như cũ), (3) cộng `int + int` bằng `checked_add`, tràn hoặc khác kiểu rơi `builtin::bin(BinOp::Add, cu, rv, span)` giữ nguyên trap/ngữ nghĩa, (4) `charge(Assign)`, (5) `kiem_ghi_duoc` (`t0029` cho `let`), (6) ghi ô + `ghi_ngoai`. Bỏ dispatch `lvalue_get`/`lvalue_set`; chuỗi `+=` tiếp tục đi đường tối ưu chuỗi hiện có ở trên nếu khớp hình dạng, còn lại đi qua `builtin::bin` như cũ.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `showbench46` (stdout `29888890`): `416 → 397 ms` (**−4,57%**); `mapbench` (`15737616`): `22 → 19 ms` (**−13,64%**); `opt-bench` (`38995450`): `23 → 23 ms` (0,00%); `listbench47` (`731224000`): `107 → 108 ms` (+0,93%, độ phân giải 1 ms, không dùng `x +=` biến đơn). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.63.0/ab-addassign.log`.

## 4. Hệ quả

- Bỏ hai lần dispatch `lvalue_get`/`lvalue_set` và rút gọn kiểm/ghi ô cho `x += rhs`; `showbench46` −4,57%, `mapbench` −13,64%; test mới `cong_gan_bien_don_dung_ngu_nghia` kiểm int/string/thiếu ô/`let`. Tài liệu: `docs/vi/nang-cap-0.62-len-0.63.md` (ST-1623).
