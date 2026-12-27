<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-105 — Đường nhanh `str.contains(sub)` một đối số trong interpreter (`v0.74.0`)

- **Trạng thái:** chấp nhận (`VD-1172`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1655`..`ST-1657`

## 1. Bối cảnh

Interpreter vẫn đi `builtin::method` cho `s.contains(sub)`: dựng `Vec` đối số, tra `tra_id`, rồi vào `str_method` dù thao tác lõi chỉ là `str::contains` trả `Bool`. Trong vòng lặp kiểm tra chuỗi ngắn (500.000 lần), chi phí `Vec` + dispatch chiếm phần đáng kể ngoài phép tìm chuỗi.

## 2. Quyết định

- Thêm helper `#[inline(never)] str_contains_nhanh(&mut self, recv, arg, span)` trong `crates/vis-interp/src/interp/goi_ham.rs`: trong `eval_call`, receiver `Value::Str(_)`, `name == "contains"`, `args.len() == 1`, `named.is_empty()`: eval `arg` đúng một lần, nếu là `Value::Str(sub)` trả `Value::Bool(s.contains(sub.as_str()))`; đối số không phải `str` rơi `crate::builtin::method(self, recv, "contains", vec![sub], span)` với giá trị đã eval để giữ nguyên thông điệp trap; sai arity/named/receiver khác rơi đường cũ. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strcontains` (500.000 lần `if s.contains("cd")`, stdout `500000`): `107 → 92 ms` (**−14,02%**); `strupper`: `59 → 60 ms` (+1,69%, 1 ms); `listbench47`: `109 → 109 ms` (0,00%); `showbench46`: lần đầu `359 → 382 ms` (+6,41% — layout/bimodal, báo cáo thật; rerun 21 cặp `353 → 353 ms` 0,00%, log `ab-contains-show-rerun.log`); `pushbench`: `88 → 88 ms` (0,00%); `setaddbench`: `44 → 44 ms` (0,00%); `setrmbench`: `47 → 47 ms` (0,00%); `mapinsbench`: `86 → 77 ms` (−10,47% — layout, ngoài phạm vi); `opt-bench`: `27 → 28 ms` (+3,70%, 1 ms — nhiễu/layout, báo cáo thật); `mapbench`: `22 → 22 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.74.0/ab-contains.log` (+ rerun `ab-contains-show-rerun.log`).

## 4. Hệ quả

- `s.contains(sub)` trên `str` bỏ `Vec` đối số + `builtin::method`/`tra_id`/`str_method`, giữ nguyên trap khi đối số sai kiểu; test mới `st1655_str_contains_nhanh` kiểm true/false + Unicode + chuỗi rỗng; `vis-interp --lib` 20/20 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.73-contains-0.74.md` (ST-1656).
