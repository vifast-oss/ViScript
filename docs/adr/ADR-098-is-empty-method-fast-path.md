<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-098 — Đường nhanh `.is_empty()` không đối số (`v0.67.0`)

- **Trạng thái:** chấp nhận (`VD-1158`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1634`..`ST-1636`

## 1. Bối cảnh

Fast path VM `try_fast_call_method` đã xử lý `.is_empty()` không đối số cho `str`/`list`/`map`/`set`, còn interpreter vẫn đi `builtin::method` + dựng `Vec` đối số cho mọi lời gọi `.is_empty()`. Đây là khoảng trống parity hiệu năng giữa hai engine, cùng họ với `.len()` (`v0.64.0`, `v0.66.0`) và `map.get/has` (`v0.65.0`).

## 2. Quyết định

- Thêm helper `#[inline(never)] is_empty_nhanh(&self, recv: &Value) -> Option<bool>` trong `crates/vis-interp/src/interp/goi_ham.rs`; trong `eval_call`, sau eval receiver của phương thức không optional, nếu `name == "is_empty"` và `args.is_empty() && named.is_empty()`: trả trực tiếp `Value::Bool` cho `str`/`list`/`map`/`set` (`is_empty()`); kiểu khác hoặc có đối số rơi về `builtin::method` cũ nguyên vẹn. Helper tách khỏi thân `eval_call` để hạn chế ảnh hưởng layout/đường `.len()`. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `isemptybench` (200.000 vòng `.is_empty()` trên list/str/map/set, stdout `0`): `61 → 45 ms` (**−26,23%**); `listbench47`: `106 → 107 ms` (+0,94%, 1 ms); `showbench46`: `359 → 361 ms` (+0,56%, 2 ms — báo cáo thật); `opt-bench`: `23 → 23 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.67.0/ab-isempty.log`.

## 4. Hệ quả

- Interpreter bỏ `Vec` đối số + dispatch `builtin::method` cho `.is_empty()` không đối số trên 4 loại giá trị dựng sẵn, đạt parity với VM; `isemptybench` −26,23%; test mới `st1634_is_empty_nhanh` kiểm rỗng/không rỗng. Tài liệu: `docs/vi/nang-cap-0.66-len-0.67.md` (ST-1635).
