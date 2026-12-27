<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-104 — Tra `sig_of(std/*)` O(1) qua `StdId::from_name` thay quét tuyến tính (`v0.73.0`)

- **Trạng thái:** chấp nhận (`VD-1170`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-hir/src/stdlib/api.rs`, `ST-1652`..`ST-1654`

## 1. Bối cảnh

`vis_hir::stdlib::sig_of(name)` đang quét tuyến tính `FUNCS.iter().find(|f| f.name == name)` trên **665** hàm `std.*`. Mỗi lời gọi `std/*` trong interpreter (và các đường tra chữ ký khác như lowering/tyck/REPL) gọi `sig_of`; đo trên vòng 200.000 `map.insert` cho thấy riêng quét tuyến tính chiếm phần lớn thời gian (132 ms so với ~40 ms nếu tra O(1)). Trong khi đó `StdId` đã có `from_name` sinh `match` compile-time từ cùng bảng registry (`FUNCS` ↔ `StdId` khoá bởi test).

## 2. Quyết định

- Đổi `sig_of` trong `crates/vis-hir/src/stdlib/api.rs`: `StdId::from_name(name).map(|id| &FUNCS[id.index()])` — tra O(1) bằng `match` sinh từ registry, cùng kết quả `Some(&'static StdFn)`/`None`, không đổi public API/chữ ký hay `FUNCS`/`StdId`; thêm test `st1652_sig_of_tra_nhanh` kiểm tên hợp lệ + tên lạ `None`. Không đổi semantics/API ngôn ngữ/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `mapinsbench` (200.000 lần `m = map.insert(m, i, i * 2)`, stdout `200000`): `132 → 65 ms` (**−50,76%**); `maprmbench` (200.000 cặp `map.insert`+`map.remove`, stdout `0`): `162 → 79 ms` (**−51,23%**); `setaddbench`: `42 → 38 ms` (−9,52%, 4 ms); `setrmbench`: `50 → 43 ms` (−14,00%, 7 ms); `listbench47`: `108 → 107 ms` (−0,93%, 1 ms); `showbench46`: `365 → 359 ms` (−1,64%, 6 ms); `pushbench`: `76 → 76 ms` (0,00%); `opt-bench`: `23 → 23 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.73.0/ab-sigof.log`.

## 4. Hệ quả

- Mọi lời gọi `std/*` (interpreter, tyck/lowering, REPL) tra chữ ký O(1) thay vì quét 665 hàm; giảm ~50% cho vòng gọi `map.insert/remove` nóng; test `vis-hir --lib` 16/16 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.72-std-lookup-0.73.md` (ST-1653).
