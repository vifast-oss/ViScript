<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.76.0` lên `v0.77.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh họ vị từ `str` không đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.77.0`** (2026-12-26, `VD-1178`, `ST-1664`..`ST-1666`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.77.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.76.0`. Bản trước là `v0.76.0` (2026-12-26, `VD-1056`/`VD-1176`/`VD-1177`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh họ vị từ `str` không đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): gộp `str_pred_nhanh(&self, recv, name)` trong `eval_call` cho 7 vị từ không đối số: `is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`, `is_alphabetic`, `is_blank`. Receiver `Value::Str`, `args.is_empty()`, `named.is_empty()` → trả ngay `Value::Bool(...)`, bỏ hai `format!` R5c (`"str.<tên>"` + `"std/str.<tên>"`) + `Vec` args + dispatch mỗi lời gọi. Giữ đúng hợp đồng stdlib: rỗng thì `is_ascii`/`is_blank` ⇒ `true`, bốn `is_ascii_*` ⇒ `false`; `is_alphabetic` theo Unicode `char::is_alphabetic`; `is_blank` theo Unicode `char::is_whitespace`. Receiver/args/named khác rơi đường cũ. VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1664_str_pred_nhanh` kiểm rỗng/ASCII/non-ASCII/Unicode/NBSP/VT cho cả bảy vị từ.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.76.0` vs B=`v0.77.0`; log `/home/ps/vislogs/release-v0.77.0/ab-strpred.log` + `ab-strpred-rerun*.log`.
- strpreds 121→43 ms (−64.46%), strascii/strstarts/strends 0.00%, strcontains bimodal first 94→99 (+5.32%, rerun 91→92 +1.10%, rerun3 91→91 0.00%), list 107→107 0.00%, show 363→367 (+1.10%, 4 ms layout, rerun +0.55%), push 76→75 (−1.32%, 1 ms), setadd 38→38 0.00%, mapins 68→67 (−1.47%, 1 ms), opt/map 0.00%, stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.trim`, `bytes.is_ascii_*`, …) hay args/named khác; `strcontains` bimodal lần đầu +5,32% (rerun +1,10% 1 ms, rerun3 0,00%), `showbench46` +1,10% (4 ms layout — báo cáo thật; rerun +0,55% 2 ms), `pushbench` −1,32% (1 ms), `mapinsbench` −1,47% (1 ms) báo cáo thật; các non-goal `v0.76.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1664`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 23/23 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.77.0`.
