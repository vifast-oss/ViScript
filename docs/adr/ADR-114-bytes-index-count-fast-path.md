<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-114 — Mở rộng đường nhanh `bytes` cho `index_of`/`count`/`find_ignore_ascii_case`/`count_ignore_ascii_case` (`v0.83.0`)

- **Trạng thái:** chấp nhận (`VD-1190`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham_bytes.rs`, `crates/vis-interp/src/interp/goi_ham.rs`, `crates/vis-interp/src/interp/goi_ham_tests.rs`, `ST-1682`..`ST-1684`

## 1. Bối cảnh

Sau v0.82, bốn phương thức `bytes` một đối số (`index_of`, `count`, `find_ignore_ascii_case`, `count_ignore_ascii_case`) vẫn đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi, dù là tìm/đếm không cấp phát. Đo 100.000 vòng × 4 lời gọi: 187 ms.

## 2. Quyết định

- Mở rộng `bytes_contains_nhanh` (`crates/vis-interp/src/interp/goi_ham_bytes.rs`, gọi từ `eval_call` `goi_ham.rs`) thêm 4 tên: `index_of` (`Some(i)` đầu tiên hoặc `None`; needle rỗng ⇒ `Some(0)`), `find_ignore_ascii_case` (tương tự với `eq_ignore_ascii_case`), `count` (không chồng lấn trái→phải; needle rỗng ⇒ `len+1`), `count_ignore_ascii_case` (tương tự, `len.saturating_add(1)` cho rỗng) — đúng nguyên văn semantics stdlib; eval `arg` đúng một lần; sai kiểu rơi `builtin::method`. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `bytesidx` (100.000 vòng × `index_of` + `count` + `find_ignore_ascii_case` + `count_ignore_ascii_case`, stdout `1000000`): `187 → 108 ms` (**−42,25%**, 79 ms); `bytesops` +1,35% (1 ms); `strparse` +1,35% (1 ms); `strmeta`/`strupplow`/`strtrims`/`strpreds`/`strascii`/`strstarts`/`strends`/`pushbench`/`setaddbench`/`mapinsbench` 0,00%; `strcontains` +1,10% (1 ms); `listbench47` +0,94% (1 ms); `showbench46` +1,39% (5 ms layout); `opt-bench` +4,17% (1 ms); `mapbench` −5,00% (1 ms). stdout khớp mọi lượt; log `ab-bidx.log`.

## 4. Hệ quả

- Bốn phương thức bỏ hai `format!` R5c + `Vec` args + dispatch; helper chung với 6 vị từ v0.82 (`goi_ham_bytes.rs` 108 dòng, `goi_ham.rs` 979 dòng); test mới `st1682_bytes_idx_nhanh` kiểm tìm/đếm/needle rỗng/không chồng lấn/không khớp; `vis-interp --lib` 29/29 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.82-bidx-0.83.md` (ST-1683).
