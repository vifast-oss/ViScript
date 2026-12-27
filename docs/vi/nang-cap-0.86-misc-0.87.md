<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.86.0` lên `v0.87.0` (bản chuẩn bị phát hành 2026-12-26) — gom đường nhanh `str` vào `goi_ham_str.rs`, thêm `split`/`trim*_matches`/`lines`/`split_whitespace`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.87.0`** (2026-12-26, `VD-1198`, `ST-1694`..`ST-1696`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.87.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.86.0`. Bản trước là `v0.86.0` (2026-12-26, `VD-1056`/`VD-1196`/`VD-1197`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Gom đường nhanh `str` vào `goi_ham_str.rs`** (`crates/vis-interp/src/interp/goi_ham_str.rs`): chuyển `str_pred_nhanh`/`str_trim_nhanh`/`str_case_nhanh`/`str_meta_nhanh`/`str_parse_nhanh` khỏi `goi_ham.rs` (giữ hành vi; `goi_ham.rs` còn 884 dòng, `goi_ham_str.rs` 207 dòng).
- **`str_nhanh` thêm 4 phương thức một đối số** (gọi từ `eval_call`): `split` (sep rỗng ⇒ tách scalar không sinh phần rỗng đầu, đúng `strsplit` VS; sep khác rỗng ⇒ `str::split`), `trim_matches`/`trim_start_matches`/`trim_end_matches` (tập scalar `chars`, đúng `strtrim` VS; rỗng ⇒ nguyên chuỗi, mọi scalar thuộc tập ⇒ rỗng); eval `arg` đúng một lần; sai kiểu rơi `builtin::method`.
- **`str_meta_nhanh` thêm 2 phương thức không đối số**: `lines` (Rust `str::lines`, bỏ `` trước `
`) và `split_whitespace` (khoảng trắng Unicode, gộp nhiều khoảng liền).
- Trước đây cả sáu đi R5c: hai `format!` + `Vec` args + dispatch mỗi lời gọi. VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1694_str_split_trim_matches_nhanh` (trong `goi_ham_tests.rs`) kiểm sep rỗng, trim tập scalar, CRLF, khoảng trắng Unicode.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.86.0` vs B=`v0.87.0`; log `/home/ps/vislogs/release-v0.87.0/ab-strmisc.log`.
- strmisc 204→97 ms (−52.45%, 107 ms), strsplit +2.91% (5 ms), strlookup +2.14% (5 ms), listmap +2.38% (4 ms), bytesidx +0.94% (1 ms), bytesops −1.35% (1 ms), strparse +2.10% (3 ms), strmeta −2.22% (1 ms), strupplow/strtrims/strpreds/strascii/strstarts/strends 0.00%, strcontains +1.09% (1 ms), listbench47 0.00%, showbench46 −1.11% (4 ms layout), pushbench +1.23% (1 ms), setaddbench/mapinsbench/mapbench 0.00%, opt-bench −4.17% (1 ms), stdout khớp mọi lượt (`strmisc` stdout `1900000`).

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `str.replace`/`str.splitn`/`str.split_once` (đã có split_once)/`str.repeat`, `list.sort`, `map.keys`, … hay args/named khác; tái chứng minh phụ dao động ±1–5 ms (`strsplit` +2,91% 5 ms, `strlookup` +2,14% 5 ms, `listmap` +2,38% 4 ms, `bytesidx` +0,94% 1 ms, `bytesops` −1,35% 1 ms, `strparse` +2,10% 3 ms, `strmeta` −2,22% 1 ms, `strcontains` +1,09% 1 ms, `showbench46` −1,11% 4 ms layout, `pushbench` +1,23% 1 ms, `opt-bench` −4,17% 1 ms) — báo cáo thật; các non-goal `v0.86.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1694`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 33/33 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.87.0`.
