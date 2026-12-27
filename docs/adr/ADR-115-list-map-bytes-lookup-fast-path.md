<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-115 — Đường nhanh tra cứu một đối số `list`/`map`/`bytes` (`v0.84.0`)

- **Trạng thái:** chấp nhận (`VD-1192`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `goi_ham_list.rs`, `goi_ham_bytes.rs`, `goi_ham_tests.rs`, `ST-1685`..`ST-1687`

## 1. Bối cảnh

Sau v0.83, các phương thức tra cứu một đối số thường dùng vẫn đi R5c (hai `format!` + `Vec` args + dispatch mỗi lời gọi): `list.contains`/`list.index_of`/`list.last_index_of`, `map.contains_key`, `bytes.get`. Đo 100.000 vòng × 5 lời gọi: 276 ms.

## 2. Quyết định

- Thêm helper `list_tim_nhanh` (`crates/vis-interp/src/interp/goi_ham_list.rs`, gọi từ `eval_call` `goi_ham.rs`) cho `list.contains` (Bool), `list.index_of`/`list.last_index_of` (Option[int]) — eval `arg` một lần, so bằng `vis_core::value::eq` đúng `indexof::tim` (cấu trúc, int↔float theo tỉ lệ); rỗng/không khớp ⇒ false/None; sai kiểu rơi `builtin::method`.
- Mở rộng `map_get_has_nhanh` thêm `contains_key` (cùng `VisMap::contains_key`, eval arg một lần).
- Thêm `bytes_get_nhanh` (`goi_ham_bytes.rs`) cho `bytes.get(i)`: `i` âm hoặc ngoài dải ⇒ None, trong dải ⇒ Some(byte int); sai kiểu rơi `builtin::method` giữ trap.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listmap` (100.000 vòng × 5 lời gọi, stdout `10800000`): `276 → 173 ms` (**−37,32%**, 103 ms); `bytesidx` −0,93% (1 ms), `bytesops` 0,00%, `strparse` −0,68% (1 ms), `strmeta` 0,00%, `strupplow` +2,00% (1 ms), `strtrims` −2,17% (1 ms), `strpreds`/`strascii`/`strstarts`/`strends`/`strcontains` 0,00%, `listbench47` −0,93% (1 ms), `showbench46` +1,63% (6 ms layout), `pushbench` −1,32% (1 ms), `setaddbench`/`mapinsbench`/`opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt; log `ab-lookup.log`.

## 4. Hệ quả

- Năm phương thức bỏ R5c `format!` + `Vec` args + dispatch; `goi_ham_bytes.rs` 127 dòng, `goi_ham_list.rs` 45 dòng, `goi_ham.rs` 998 dòng; test mới `st1685_list_map_lookup_nhanh`; `vis-interp --lib` 30/30 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.83-lookup-0.84.md` (ST-1686).
