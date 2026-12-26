<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-083 — Đường nhanh `int op int` cho `+`/`-`/`*` trong evaluator interpreter (`v0.52.0`)

- **Trạng thái:** chấp nhận (`VD-1128`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/eval.rs`, `ST-1589`..`ST-1591`

## 1. Bối cảnh

Mỗi phép `+`/`-`/`*` trong interpreter đi qua `vis_runtime::builtin::bin` → `arith`, nơi trước khi tới nhánh int phải lần lượt kiểm nâng `int ↔ float`, percent, size/duration/percent. Hồ sơ và A/B cho thấy vòng số học cơ bản (vòng lặp `listbench`, `opt-bench`) chịu chi phí này.

## 2. Quyết định

- Trong nhánh `_` của `HExpr::Bin` (`crates/vis-interp/src/interp/eval.rs`), sau khi eval hai toán hạng, nếu cả hai là `Value::Int(a)`/`Value::Int(b)` và `op` là `Add`/`Sub`/`Mul` thì trả `Value::Int` qua `checked_add`/`checked_sub`/`checked_mul`; tràn số hoặc mọi kiểu/op khác rơi nguyên về `crate::builtin::bin(*op, l, r, *span)` để giữ nguyên mã/thông điệp trap.
- 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 5 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `150 → 139 ms` (**−7,33%**); `opt-bench` (stdout `38995450`): `31 → 30 ms` (**−3,23%**); `showbench46` `543 → 538 ms` (−0,92%, không tuyên bố); `mapbench` `27 → 27 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.52.0/ab-intbin.log`.

## 4. Hệ quả

- Giảm chi phí gọi `arith` và kiểm nhánh percent/size cho số học int cơ bản ở interpreter; trap tràn giữ nguyên. Tài liệu: upgrade guide `docs/vi/nang-cap-0.51-len-0.52.md` (ST-1590).
