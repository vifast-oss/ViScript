<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.80.0` lên `v0.81.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.81.0`** (2026-12-26, `VD-1186`, `ST-1676`..`ST-1678`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.81.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.80.0`. Bản trước là `v0.80.0` (2026-12-26, `VD-1056`/`VD-1184`/`VD-1185`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): helper `str_parse_nhanh(&self, recv, name)` trong `eval_call`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → `Value::opt(s.parse::<i64>().ok().map(Value::Int))`; `Value::opt(s.parse::<f64>().ok().filter(|f| f.is_finite()).map(Value::Float))` (từ chối `inf`/`NaN`/tràn, giữ underflow hữu hạn); bool chỉ đúng `"true"`/`"false"` (phân biệt hoa thường) ⇒ `Some(Bool)` còn lại `None`. Đồng thời `str_meta_nhanh` khớp tên tường minh (`_ => return None`). Trước đây cả ba đi R5c `format!("str.<tên>")` + `format!("std/str.<tên>")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1676_str_parse_nhanh` (trong `goi_ham_tests.rs`) kiểm số hợp lệ/có dấu/khoảng trắng/tràn, `f64` hữu hạn/khoảng trắng/`inf`/tràn và `true,false,True`.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.80.0` vs B=`v0.81.0`; log `/home/ps/vislogs/release-v0.81.0/ab-parse.log` + `ab-parse-rerun.log`.
- strparse 220→154 ms (−30,00%, 66 ms), strmeta −2,33% (1 ms), strupplow +2,00% (1 ms), strtrims/strpreds/strstarts/list/setadd/opt/map 0,00%, strascii +2,22% (1 ms), strends −1,79% (1 ms), strcontains +4,21% (4 ms bimodal; rerun 0,00%), show +1,65% (6 ms layout), push −1,30% (1 ms), mapins −2,94% (2 ms), stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.escape_html`, `str.title`, …) hay args/named khác; tái chứng minh phụ dao động nhỏ ±1–2 ms/0,00%, `strcontains` lần đầu +4,21% (bimodal, rerun 0,00%), `showbench46` +1,65% (6 ms layout) — báo cáo thật; các non-goal `v0.80.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1676`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 27/27 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.81.0`.
