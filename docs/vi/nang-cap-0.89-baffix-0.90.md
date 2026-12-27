<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.89.0` lên `v0.90.0` (bản chuẩn bị phát hành 2026-12-26) — mở rộng đường nhanh `bytes` cho so khớp/affix và hoa-thường ASCII

> **Trạng thái**: **bản chuẩn bị phát hành `v0.90.0`** (2026-12-26, `VD-1204`, `ST-1703`..`ST-1705`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.90.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.89.0`. Bản trước là `v0.89.0` (2026-12-26, `VD-1056`/`VD-1202`/`VD-1203`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Mở rộng `bytes_contains_nhanh`** (`crates/vis-interp/src/interp/goi_ham_bytes.rs`, gọi từ `eval_call`): thêm `eq_ignore_ascii_case` (cùng độ dài, `eq_ignore_ascii_case`), `strip_prefix`/`strip_suffix` (`Option[bytes]`), `remove_prefix`/`remove_suffix` (`bytes`, không khớp/rỗng ⇒ nguyên data) — eval `arg` đúng một lần; sai kiểu rơi `builtin::method` giữ trap.
- **Mở rộng `coll_nhanh`** (`goi_ham_coll.rs`): thêm `bytes.to_ascii_lowercase`/`bytes.to_ascii_uppercase` (bản sao `Vec<u8>`, `make_ascii_*`, giữ byte khác); receiver/tên khác ⇒ `None` rơi đường cũ.
- Trước đây cả bảy đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. VM không đổi; 0 `unsafe`, 0 dependency mới; `goi_ham_bytes.rs` 144 dòng, `goi_ham_coll.rs` 55 dòng, `goi_ham.rs` 920 dòng.
- Test mới `st1703_bytes_affix_nhanh` (trong `goi_ham_tests.rs`) kiểm eq_ignore_ascii_case, strip/remove prefix/suffix khớp/không khớp, hoa-thường ASCII, giữ nguyên gốc.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.89.0` vs B=`v0.90.0`; log `/home/ps/vislogs/release-v0.90.0/ab-baffix.log`.
- bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%, stdout khớp mọi lượt (`bytesaffix` stdout `2900000`).

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `bytes.split*`/`replace*`/`trim*`, `str.replace_n`/`splitn`/`repeat`, `map.remove`/`merge`, `list.sort`/`unique`/`dedup`/`flatten`, … hay args/named khác; tái chứng minh phụ dao động ±1–4 ms/0,00% (`strreplace` −3,57% 2 ms, `collops` +4,55% 3 ms, `strmisc` +2,11% 2 ms, `strsplit` −1,68% 3 ms, `strlookup` +1,35% 3 ms, `listmap` +1,17% 2 ms, `bytesidx` +0,89% 1 ms, `strparse` −1,32% 2 ms, `strupplow` −1,89% 1 ms, `strtrims` −2,17% 1 ms, `strends` −1,82% 1 ms, `listbench47` −0,93% 1 ms, `showbench46` −1,11% 4 ms layout, `pushbench` +1,28% 1 ms, `mapinsbench` +2,99% 2 ms, `opt-bench` −4,17% 1 ms) — báo cáo thật; các non-goal `v0.89.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1703`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 36/36 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.90.0`.
