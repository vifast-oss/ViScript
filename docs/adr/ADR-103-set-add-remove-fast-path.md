<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-103 — Đường nhanh `set.add(v)`/`set.remove(v)` một đối số trong interpreter (`v0.72.0`)

- **Trạng thái:** chấp nhận (`VD-1168`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1649`..`ST-1651`

## 1. Bối cảnh

Interpreter vẫn đi `builtin::method` cho `s.add(v)`/`s.remove(v)`: dựng `Vec` đối số, vào `set_method` rồi `Rc::make_mut` trên `VisSet`; VM đã có fast path `(1, "add"|"remove", Value::Set(_))` sửa trực tiếp kèm tách ô đích. Ở dạng `s = s.add(v)` / `s = s.remove(v)` trong vòng lặp, chi phí `Vec` + dispatch là phần đáng kể ngoài thao tác tập hợp.

## 2. Quyết định

- Thêm helper `#[inline(never)] set_add_remove_nhanh(&mut self, base, recv, name, arg, gan)` trong `crates/vis-interp/src/interp/goi_ham.rs`: trong `eval_call`, receiver `Value::Set(_)`, `args.len() == 1`, `named.is_empty()`, tên thuộc `add|remove`: eval đối số đúng **một lần**, nếu `gan` khớp biến đích (`base` là `HExpr::Var` cùng `id`) thì gọi `self.tach_o(id, &recv)` **sau** eval đối số (đúng thứ tự đường chuẩn), rồi `Rc::make_mut(&mut rc).insert(arg)` / `.remove(&arg)`, trả `Value::Set(rc)`. Trường hợp không gán (`let b = s.add(v)` / lời gọi độc lập) `gan = None`, `Rc::make_mut` tự CoW đúng ngữ nghĩa; sai arity/named/receiver khác rơi `builtin::method` cũ giữ trap. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `setaddbench` (200.000 lần `s = s.add(i)`, stdout `200000`): `41 → 37 ms` (**−9,76%**); `setrmbench` (200.000 cặp `add`+`remove`, stdout `0`): `47 → 39 ms` (**−17,02%**); `pushbench`: `76 → 76 ms` (0,00%); `listbench47`: `111 → 110 ms` (−0,90%, 1 ms); `showbench46`: `357 → 362 ms` (+1,40%, 5 ms — layout, báo cáo thật); `opt-bench`: `23 → 23 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.72.0/ab-setadd.log`.

## 4. Hệ quả

- `s = s.add(v)`/`s = s.remove(v)` bỏ `Vec` đối số + dispatch `builtin::method`, mirror fast path VM, vẫn sửa tại chỗ nhờ `tach_o`; test mới `st1649_set_add_remove_nhanh` kiểm CoW alias, `has`, trả về set mới khi không gán; `vis-interp --lib` 19/19 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.71-set-add-0.72.md` (ST-1650).
