<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.87.0` lên `v0.88.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh phương thức không đối số `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.88.0`** (2026-12-26, `VD-1200`, `ST-1697`..`ST-1699`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.88.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.87.0`. Bản trước là `v0.87.0` (2026-12-26, `VD-1056`/`VD-1198`/`VD-1199`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh phương thức không đối số `map`/`list`/`bytes`** (`crates/vis-interp/src/interp/goi_ham_coll.rs`, gọi từ `eval_call` trong `goi_ham.rs`): thêm helper `coll_nhanh(&self, recv, name) -> Option<Value>` cho `map.keys`/`map.values` (thứ tự chèn của `VisMap`), `list.reverse` (bản sao CoW, list gốc không đổi), `bytes.hex` (chữ thường hai ký tự/byte), `bytes.list` (`list[int]`), `bytes.reverse` (`bytes` đảo); receiver/tên khác ⇒ `None` rơi `builtin::method` giữ nguyên trap. Trước đây cả sáu đi R5c: hai `format!` + `Vec` args rỗng + dispatch mỗi lời gọi. VM không đổi; 0 `unsafe`, 0 dependency mới; `goi_ham_coll.rs` 45 dòng, `goi_ham.rs` 897 dòng.
- Test mới `st1697_coll_nhanh` (trong `goi_ham_tests.rs`) kiểm thứ tự, CoW, hex/list/reverse, rỗng.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.87.0` vs B=`v0.88.0`; log `/home/ps/vislogs/release-v0.88.0/ab-coll.log`.
- collops 137→68 ms (−50.36%, 69 ms), strmisc +1.04% (1 ms), strsplit −1.13% (2 ms), strlookup +1.36% (3 ms), listmap −1.70% (3 ms), bytesidx +2.80% (3 ms), bytesops +1.37% (1 ms), strparse +1.38% (2 ms), strmeta +2.33% (1 ms), strupplow +1.92% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends −1.79% (1 ms), strcontains −3.09% (3 ms), listbench47 −0.93% (1 ms), showbench46 −2.20% (8 ms layout), pushbench +3.95% (3 ms), setaddbench +2.56% (1 ms), mapinsbench +2.99% (2 ms), opt-bench/mapbench 0.00%, stdout khớp mọi lượt (`collops` stdout `2600000`).

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `map.remove`/`merge`, `list.sort`/`unique`/`dedup`/`flatten`, `str.replace`/`splitn`/`repeat`, … hay args/named khác; tái chứng minh phụ dao động ±1–8 ms/0,00% (`strmisc` +1,04% 1 ms, `strsplit` −1,13% 2 ms, `strlookup` +1,36% 3 ms, `listmap` −1,70% 3 ms, `bytesidx` +2,80% 3 ms, `bytesops` +1,37% 1 ms, `strparse` +1,38% 2 ms, `strmeta` +2,33% 1 ms, `strupplow` +1,92% 1 ms, `strtrims` −2,17% 1 ms, `strstarts` −1,82% 1 ms, `strends` −1,79% 1 ms, `strcontains` −3,09% 3 ms, `listbench47` −0,93% 1 ms, `showbench46` −2,20% 8 ms layout, `pushbench` +3,95% 3 ms, `setaddbench` +2,56% 1 ms, `mapinsbench` +2,99% 2 ms) — báo cáo thật; các non-goal `v0.87.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1697`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 34/34 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.88.0`.
