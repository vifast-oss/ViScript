<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-108 — Đường nhanh họ vị từ `str` không đối số trong interpreter (`v0.77.0`)

- **Trạng thái:** chấp nhận (`VD-1178`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1664`..`ST-1666`

## 1. Bối cảnh

Sáu vị từ `str` không đối số (`is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`, `is_alphabetic`, `is_blank`) là std sugar R5c: mỗi lời gọi `s.is_ascii_digit()` đi `builtin::method` `format!("str.is_ascii_digit")` rồi `call` `format!("std/str.is_ascii_digit")` — hai `format!` + `Vec` args + dispatch. `is_ascii` đã có đường nhanh từ `v0.76.0` (`ADR-107`); gộp chung một helper nhỏ cho cả họ vị từ để tiết kiệm mã trong `eval_call` và tránh phình đường nóng `.len()`.

## 2. Quyết định

- Mở rộng `str_pred_nhanh(&self, recv, name)` trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`) phục vụ cả 7 vị từ không đối số: `is_ascii` (`s.is_ascii()`), `is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace` (`!s.is_empty() && s.chars().all(char::is_ascii_*)`), `is_alphabetic` (`!s.is_empty() && s.chars().all(char::is_alphabetic)`), `is_blank` (`s.chars().all(char::is_whitespace)` — rỗng ⇒ true). Receiver khác `Str`/args/named khác rơi đường cũ, giữ nguyên trap. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strpreds` (60.000 vòng × 6 vị từ, stdout `360000`): `121 → 43 ms` (**−64,46%**); `strascii`: `45 → 45 ms` (0,00%); `strstarts`: `56 → 56 ms` (0,00%); `strends`: `57 → 57 ms` (0,00%); `strcontains`: `94 → 99 ms` (+5,32%, bimodal; rerun 21 cặp `91 → 92 ms` +1,10% 1 ms, rerun3 `91 → 91 ms` 0,00%); `listbench47`: `107 → 107 ms` (0,00%); `showbench46`: `363 → 367 ms` (+1,10%, 4 ms layout — báo cáo thật; rerun `+0,55%` 2 ms); `pushbench`: `76 → 75 ms` (−1,32%, 1 ms); `setaddbench`: `38 → 38 ms` (0,00%); `mapinsbench`: `68 → 67 ms` (−1,47%, 1 ms); `opt-bench`: `23 → 23 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `ab-strpred.log` + `ab-strpred-rerun*.log`.

## 4. Hệ quả

- Sáu vị từ bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1664_str_pred_nhanh` kiểm rỗng/ASCII/Unicode/NBSP/VT; `vis-interp --lib` 23/23 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.76-pred-0.77.md` (ST-1665).
