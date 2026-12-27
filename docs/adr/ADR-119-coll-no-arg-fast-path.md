<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-119 — Đường nhanh phương thức không đối số `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse` (`v0.88.0`)

- **Trạng thái:** chấp nhận (`VD-1200`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham_coll.rs`, `goi_ham.rs`, `goi_ham_tests.rs`, `ST-1697`..`ST-1699`

## 1. Bối cảnh

Sau v0.87, sáu phương thức không đối số (`map.keys`, `map.values`, `list.reverse`, `bytes.hex`, `bytes.list`, `bytes.reverse`) vẫn đi R5c: hai `format!` + `Vec` args rỗng + dispatch mỗi lời gọi. Đo 100.000 vòng × 6 lời gọi: 137 ms.

## 2. Quyết định

- Thêm helper `coll_nhanh(&self, recv, name) -> Option<Value>` (`crates/vis-interp/src/interp/goi_ham_coll.rs`, gọi từ `eval_call` `goi_ham.rs`): `map.keys`/`map.values` (thứ tự chèn của `VisMap`), `list.reverse` (bản sao CoW, list gốc không đổi), `bytes.hex` (chữ thường hai ký tự/byte), `bytes.list` (`list[int]`), `bytes.reverse` (`bytes` đảo); receiver/tên khác ⇒ `None` rơi `builtin::method` giữ nguyên trap.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `collops` (100.000 vòng × 6 lời gọi, stdout `2600000`): `137 → 68 ms` (**−50,36%**, 69 ms); `strmisc` +1,04% (1 ms), `strsplit` −1,13% (2 ms), `strlookup` +1,36% (3 ms), `listmap` −1,70% (3 ms), `bytesidx` +2,80% (3 ms), `bytesops` +1,37% (1 ms), `strparse` +1,38% (2 ms), `strmeta` +2,33% (1 ms), `strupplow` +1,92% (1 ms), `strtrims` −2,17% (1 ms), `strpreds`/`strascii` 0,00%, `strstarts` −1,82% (1 ms), `strends` −1,79% (1 ms), `strcontains` −3,09% (3 ms), `listbench47` −0,93% (1 ms), `showbench46` −2,20% (8 ms layout), `pushbench` +3,95% (3 ms), `setaddbench` +2,56% (1 ms), `mapinsbench` +2,99% (2 ms), `opt-bench`/`mapbench` 0,00%; stdout khớp mọi lượt; log `ab-coll.log`.

## 4. Hệ quả

- Sáu phương thức bỏ R5c `format!` + `Vec` args + dispatch; `goi_ham_coll.rs` 45 dòng, `goi_ham.rs` 900 dòng; test mới `st1697_coll_nhanh`; `vis-interp --lib` 34/34 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.87-coll-0.88.md` (ST-1698).
