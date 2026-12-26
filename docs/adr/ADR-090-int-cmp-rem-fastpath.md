<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-090 — Đường nhanh so sánh `int op int` và `%` không âm trong `HExpr::Bin` (`v0.59.0`)

- **Trạng thái:** chấp nhận (`VD-1142`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/eval.rs`, `ST-1610`..`ST-1612`

## 1. Bối cảnh

`HExpr::Bin` đã có đường nhanh `int + - *`; các phép so sánh `== != < <= > >=` và `%` giữa hai `int` vẫn rơi về `builtin::bin` mỗi vòng `while i < N` / `i % k`. Đây là điều kiện/arithmetic nóng trong opt-bench, mapbench và các vòng lặp interpreter.

## 2. Quyết định

- Trong `HExpr::Bin` khi cả hai vế là `Value::Int`:
  - trả `Value::Bool` trực tiếp cho `Eq`/`Ne`/`Lt`/`Le`/`Gt`/`Ge` (cùng ngữ nghĩa `cmp_value`);
  - `Rem` với số bị chia `>= 0` và số chia `> 0` dùng `checked_rem` (khớp `rem_euclid` vì dư cùng dấu số chia); số âm/0 rơi về `builtin::bin` giữ nguyên trap `VS0502`.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `116 → 116 ms` (**0,00%**); `showbench46` `461 → 460 ms` (**−0,22%**); `opt-bench` `25 → 24 ms` (**−4,00%**); `mapbench` `25 → 23 ms` (**−8,00%**). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.59.0/ab-intcmp-rem.log`.

## 4. Hệ quả

- Bỏ lời gọi `builtin::bin` cho so sánh/`%` int nóng; opt-bench −4,00%, mapbench −8,00%; semantics/trap giữ nguyên. Tài liệu: `docs/vi/nang-cap-0.58-len-0.59.md` (ST-1611).
