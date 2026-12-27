<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.83.0` lên `v0.84.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh tra cứu một đối số `list`/`map`/`bytes`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.84.0`** (2026-12-26, `VD-1192`, `ST-1685`..`ST-1687`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.84.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.83.0`. Bản trước là `v0.83.0` (2026-12-26, `VD-1056`/`VD-1190`/`VD-1191`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh tra cứu một đối số** (gọi từ `eval_call` trong `crates/vis-interp/src/interp/goi_ham.rs`):
  - `list.contains`/`list.index_of`/`list.last_index_of`: helper `list_tim_nhanh` (`goi_ham_list.rs`) eval `arg` đúng một lần, so bằng `vis_core::value::eq` đúng semantics `indexof::tim` (cấu trúc; `int`↔`float` theo tỉ lệ như `==`); `contains` ⇒ `Bool`, `index_of`/`last_index_of` ⇒ `Option[int]` (rỗng/không khớp ⇒ `false`/`None`); sai kiểu rơi `builtin::method`.
  - `map.contains_key`: mở rộng `map_get_has_nhanh` (cùng `VisMap::contains_key`, eval arg một lần).
  - `bytes.get(i)`: helper `bytes_get_nhanh` (`goi_ham_bytes.rs`) — `i` âm hoặc ngoài dải ⇒ `None`, trong dải ⇒ `Some(byte int)`; sai kiểu rơi `builtin::method` giữ trap.
  - Trước đây cả năm đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. VM không đổi; 0 `unsafe`, 0 dependency mới; `goi_ham.rs` 998 dòng, `goi_ham_list.rs` 45 dòng, `goi_ham_bytes.rs` 127 dòng.
- Test mới `st1685_list_map_lookup_nhanh` (trong `goi_ham_tests.rs`) kiểm trùng lặp/rỗng/không khớp/ngoài dải/âm/lỗi kiểu.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.83.0` vs B=`v0.84.0`; log `/home/ps/vislogs/release-v0.84.0/ab-lookup.log`.
- listmap 276→173 ms (−37.32%, 103 ms), bytesidx −0.93% (1 ms), bytesops 0.00%, strparse −0.68% (1 ms), strmeta 0.00%, strupplow +2.00% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts/strends/strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +1.63% (6 ms layout), pushbench −1.32% (1 ms), setaddbench/mapinsbench/opt-bench/mapbench 0.00%, stdout khớp mọi lượt (`listmap` stdout `10800000`).

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`/`str.replace`, `list.sort`, `map.keys`, …) hay args/named khác; tái chứng minh phụ dao động ±1–6 ms/0,00% (`bytesidx` −0,93% 1 ms, `strparse` −0,68% 1 ms, `strupplow` +2,00% 1 ms, `strtrims` −2,17% 1 ms, `listbench47` −0,93% 1 ms, `showbench46` +1,63% 6 ms layout, `pushbench` −1,32% 1 ms) — báo cáo thật; các non-goal `v0.83.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1685`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 30/30 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.84.0`.
