<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-118 — Gom đường nhanh `str` vào `goi_ham_str.rs`, thêm `split`/`trim*_matches`/`lines`/`split_whitespace` (`v0.87.0`)

- **Trạng thái:** chấp nhận (`VD-1198`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham_str.rs`, `goi_ham.rs`, `goi_ham_tests.rs`, `ST-1694`..`ST-1696`

## 1. Bối cảnh

Sau v0.86, bốn phương thức `str` một đối số (`split`, `trim_matches`, `trim_start_matches`, `trim_end_matches`) và hai phương thức không đối số (`lines`, `split_whitespace`) vẫn đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. Năm helper `str_*_nhanh` khác còn nằm rải trong `goi_ham.rs` (998 dòng). Đo 100.000 vòng × 6 lời gọi: 204 ms.

## 2. Quyết định

- Chuyển toàn bộ helper đường nhanh `str` không đối số/vị từ (`str_pred_nhanh`, `str_trim_nhanh`, `str_case_nhanh`, `str_meta_nhanh`, `str_parse_nhanh`) từ `goi_ham.rs` sang `goi_ham_str.rs` (`pub(super)`), giữ nguyên hành vi; `goi_ham.rs` còn 884 dòng, `goi_ham_str.rs` 207 dòng.
- Mở rộng `str_nhanh` thêm `split` (sep rỗng ⇒ tách scalar không sinh phần rỗng đầu, đúng `strsplit` VS; sep khác rỗng ⇒ `str::split`) và `trim_matches`/`trim_start_matches`/`trim_end_matches` (tập scalar `chars`, đúng `strtrim` VS; rỗng ⇒ nguyên chuỗi, mọi scalar thuộc tập ⇒ rỗng).
- Mở rộng `str_meta_nhanh` thêm `lines` (Rust `str::lines`, bỏ `\r` trước `\n`) và `split_whitespace` (Unicode whitespace, gộp khoảng trắng); eval arg một lần; sai kiểu rơi `builtin::method` giữ trap.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strmisc` (100.000 vòng × 6 lời gọi, stdout `1900000`): `204 → 97 ms` (**−52,45%**, 107 ms); `strsplit` +2,91% (5 ms), `strlookup` +2,14% (5 ms), `listmap` +2,38% (4 ms), `bytesidx` +0,94% (1 ms), `bytesops` −1,35% (1 ms), `strparse` +2,10% (3 ms), `strmeta` −2,22% (1 ms), `strupplow`/`strtrims`/`strpreds`/`strascii`/`strstarts`/`strends` 0,00%, `strcontains` +1,09% (1 ms), `listbench47` 0,00%, `showbench46` −1,11% (4 ms layout), `pushbench` +1,23% (1 ms), `setaddbench`/`mapinsbench`/`mapbench` 0,00%, `opt-bench` −4,17% (1 ms); stdout khớp mọi lượt; log `ab-strmisc.log`.

## 4. Hệ quả

- Sáu phương thức mới bỏ R5c `format!` + `Vec` args + dispatch; toàn bộ helper `str` gom một tệp; test mới `st1694_str_split_trim_matches_nhanh`; `vis-interp --lib` 33/33 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.86-misc-0.87.md` (ST-1695).
