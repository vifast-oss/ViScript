<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-121 — Mở rộng đường nhanh `bytes` cho so khớp/affix và hoa-thường ASCII (`v0.90.0`)

- **Trạng thái:** chấp nhận (`VD-1204`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham_bytes.rs`, `goi_ham_coll.rs`, `goi_ham.rs`, `goi_ham_tests.rs`, `ST-1703`..`ST-1705`

## 1. Bối cảnh

Sau v0.89, năm phương thức `bytes` một đối số (`eq_ignore_ascii_case`, `strip_prefix`, `strip_suffix`, `remove_prefix`, `remove_suffix`) và hai phương thức không đối số (`to_ascii_lowercase`, `to_ascii_uppercase`) vẫn đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. Đo 100.000 vòng × 7 lời gọi: 293 ms.

## 2. Quyết định

- Mở rộng `bytes_contains_nhanh` (`goi_ham_bytes.rs`, gọi từ `eval_call`) thêm `eq_ignore_ascii_case` (cùng độ dài, `eq_ignore_ascii_case`), `strip_prefix`/`strip_suffix` (`Option[bytes]`, rỗng ⇒ `Some(dữ nguyên)`), `remove_prefix`/`remove_suffix` (`bytes`, không khớp/rỗng ⇒ nguyên data) — eval `arg` một lần; sai kiểu rơi `builtin::method` giữ trap.
- Mở rộng `coll_nhanh` (`goi_ham_coll.rs`) thêm `bytes.to_ascii_lowercase`/`bytes.to_ascii_uppercase` (bản sao `Vec<u8>`, `make_ascii_*`, giữ byte khác); receiver/tên khác ⇒ `None` rơi đường cũ.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `bytesaffix` (100.000 vòng × 7 lời gọi, stdout `2900000`): `293 → 148 ms` (**−49,49%**, 145 ms); `strreplace` −3,57% (2 ms), `collops` +4,55% (3 ms), `strmisc` +2,11% (2 ms), `strsplit` −1,68% (3 ms), `strlookup` +1,35% (3 ms), `listmap` +1,17% (2 ms), `bytesidx` +0,89% (1 ms), `bytesops` 0,00%, `strparse` −1,32% (2 ms), `strmeta` 0,00%, `strupplow` −1,89% (1 ms), `strtrims` −2,17% (1 ms), `strpreds`/`strascii`/`strstarts` 0,00%, `strends` −1,82% (1 ms), `strcontains` 0,00%, `listbench47` −0,93% (1 ms), `showbench46` −1,11% (4 ms layout), `pushbench` +1,28% (1 ms), `setaddbench` 0,00%, `mapinsbench` +2,99% (2 ms), `opt-bench` −4,17% (1 ms), `mapbench` 0,00%; stdout khớp mọi lượt; log `ab-baffix.log`.

## 4. Hệ quả

- Bảy phương thức bỏ R5c `format!` + `Vec` args + dispatch; `goi_ham_bytes.rs` 144 dòng, `goi_ham_coll.rs` 55 dòng, `goi_ham.rs` 920 dòng; test mới `st1703_bytes_affix_nhanh`; `vis-interp --lib` 36/36 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.89-baffix-0.90.md` (ST-1704).
