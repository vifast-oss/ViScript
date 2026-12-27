<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.88.0` lên `v0.89.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.89.0`** (2026-12-26, `VD-1202`, `ST-1700`..`ST-1702`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.89.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.88.0`. Bản trước là `v0.88.0` (2026-12-26, `VD-1056`/`VD-1200`/`VD-1201`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số** (`crates/vis-interp/src/interp/goi_ham_str.rs`, gọi từ `eval_call` trong `goi_ham.rs`): thêm `str_thay_nhanh(&mut self, recv, name, args, span)` — eval `from`/`to` đúng một lần; `replace` thay mọi lần khớp không chồng lấn (`str::replace`), `replace_first` lần đầu (`replacen(...,1)`), `replace_last` lần cuối (`rfind` + ghép), `from` rỗng đúng nghĩa Rust; kiểm trần `STR_MAX_BYTES` đúng công thức `kiem_ket_thay` (vượt trần hoặc sai kiểu rơi `builtin::method` giữ nguyên trap). Trước đây cả ba đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. VM không đổi; 0 `unsafe`, 0 dependency mới; `goi_ham_str.rs` 256 dòng, `goi_ham.rs` 909 dòng.
- Test mới `st1700_str_replace_nhanh` (trong `goi_ham_tests.rs`) kiểm thay tất cả/đầu/cuối, không khớp, `from` rỗng, `to` rỗng, xoá `to`, Unicode.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.88.0` vs B=`v0.89.0`; log `/home/ps/vislogs/release-v0.89.0/ab-replace.log`.
- strreplace 123→56 ms (−54.47%, 67 ms), collops −2.94% (2 ms), strmisc −1.04% (1 ms), strsplit +1.13% (2 ms), strlookup −0.89% (2 ms), listmap −1.14% (2 ms), bytesidx 0.00%, bytesops −1.35% (1 ms), strparse +2.01% (3 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims +2.22% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends/strcontains 0.00%, listbench47 +0.93% (1 ms), showbench46 +0.82% (3 ms layout), pushbench −1.27% (1 ms), setaddbench −2.50% (1 ms), mapinsbench −4.29% (3 ms), opt-bench/mapbench 0.00%, stdout khớp mọi lượt (`strreplace` stdout `1900000`).

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `str.replace_n`/`str.splitn`/`str.repeat`, `map.remove`/`merge`, `list.sort`/`unique`/`dedup`/`flatten`, … hay args/named khác; tái chứng minh phụ dao động ±1–4 ms/0,00% (`collops` −2,94% 2 ms, `strmisc` −1,04% 1 ms, `strsplit` +1,13% 2 ms, `strlookup` −0,89% 2 ms, `listmap` −1,14% 2 ms, `bytesops` −1,35% 1 ms, `strparse` +2,01% 3 ms, `strupplow` −1,89% 1 ms, `strtrims` +2,22% 1 ms, `strstarts` −1,82% 1 ms, `listbench47` +0,93% 1 ms, `showbench46` +0,82% 3 ms layout, `pushbench` −1,27% 1 ms, `setaddbench` −2,50% 1 ms, `mapinsbench` −4,29% 3 ms) — báo cáo thật; các non-goal `v0.88.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1700`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 35/35 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.89.0`.
