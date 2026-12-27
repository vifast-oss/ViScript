<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-113 — Đường nhanh vị từ `bytes` một đối số trong interpreter (`v0.82.0`)

- **Trạng thái:** chấp nhận (`VD-1188`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `crates/vis-interp/src/interp/goi_ham_bytes.rs`, `crates/vis-interp/src/interp/goi_ham_tests.rs`, `ST-1679`..`ST-1681`

## 1. Bối cảnh

Sáu vị từ `bytes` một đối số (`starts_with`, `ends_with`, `contains`, `starts_with_ignore_ascii_case`, `ends_with_ignore_ascii_case`, `contains_ignore_ascii_case`) không nằm trong bảng phương thức lõi nên `b.starts_with(p)` đi R5c: `builtin::method` `format!("bytes.starts_with")` rồi `call` `format!("std/bytes.starts_with")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi. Đo 100.000 vòng × 6 lời gọi: 194 ms.

## 2. Quyết định

- Thêm helper `bytes_contains_nhanh(&mut self, recv, name, arg, span)` trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs` gọi, thân tách sang `goi_ham_bytes.rs` giữ trần 1.000 dòng/tệp): eval `sub` đúng một lần; receiver `Value::Bytes(_)`, arg `Value::Bytes(_)` → `starts_with`/`ends_with` slice, `contains` với needle rỗng ⇒ `true` (tránh `windows(0)`), ba biến thể ignore-ASCII-case dùng `eq_ignore_ascii_case`; arg/receiver khác rơi `builtin::method` với giá trị đã eval giữ nguyên trap. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `bytesops` (100.000 vòng × 6 vị từ, stdout `600000`): `194 → 75 ms` (**−61,34%**, 119 ms); `strparse` +0,68% (1 ms); `strmeta` +2,27% (1 ms); `strupplow` +1,92% (1 ms); `strtrims` −2,13% (1 ms); `strpreds`/`strascii`/`strstarts`/`strcontains`/`pushbench`/`setaddbench`/`mapbench` 0,00%; `strends` +5,36% (3 ms); `listbench47` −0,93% (1 ms); `showbench46` +1,08% (4 ms layout); `mapinsbench` +1,43% (1 ms); `opt-bench` +4,00% (1 ms). stdout khớp mọi lượt; log `ab-bytes.log`.

## 4. Hệ quả

- Sáu vị từ bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1679_bytes_pred_nhanh` kiểm khớp/không khớp, needle rỗng, ignore-case; `vis-interp --lib` 28/28 PASS, clippy `-D warnings` PASS; `goi_ham.rs` 975 dòng, `goi_ham_bytes.rs` 44 dòng. Tài liệu: `docs/vi/nang-cap-0.81-bytes-0.82.md` (ST-1680).
