<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.81.0` lên `v0.82.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh vị từ `bytes` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.82.0`** (2026-12-26, `VD-1188`, `ST-1679`..`ST-1681`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.82.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.81.0`. Bản trước là `v0.81.0` (2026-12-26, `VD-1056`/`VD-1186`/`VD-1187`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh vị từ `bytes` một đối số** (`crates/vis-interp/src/interp/goi_ham_bytes.rs`, gọi từ `eval_call` trong `goi_ham.rs`): helper `bytes_contains_nhanh(&mut self, recv, name, arg, span)` cho `starts_with`, `ends_with`, `contains`, `starts_with_ignore_ascii_case`, `ends_with_ignore_ascii_case`, `contains_ignore_ascii_case`. Eval `arg` đúng một lần; receiver/arg `Value::Bytes` → `Bool`; `contains` needle rỗng ⇒ `true` (tránh `windows(0)`); ba biến thể ignore-case dùng `eq_ignore_ascii_case`; sai kiểu rơi `builtin::method` với giá trị đã eval để giữ nguyên trap. Trước đây cả sáu đi R5c `format!("bytes.<tên>")` + `format!("std/bytes.<tên>")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi. Thân tách sang `goi_ham_bytes.rs` giữ trần 1.000 dòng (`goi_ham.rs` 975 dòng). VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1679_bytes_pred_nhanh` (trong `goi_ham_tests.rs`) kiểm sáu vị từ, needle rỗng và không khớp.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.81.0` vs B=`v0.82.0`; log `/home/ps/vislogs/release-v0.82.0/ab-bytes.log`.
- bytesops 194→75 ms (−61.34%, 119 ms), strparse +0.68% (1 ms), strmeta +2.27% (1 ms), strupplow +1.92% (1 ms), strtrims −2.13% (1 ms), strpreds/strascii/strstarts/strcontains/push/setadd/map 0.00%, strends +5.36% (3 ms), list −0.93% (1 ms), show +1.08% (4 ms layout), mapins +1.43% (1 ms), opt +4.00% (1 ms), stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method `bytes` khác (`index_of`/`count`/`split`, …) hay args/named khác; tái chứng minh phụ dao động ±1–4 ms/0,00% (`strends` +5,36% 3 ms, `opt-bench` +4,00% 1 ms, `strmeta` +2,27% 1 ms, `strupplow` +1,92% 1 ms, `mapinsbench` +1,43% 1 ms, `strparse` +0,68% 1 ms, `showbench46` +1,08% 4 ms layout, `strtrims` −2,13% 1 ms, `listbench47` −0,93% 1 ms) — báo cáo thật; các non-goal `v0.81.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1679`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 28/28 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.82.0`.
