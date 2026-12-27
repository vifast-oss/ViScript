<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-120 — Đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số (`v0.89.0`)

- **Trạng thái:** chấp nhận (`VD-1202`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham_str.rs`, `goi_ham.rs`, `goi_ham_tests.rs`, `ST-1700`..`ST-1702`

## 1. Bối cảnh

Sau v0.88, ba phương thức thay chuỗi (`str.replace`, `str.replace_first`, `str.replace_last`) vẫn đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. Đo 100.000 vòng × 3 lời gọi: 123 ms.

## 2. Quyết định

- Thêm `str_thay_nhanh` (`crates/vis-interp/src/interp/goi_ham_str.rs`, gọi từ `eval_call` `goi_ham.rs`) cho 3 tên hai đối số `replace`/`replace_first`/`replace_last`: eval `from`/`to` đúng một lần; `replace` thay mọi lần khớp không chồng lấn, `replace_first` lần đầu (`replacen(...,1)`), `replace_last` lần cuối (`rfind` + ghép), `from` rỗng đúng nghĩa Rust; kiểm trần `STR_MAX_BYTES` đúng công thức `kiem_ket_thay` (vượt trần hoặc sai kiểu rơi `builtin::method` giữ nguyên trap).
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strreplace` (100.000 vòng × 3 lời gọi, stdout `1900000`): `123 → 56 ms` (**−54,47%**, 67 ms); `collops` −2,94% (2 ms), `strmisc` −1,04% (1 ms), `strsplit` +1,13% (2 ms), `strlookup` −0,89% (2 ms), `listmap` −1,14% (2 ms), `bytesidx` 0,00%, `bytesops` −1,35% (1 ms), `strparse` +2,01% (3 ms), `strmeta` 0,00%, `strupplow` −1,89% (1 ms), `strtrims` +2,22% (1 ms), `strpreds`/`strascii` 0,00%, `strstarts` −1,82% (1 ms), `strends`/`strcontains` 0,00%, `listbench47` +0,93% (1 ms), `showbench46` +0,82% (3 ms layout), `pushbench` −1,27% (1 ms), `setaddbench` −2,50% (1 ms), `mapinsbench` −4,29% (3 ms), `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt; log `ab-replace.log`.

## 4. Hệ quả

- Ba phương thức bỏ R5c `format!` + `Vec` args + dispatch; `goi_ham_str.rs` 256 dòng, `goi_ham.rs` 909 dòng; test mới `st1700_str_replace_nhanh`; `vis-interp --lib` 35/35 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.88-replace-0.89.md` (ST-1701).
