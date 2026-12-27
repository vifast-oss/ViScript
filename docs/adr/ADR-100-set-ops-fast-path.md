<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-100 — Đường nhanh `set.union/intersect/diff` một đối số + gộp helper họ `set` (`v0.69.0`)

- **Trạng thái:** chấp nhận (`VD-1162`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1640`..`ST-1642`

## 1. Bối cảnh

Fast path VM `try_fast_call_method` đã xử lý `set.union`/`set.intersect`/`set.diff` một đối số `Set` bằng lõi `VisSet` (`union_voi`/`loc_giu`), còn interpreter vẫn đi `builtin::method` + dựng `Vec` đối số. Ngoài ra các nhánh riêng cho `set.has` (`v0.68.0`) và `map.get/has` đang làm `eval_call` thêm nhiều điều kiện rẽ nhánh, ảnh hưởng layout các đường nóng khác.

## 2. Quyết định

- Gộp đường nhanh họ `set` một đối số vào helper `#[inline(never)] set_nhanh(&mut self, recv, name, arg)` trong `crates/vis-interp/src/interp/goi_ham.rs`: trong `eval_call`, sau eval receiver, nếu receiver `Value::Set`, `args.len() == 1`, `named.is_empty()` và `name` thuộc `has|union|intersect|diff`: eval đối số đúng một lần; `has` trả `Bool(s.contains(&k))`; `union/intersect/diff` yêu cầu đối số là `Value::Set(other)` và trả `Value::Set(Rc::new(...))` qua `union_voi`/`loc_giu(other, true/false)` — y hệt VM. Đối số không phải `Set` (với 3 phép tập hợp) hoặc trường hợp khác trả `None` để rơi `builtin::method` cũ giữ nguyên trap/thông điệp. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `setopsbench` (50.000 vòng `set.union/intersect/diff`, stdout `500000`): `34 → 32 ms` (**−5,88%**); `listbench47`: `116 → 115 ms` (−0,86%, 1 ms); `showbench46`: `355 → 358 ms` (+0,85%, 3 ms — nhiễu/layout, báo cáo thật); `opt-bench`: `24 → 23 ms` (−4,17%, 1 ms, ngoài phạm vi nên chỉ nhiễu phân giải — báo cáo thật); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.69.0/ab-setops2.log`.

## 4. Hệ quả

- Interpreter bỏ `Vec` đối số + dispatch `builtin::method` cho 4 phương thức họ `set` một đối số, đạt parity VM; gộp một helper giảm nhánh/mã trong `eval_call` so với hai nhánh rời trước đây; test mới `st1640_set_ops_nhanh` + test `st1637_set_has_nhanh` giữ nguyên. Tài liệu: `docs/vi/nang-cap-0.68-set-0.69.md` (ST-1641).
