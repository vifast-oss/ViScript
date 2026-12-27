<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.84.0` lên `v0.85.0` (bản chuẩn bị phát hành 2026-12-26) — mở rộng đường nhanh `str` một đối số (`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.85.0`** (2026-12-26, `VD-1194`, `ST-1688`..`ST-1690`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.85.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.84.0`. Bản trước là `v0.84.0` (2026-12-26, `VD-1056`/`VD-1192`/`VD-1193`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Mở rộng đường nhanh `str` một đối số** (`crates/vis-interp/src/interp/goi_ham_str.rs`, gọi từ `eval_call` trong `goi_ham.rs`): tách `str_contains_nhanh` khỏi `goi_ham.rs` thành `str_nhanh` cho 8 tên: `contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` — eval `arg` đúng một lần; `find`/`rfind` trả vị trí **scalar Unicode** `Option[int]` (needle rỗng ⇒ `Some(0)`/`Some(len_scalar)`), `count` không chồng lấn (rỗng ⇒ `len_scalar+1`), `strip_prefix`/`strip_suffix` trả `Option[str]` (affix rỗng ⇒ nguyên chuỗi); sai kiểu rơi `builtin::method` giữ trap. Trước đây năm phương thức mới đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. VM không đổi; 0 `unsafe`, 0 dependency mới; `goi_ham_str.rs` 55 dòng, `goi_ham.rs` 993 dòng.
- Test mới `st1688_str_find_nhanh` (trong `goi_ham_tests.rs`) kiểm Unicode scalar, needle rỗng, không khớp, strip khớp/không khớp.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.84.0` vs B=`v0.85.0`; log `/home/ps/vislogs/release-v0.85.0/ab-str.log`.
- strlookup 330→216 ms (−34.55%, 114 ms), listmap −1.62% (3 ms), bytesidx −0.86% (1 ms), bytesops 0.00%, strparse 0.00%, strmeta −4.17% (2 ms), strupplow −1.96% (1 ms), strtrims −2.22% (1 ms), strpreds/strascii 0.00%, strstarts +1.85% (1 ms), strends 0.00%, strcontains +1.10% (1 ms), listbench47 −0.93% (1 ms), showbench46 −1.67% (6 ms layout), pushbench/setaddbench 0.00%, mapinsbench −1.49% (1 ms), opt-bench −3.85% (1 ms), mapbench 0.00%, stdout khớp mọi lượt (`strlookup` stdout `2300000`).

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`/`str.replace`/`str.trim_matches`, `list.sort`, `map.keys`, …) hay args/named khác; tái chứng minh phụ dao động ±1–6 ms/0,00% (`listmap` −1,62% 3 ms, `bytesidx` −0,86% 1 ms, `strmeta` −4,17% 2 ms, `strupplow` −1,96% 1 ms, `strtrims` −2,22% 1 ms, `strstarts` +1,85% 1 ms, `strcontains` +1,10% 1 ms, `listbench47` −0,93% 1 ms, `showbench46` −1,67% 6 ms layout, `mapinsbench` −1,49% 1 ms, `opt-bench` −3,85% 1 ms) — báo cáo thật; các non-goal `v0.84.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1688`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 31/31 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.85.0`.
