<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.79.0` lên `v0.80.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.80.0`** (2026-12-26, `VD-1184`, `ST-1673`..`ST-1675`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.80.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.79.0`. Bản trước là `v0.79.0` (2026-12-26, `VD-1056`/`VD-1182`/`VD-1183`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): helper `str_meta_nhanh(&self, recv, name)` trong `eval_call`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → `Value::Int(s.len() as i64)` / `Value::Int(s.chars().count() as i64)` / `Value::Str(s.chars().rev().collect())`, đúng semantics stdlib (độ dài byte UTF-8, số scalar Unicode, đảo scalar; rỗng ⇒ `0`/`0`/`""`). Trước đây cả ba đi R5c `format!("str.<tên>")` + `format!("std/str.<tên>")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1673_str_meta_nhanh` (trong `goi_ham_tests.rs`) kiểm `"héllo"` (byte 6 / scalar 5 / `olléh`), rỗng và emoji `a😀b`.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.79.0` vs B=`v0.80.0`; log `/home/ps/vislogs/release-v0.80.0/ab-meta.log`.
- strmeta 130→43 ms (−66.92%, 87 ms), strupplow +2.00% (1 ms), strtrims +2.08% (1 ms), strpreds −2.13% (1 ms), strascii/strstarts/strends/strcontains 0.00%, list −1.80% (2 ms), show −1.57% (6 ms layout), push 0.00%, setadd −2.44% (1 ms), mapins −1.39% (1 ms), opt/map 0.00%, stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.escape_html`, `str.parse_int`, …) hay args/named khác; tái chứng minh phụ cho thấy dao động nhỏ ±1–2 ms/0,00% (`strupplow` +2,00% 1 ms, `strtrims` +2,08% 1 ms, `strpreds` −2,13% 1 ms, `listbench47` −1,80% 2 ms, `setaddbench` −2,44% 1 ms, `mapinsbench` −1,39% 1 ms) và `showbench46` −1,57% (6 ms layout) — báo cáo thật; các non-goal `v0.79.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1673`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 26/26 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.80.0`.
