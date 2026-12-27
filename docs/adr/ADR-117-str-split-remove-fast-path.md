<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-117 — Mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` (`v0.86.0`)

- **Trạng thái:** chấp nhận (`VD-1196`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham_str.rs`, `goi_ham.rs`, `goi_ham_tests.rs`, `ST-1691`..`ST-1693`

## 1. Bối cảnh

Sau v0.85, năm phương thức `str` một đối số (`remove_prefix`, `remove_suffix`, `split_once`, `rsplit_once`, `matches`) vẫn đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. Đo 100.000 vòng × 5 lời gọi: 281 ms.

## 2. Quyết định

- Mở rộng `str_nhanh` (`crates/vis-interp/src/interp/goi_ham_str.rs`, gọi từ `eval_call` `goi_ham.rs`) thêm 5 nhánh: `remove_prefix`/`remove_suffix` (khớp ⇒ phần còn lại, không khớp/rỗng ⇒ nguyên chuỗi, `str`), `split_once`/`rsplit_once` (`Option[list[str]]` đúng 2 phần, không khớp ⇒ None, sep rỗng đúng Rust), `matches` (`list[str]` không chồng lấn, needle rỗng ⇒ len_scalar+1 phần rỗng) — eval `arg` một lần; sai kiểu rơi `builtin::method` giữ trap.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strsplit` (100.000 vòng × 5 lời gọi, stdout `2500000`): `281 → 174 ms` (**−38,08%**, 107 ms); `strlookup` 0,00% (218 ms), `listmap` −1,75% (3 ms), `bytesidx` −0,93% (1 ms), `bytesops` +1,37% (1 ms), `strparse` −2,05% (3 ms), `strmeta` −2,33% (1 ms), `strupplow`/`strtrims`/`strpreds` 0,00%, `strascii` +2,17% (1 ms), `strstarts` 0,00%, `strends` +5,26% (3 ms), `strcontains` 0,00%, `listbench47` −0,93% (1 ms), `showbench46` +0,57% (2 ms layout), `pushbench` +1,28% (1 ms), `setaddbench` 0,00%, `mapinsbench` +1,54% (1 ms), `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt; log `ab-strsplit.log`.

## 4. Hệ quả

- Năm phương thức bỏ R5c `format!` + `Vec` args + dispatch; `goi_ham_str.rs` 63 dòng, `goi_ham.rs` 998 dòng; test mới `st1691_str_split_nhanh`; `vis-interp --lib` 32/32 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.85-split-0.86.md` (ST-1692).
