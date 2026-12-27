<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-111 — Đường nhanh `str.byte_len`/`char_count`/`reverse` không đối số trong interpreter (`v0.80.0`)

- **Trạng thái:** chấp nhận (`VD-1184`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `crates/vis-interp/src/interp/goi_ham_tests.rs`, `ST-1673`..`ST-1675`

## 1. Bối cảnh

`str.byte_len`/`str.char_count`/`str.reverse` không nằm trong bảng phương thức lõi nên `s.byte_len()`, `s.char_count()`, `s.reverse()` đi R5c: `builtin::method` `format!("str.<tên>")` rồi `call` `format!("std/str.<tên>")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi, kể cả hai phép không cấp phát. Đo 150.000 vòng × 3 lời gọi: 130 ms.

## 2. Quyết định

- Thêm helper `str_meta_nhanh(&self, recv, name)` trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`) cho zero-arg `byte_len`/`char_count`/`reverse`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → `Value::Int(s.len() as i64)`, `Value::Int(s.chars().count() as i64)`, `Value::Str(s.chars().rev().collect())` — đúng semantics stdlib (`len` byte UTF-8, số scalar Unicode, đảo scalar; rỗng ⇒ `0`/`0`/`""`). Receiver/args/named khác rơi đường cũ. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strmeta` (150.000 vòng × `byte_len` + `char_count` + `reverse`, stdout `2400000`): `130 → 43 ms` (**−66,92%**, 87 ms); `strupplow`: +2,00% (1 ms); `strtrims`: +2,08% (1 ms); `strpreds`: −2,13% (1 ms); `strascii`/`strstarts`/`strends`/`strcontains`: 0,00%; `listbench47`: −1,80% (2 ms); `showbench46`: −1,57% (6 ms layout); `pushbench`: 0,00%; `setaddbench`: −2,44% (1 ms); `mapinsbench`: −1,39% (1 ms); `opt-bench`/`mapbench`: 0,00%. stdout khớp mọi lượt; log `ab-meta.log`.

## 4. Hệ quả

- Ba phương thức bỏ hai `format!` R5c + `Vec` args + dispatch; `byte_len`/`char_count` không cấp phát; test mới `st1673_str_meta_nhanh` kiểm UTF-8/Unicode emoji/rỗng; `vis-interp --lib` 26/26 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.79-meta-0.80.md` (ST-1674).
