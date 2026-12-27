<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-102 — Đường nhanh `list.push(v)` một đối số trong interpreter (`v0.71.0`)

- **Trạng thái:** chấp nhận (`VD-1166`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1646`..`ST-1648`

## 1. Bối cảnh

Interpreter vẫn đi `builtin::method` cho `xs.push(v)`: dựng `Vec` đối số, vào `list_method` rồi `Rc::unwrap_or_clone(xs).into_vec()` + `Value::list(out)` dựng `Rc`/`Vec` mới mỗi lần. VM đã có fast path `(1, "push", Value::List(_))` sửa trực tiếp qua `Rc::make_mut`; chênh lệch này rõ ở vòng lặp dựng list (`pushbench` 500.000 lần push).

## 2. Quyết định

- Thêm helper `#[inline(never)] list_push_nhanh(&mut self, base, recv, arg, push_cau_lenh)` trong `crates/vis-interp/src/interp/goi_ham.rs`: trong `eval_call`, nhánh `name == "push"` sau khi tính `push_depth`, nếu `push_depth == 0`, `args.len() == 1`, `named.is_empty()` và receiver `Value::List(_)`: eval đối số đúng một lần, `Rc::make_mut(rc).push(arg)` (CoW đúng ngữ nghĩa), giữ writeback `var` độc lập y hệt (`push_cau_lenh == Some(id)` + `mutable` + `HExpr::Var`), trả `Value::List`; fallback `builtin::method` cũ khi `push_depth > 0` (lift Optional), sai arity/named hoặc receiver khác. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `pushbench` (500.000 lần `xs.push(i)`, stdout `500000`): `94 → 77 ms` (**−18,09%**); `listbench47`: `108 → 106 ms` (−1,85%, 2 ms); `showbench46`: `361 → 358 ms` (−0,83%, 3 ms); `opt-bench`: `24 → 24 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%); `callbench`: `315 → 326 ms` (+3,49%, 11 ms — layout/bimodal, báo cáo thật; rerun 21 cặp `305 → 306 ms` +0,33% trong nhiễu). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.71.0/ab-listpush.log` (+ rerun `ab-listpush-callbench-rerun.log`).

## 4. Hệ quả

- `xs.push(v)` trên list thường bỏ `builtin::method` + `unwrap_or_clone` + dựng `Rc`/`Vec` mới, mirror fast path VM; test mới `st1646_list_push_nhanh` kiểm CoW alias và writeback `var` độc lập/biểu thức; `vis-interp --lib` 18/18 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.70-push-0.71.md` (ST-1647).
