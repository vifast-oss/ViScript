<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-110 — Đường nhanh `str.upper`/`str.lower` không đối số trong interpreter (`v0.79.0`)

- **Trạng thái:** chấp nhận (`VD-1182`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `crates/vis-interp/src/interp/goi_ham_tests.rs`, `ST-1670`..`ST-1672`

## 1. Bối cảnh

`str.upper`/`str.lower` không nằm trong bảng phương thức lõi nên `s.upper()`/`s.lower()` đi R5c: `builtin::method` `format!("str.upper")` rồi `call` `format!("std/str.upper")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi, cộng cấp phát `String` kết quả. Đo 150.000 vòng × 2 lời gọi: 56 ms.

## 2. Quyết định

- Thêm helper `str_case_nhanh(&mut self, recv, name, span)` trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`) cho zero-arg `upper`/`lower`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → `s.to_uppercase()`/`s.to_lowercase()` (Unicode, mở rộng `ß` → `SS`); nếu `out.len() > STR_MAX_BYTES` rơi `crate::builtin::method` để giữ nguyên thông điệp trap; receiver/args/named khác rơi đường cũ. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strupplow` (150.000 vòng × `upper` + `lower`, stdout `3300000`): `56 → 50 ms` (**−10,71%**, 6 ms); `strtrims`: −2,13% (1 ms); `strpreds`: 0,00%; `strascii`: 0,00%; `strstarts`: +1,85% (1 ms); `strends`: 0,00%; `strcontains`: −1,05% (1 ms); `listbench47`: 0,00%; `showbench46`: −1,64% (6 ms layout); `pushbench`/`setaddbench`/`mapbench`: 0,00%; `mapinsbench`: +3,03% (2 ms); `opt-bench`: +4,35% (1 ms). stdout khớp mọi lượt; log `ab-upper.log`.

## 4. Hệ quả

- `s.upper()`/`s.lower()` bỏ hai `format!` R5c + `Vec` args + dispatch; kết quả cấp phát `String` như stdlib (không tránh được vì `Value::Str` sở hữu `String`); test mới `st1670_str_case_nhanh` kiểm ASCII/Unicode mở rộng/rỗng; `vis-interp --lib` 25/25 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.78-upper-0.79.md` (ST-1671).
