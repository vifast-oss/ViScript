<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-084 — Đường nhanh gán biến `var` đơn + `#[inline]` `dat`/`chi_so` (`v0.53.0`)

- **Trạng thái:** chấp nhận (`VD-1130`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/stmt.rs`, `crates/vis-interp/src/gan.rs`, `crates/vis-runtime/src/value_ops.rs`, `ST-1592`..`ST-1594`

## 1. Bối cảnh

Mỗi câu lệnh `x = expr` với biến `var` đơn đi qua `lvalue_get` (clone giá trị cũ) rồi `lvalue_set` (tra `mutable` + chèn) và tra `sym_ty` nhiều lần; các lời gọi `gan_chi_so`/`doc_chi_so` sang `vis_runtime::value_ops::{dat,chi_so}` không được inline (cross-crate, LTO tắt mặc định).

## 2. Quyết định

- Trong `HStmt::Assign` (`stmt.rs`), sau nhánh `Set` xử lý field/index/with, thêm đường nhanh cho `target = Var(id)`, `op = Set`, `sym_ty[id]` không phải `Opt`, RHS không phải `Call`: kiểm tồn tại ô env → eval RHS → charge `Assign` → `kiem_ghi_duoc` → chèn ô env → `ghi_ngoai`; giữ nguyên thứ tự trap/charge và fallback mọi trường hợp khác.
- Thêm `#[inline]` cho `gan_chi_so`/`doc_chi_so` (`gan.rs`) và `dat`/`chi_so` (`value_ops.rs`); không đổi logic.
- 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 9 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `141 → 133 ms` (**−5,67%**); `opt-bench` (stdout `38995450`): `31 → 30 ms` (**−3,23%**); `showbench46` `543 → 525 ms` (−3,31%, biến động lớn — không tuyên bố); `mapbench` `28 → 28 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.53.0/ab-assignvar-inline.log`.

## 4. Hệ quả

- Giảm chi phí gán lại biến đơn và lời gọi value-ops trên đường nóng; hành vi/trap giữ nguyên. Tài liệu: upgrade guide `docs/vi/nang-cap-0.52-len-0.53.md` (ST-1593).
