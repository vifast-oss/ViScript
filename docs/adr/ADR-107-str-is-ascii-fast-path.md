<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-107 — Đường nhanh `str.is_ascii()` không đối số trong interpreter (`v0.76.0`)

- **Trạng thái:** chấp nhận (`VD-1176`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1661`..`ST-1663`

## 1. Bối cảnh

`is_ascii()` không nằm trong bảng method lõi của `str`, nên `s.is_ascii()` đi R5c: `builtin::method` `format!("str.is_ascii")` rồi `call` `format!("std/{ngan}")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi cho một phép `s.is_ascii()`. Đo 300.000 lời gọi: 97 ms.

## 2. Quyết định

- Thêm nhánh nhanh trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`): receiver `Value::Str(_)`, `name == "is_ascii"`, `args.is_empty()`, `named.is_empty()` → trả ngay `Value::Bool(s.is_ascii())` (giữ ngữ nghĩa rỗng ⇒ `true`); sai arity/named/receiver khác rơi đường cũ. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strascii` (300.000 lần `if s.is_ascii()`, stdout `300000`): `97 → 45 ms` (**−53,61%**); `strstarts`: `54 → 54 ms` (0,00%); `strends`: `54 → 54 ms` (0,00%); `strcontains`: `92 → 91 ms` (−1,09%, 1 ms); `listbench47`: `110 → 111 ms` (+0,91%, 1 ms); `showbench46`: `363 → 368 ms` (+1,38%, 5 ms — layout, báo cáo thật); `pushbench`: `76 → 76 ms` (0,00%); `setaddbench`: `38 → 37 ms` (−2,63%, 1 ms); `mapinsbench`: `71 → 71 ms` (0,00%); `opt-bench`: `25 → 25 ms` (0,00%); `mapbench`: `21 → 21 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.76.0/ab-isascii.log`.

## 4. Hệ quả

- `s.is_ascii()` bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1661_str_is_ascii_nhanh` kiểm ASCII/non-ASCII/rỗng; `vis-interp --lib` 22/22 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.75-isascii-0.76.md` (ST-1662).
