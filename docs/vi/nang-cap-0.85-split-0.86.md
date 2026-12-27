<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.85.0` lên `v0.86.0` (bản chuẩn bị phát hành 2026-12-26) — mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.86.0`** (2026-12-26, `VD-1196`, `ST-1691`..`ST-1693`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.86.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.85.0`. Bản trước là `v0.85.0` (2026-12-26, `VD-1056`/`VD-1194`/`VD-1195`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Mở rộng đường nhanh `str` một đối số** (`crates/vis-interp/src/interp/goi_ham_str.rs`, gọi từ `eval_call` trong `goi_ham.rs`): `str_nhanh` thêm 5 nhánh: `remove_prefix`/`remove_suffix` (khớp ⇒ phần còn lại, không khớp/rỗng ⇒ nguyên chuỗi, `str`), `split_once`/`rsplit_once` (`Option[list[str]]` đúng 2 phần, không khớp ⇒ `None`, sep rỗng đúng Rust), `matches` (`list[str]` không chồng lấn, needle rỗng ⇒ `len_scalar+1` phần rỗng theo Rust) — eval `arg` đúng một lần, bỏ hai `format!` R5c + `Vec` args + dispatch; sai kiểu rơi `builtin::method` giữ trap. VM không đổi; 0 `unsafe`, 0 dependency mới; `goi_ham_str.rs` 63 dòng, `goi_ham.rs` 998 dòng.
- Test mới `st1691_str_split_nhanh` (trong `goi_ham_tests.rs`) kiểm khớp/không khớp, rỗng, Unicode, không chồng lấn.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.85.0` vs B=`v0.86.0`; log `/home/ps/vislogs/release-v0.86.0/ab-strsplit.log`.
- strsplit 281→174 ms (−38.08%, 107 ms), strlookup 0.00%, listmap −1.75% (3 ms), bytesidx −0.93% (1 ms), bytesops +1.37% (1 ms), strparse −2.05% (3 ms), strmeta −2.33% (1 ms), strupplow/strtrims/strpreds 0.00%, strascii +2.17% (1 ms), strstarts 0.00%, strends +5.26% (3 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +0.57% (2 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +1.54% (1 ms), opt-bench/mapbench 0.00%, stdout khớp mọi lượt (`strsplit` stdout `2500000`).

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`/`str.replace`/`str.trim_matches`, `list.sort`, `map.keys`, …) hay args/named khác; tái chứng minh phụ dao động ±1–3 ms/0,00% (`listmap` −1,75% 3 ms, `bytesidx` −0,93% 1 ms, `bytesops` +1,37% 1 ms, `strparse` −2,05% 3 ms, `strmeta` −2,33% 1 ms, `strascii` +2,17% 1 ms, `strends` +5,26% 3 ms, `listbench47` −0,93% 1 ms, `showbench46` +0,57% 2 ms layout, `pushbench` +1,28% 1 ms, `mapinsbench` +1,54% 1 ms) — báo cáo thật; các non-goal `v0.85.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1691`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 32/32 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.86.0`.
