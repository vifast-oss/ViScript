<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-106 — Đường nhanh `str.starts_with`/`str.ends_with` một đối số trong interpreter (`v0.75.0`)

- **Trạng thái:** chấp nhận (`VD-1174`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1658`..`ST-1660`

## 1. Bối cảnh

`s.starts_with(p)`/`s.ends_with(p)` không phải phương thức lõi (`tra_id` trả `None`), nên interpreter đi R5c: `builtin::method` `format!("str.starts_with")` rồi `call` `format!("std/{ngan}")` — **hai cấp phát `String`** + `Vec` args + dispatch mỗi lời gọi, dù thao tác lõi chỉ là `starts_with`/`ends_with` trả `Bool`. Đo 300.000 lời gọi: 109–110 ms.

## 2. Quyết định

- Mở rộng helper `#[inline(never)] str_contains_nhanh` trong `crates/vis-interp/src/interp/goi_ham.rs` nhận thêm `name` (`contains`/`starts_with`/`ends_with`): trong `eval_call`, receiver `Value::Str(_)`, `args.len() == 1`, `named.is_empty()`: eval `arg` đúng một lần; nếu `Value::Str(sub)` trả `Value::Bool` theo `contains`/`starts_with`/`ends_with`; sai kiểu rơi `crate::builtin::method(self, recv, name, vec![sub], span)` giữ nguyên thông điệp trap; arity/named/receiver khác đi đường cũ. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strstarts` (300.000 lần `if s.starts_with("abc")`, stdout `300000`): `112 → 56 ms` (**−50,00%**); `strends` (300.000 lần `if s.ends_with("def")`, stdout `300000`): `110 → 54 ms` (**−50,91%**); `strcontains`: `93 → 93 ms` (0,00%); `listbench47`: `107 → 107 ms` (0,00%); `showbench46`: `355 → 360 ms` (+1,41%, 5 ms — layout, báo cáo thật); `pushbench`: `75 → 76 ms` (+1,33%, 1 ms); `setaddbench`: `38 → 38 ms` (0,00%); `mapinsbench`: `66 → 66 ms` (0,00%); `opt-bench`: `24 → 24 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.75.0/ab-strstarts.log`.

## 4. Hệ quả

- `str.starts_with`/`ends_with` bỏ hai `format!` R5c + `Vec` args + dispatch, giữ nguyên trap khi đối số sai kiểu; test mới `st1658_str_starts_ends_nhanh` kiểm true/false + Unicode + chuỗi rỗng + prefix/suffix dài hơn; `vis-interp --lib` 21/21 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.74-prefix-0.75.md` (ST-1659).
