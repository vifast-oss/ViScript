<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-109 — Đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số trong interpreter (`v0.78.0`)

- **Trạng thái:** chấp nhận (`VD-1180`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `crates/vis-interp/src/interp/goi_ham_tests.rs`, `ST-1667`..`ST-1669`

## 1. Bối cảnh

`str.trim`/`trim_start`/`trim_end` không nằm trong bảng phương thức lõi nên `s.trim()` đi R5c: `builtin::method` `format!("str.trim")` rồi `call` `format!("std/str.trim")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi, kể cả khi chuỗi không có khoảng trắng cần cắt. Đo 100.000 vòng × 3 lời gọi: 107 ms.

## 2. Quyết định

- Thêm helper `str_trim_nhanh(&self, recv, name)` trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`) cho zero-arg `trim`/`trim_start`/`trim_end`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → cắt theo đúng `str::trim`/`trim_start`/`trim_end` của Rust (khoảng trắng Unicode, toàn khoảng trắng ⇒ rỗng); nếu không cắt byte nào (`t.len() == s.len()`) trả lại chính `recv` khỏi cấp phát `String`, còn lại `to_string()`. Receiver/args/named khác rơi đường cũ, giữ nguyên trap. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strtrims` (100.000 vòng × 3 lời gọi trim, stdout `1300000`): `107 → 50 ms` (**−53,27%**; rerun `99 → 47 ms` −52,53%); `strpreds`: `44 → 45 ms` (+2,27%, 1 ms); `strascii`: 0,00%; `strstarts`/`strends`: +1,85% (1 ms); `strcontains`: +1,05% (1 ms); `listbench47`: −1,80% (2 ms); `showbench46`: +1,08% (4 ms layout — báo cáo thật); `pushbench`/`setaddbench`/`opt-bench`/`mapbench`: 0,00%; `mapinsbench`: +1,49% (1 ms). stdout khớp mọi lượt; log `ab-trim.log` + `ab-trim-rerun-*.log`.

## 4. Hệ quả

- `s.trim()`/`trim_start()`/`trim_end()` bỏ hai `format!` R5c + `Vec` args + dispatch; chưa cắt trả nguyên giá trị; test mới `st1667_str_trim_nhanh` kiểm ASCII/Unicode NBSP/toàn khoảng trắng/rỗng/không cắt; `vis-interp --lib` 24/24 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.77-trim-0.78.md` (ST-1668).
