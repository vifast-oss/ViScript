<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.82.0` lên `v0.83.0` (bản chuẩn bị phát hành 2026-12-26) — mở rộng đường nhanh `bytes` cho `index_of`/`count`/`find_ignore_ascii_case`/`count_ignore_ascii_case`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.83.0`** (2026-12-26, `VD-1190`, `ST-1682`..`ST-1684`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.83.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.82.0`. Bản trước là `v0.82.0` (2026-12-26, `VD-1056`/`VD-1188`/`VD-1189`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Mở rộng đường nhanh `bytes` một đối số** (`crates/vis-interp/src/interp/goi_ham_bytes.rs`, gọi từ `eval_call` trong `goi_ham.rs`): `bytes_contains_nhanh` thêm `index_of`/`find_ignore_ascii_case` → `Option[int]` (khớp đầu tiên; needle rỗng ⇒ `Some(0)`; không khớp/dài hơn ⇒ `None`) và `count`/`count_ignore_ascii_case` → `Int` (đếm không chồng lấn trái→phải; needle rỗng ⇒ `len+1`), đúng semantics stdlib; eval `arg` một lần; sai kiểu rơi `builtin::method` với giá trị đã eval giữ trap. Trước đây cả bốn đi R5c `format!("bytes.<tên>")` + `format!("std/bytes.<tên>")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi. VM không đổi; 0 `unsafe`, 0 dependency mới; helper chung 10 phương thức (`goi_ham_bytes.rs` 108 dòng, `goi_ham.rs` 979 dòng).
- Test mới `st1682_bytes_idx_nhanh` (trong `goi_ham_tests.rs`) kiểm tìm/đếm/needle rỗng/không chồng lấn/không khớp.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.82.0` vs B=`v0.83.0`; log `/home/ps/vislogs/release-v0.83.0/ab-bidx.log`.
- bytesidx 187→108 ms (−42,25%, 79 ms), bytesops +1,35% (1 ms), strparse +1,35% (1 ms), strmeta/strupplow/strtrims/strpreds/strascii/strstarts/strends/push/setadd/mapins 0,00%, strcontains +1,10% (1 ms), list +0,94% (1 ms), show +1,39% (5 ms layout), opt +4,17% (1 ms), map −5,00% (1 ms), stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method `bytes` khác (`split`/`replace`/`trim`, …) hay args/named khác; tái chứng minh phụ dao động ±1–5 ms/0,00% (`bytesops` +1,35% 1 ms, `strparse` +1,35% 1 ms, `strcontains` +1,10% 1 ms, `listbench47` +0,94% 1 ms, `showbench46` +1,39% 5 ms layout, `opt-bench` +4,17% 1 ms, `mapbench` −5,00% 1 ms) — báo cáo thật; các non-goal `v0.82.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1682`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 29/29 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.83.0`.
