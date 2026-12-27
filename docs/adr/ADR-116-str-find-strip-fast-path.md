<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-116 — Mở rộng đường nhanh `str` một đối số (`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`, `v0.85.0`)

- **Trạng thái:** chấp nhận (`VD-1194`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham_str.rs`, `goi_ham.rs`, `goi_ham_tests.rs`, `ST-1688`..`ST-1690`

## 1. Bối cảnh

Sau v0.84, năm phương thức `str` một đối số (`find`, `rfind`, `count`, `strip_prefix`, `strip_suffix`) vẫn đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. Đo 100.000 vòng × 5 lời gọi: 330 ms. `str_contains_nhanh` nằm trong `goi_ham.rs` (993 dòng) cũng cần tách để giữ trần.

## 2. Quyết định

- Tách `str_contains_nhanh` khỏi `goi_ham.rs` sang `crates/vis-interp/src/interp/goi_ham_str.rs` thành `str_nhanh`, mở rộng cho 8 tên: `contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` — eval `arg` đúng một lần; `find`/`rfind` trả vị trí **scalar Unicode** `Option[int]` (needle rỗng ⇒ `Some(0)`/`Some(len_scalar)`), `count` không chồng lấn (rỗng ⇒ `len_scalar+1`), `strip_prefix`/`strip_suffix` trả `Option[str]` (affix rỗng ⇒ nguyên chuỗi); sai kiểu rơi `builtin::method` giữ trap.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strlookup` (100.000 vòng × 5 lời gọi, stdout `2300000`): `330 → 216 ms` (**−34,55%**, 114 ms); `listmap` −1,62% (3 ms), `bytesidx` −0,86% (1 ms), `bytesops` 0,00%, `strparse` 0,00%, `strmeta` −4,17% (2 ms), `strupplow` −1,96% (1 ms), `strtrims` −2,22% (1 ms), `strpreds`/`strascii` 0,00%, `strstarts` +1,85% (1 ms), `strends` 0,00%, `strcontains` +1,10% (1 ms), `listbench47` −0,93% (1 ms), `showbench46` −1,67% (6 ms layout), `pushbench`/`setaddbench` 0,00%, `mapinsbench` −1,49% (1 ms), `opt-bench` −3,85% (1 ms), `mapbench` 0,00%; stdout khớp mọi lượt; log `ab-str.log`.

## 4. Hệ quả

- Tám phương thức bỏ R5c `format!` + `Vec` args + dispatch; `goi_ham_str.rs` 55 dòng, `goi_ham.rs` 993 dòng; test mới `st1688_str_find_nhanh`; `vis-interp --lib` 31/31 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.84-str-0.85.md` (ST-1689).
