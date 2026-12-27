<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-099 — Đường nhanh `set.has(k)` một đối số (`v0.68.0`)

- **Trạng thái:** chấp nhận (`VD-1160`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1637`..`ST-1639`

## 1. Bối cảnh

Fast path VM `try_fast_call_method` đã xử lý `set.has(k)` một đối số (`m.contains_key`/`s.contains`), còn interpreter vẫn đi `builtin::method` + dựng `Vec` đối số cho mọi `set.has(k)`. Đây là khoảng trống parity còn lại sau `map.get`/`map.has` (`v0.65.0`), `.len()` (`v0.64.0`/`v0.66.0`), `.is_empty()` (`v0.67.0`).

## 2. Quyết định

- Thêm helper `#[inline(never)] set_has_nhanh(&mut self, recv, arg)` trong `crates/vis-interp/src/interp/goi_ham.rs`; trong `eval_call`, sau eval receiver của phương thức không optional, nếu receiver là `Value::Set`, `name == "has"`, `args.len() == 1` và `named.is_empty()`: eval khoá đúng một lần, trả `Value::Bool(st.contains(&k))`. Sai số đối số/có named/kiểu khác rơi về `builtin::method` cũ nguyên vẹn. Helper tách khỏi thân `eval_call` để hạn chế ảnh hưởng layout/đường `.len()`/`.is_empty()`. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `sethasbench` (200.000 vòng `set.has` có/không khoá, stdout `200000`): `51 → 49 ms` (**−3,92%**); `listbench47`: `110 → 110 ms` (0,00%); `showbench46`: `365 → 360 ms` (−1,37%, nhiễu/layout khi thêm nhánh helper); `opt-bench`: `23 → 23 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.68.0/ab-sethas.log`.

## 4. Hệ quả

- Interpreter bỏ `Vec` đối số + dispatch `builtin::method` cho `set.has(k)` một đối số, đạt parity với VM; `sethasbench` −3,92% (mức cải thiện nhỏ, báo cáo trung thực); test mới `st1637_set_has_nhanh`. Tài liệu: `docs/vi/nang-cap-0.67-len-0.68.md` (ST-1638).
