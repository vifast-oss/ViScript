<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.73.0` lên `v0.74.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.contains(sub)` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.74.0`** (2026-12-26, `VD-1172`, `ST-1655`..`ST-1657`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.74.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.73.0`. Bản trước là `v0.73.0` (2026-12-26, `VD-1056`/`VD-1170`/`VD-1171`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.contains(sub)` một đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): helper `#[inline(never)] str_contains_nhanh`; trong `eval_call`, receiver `Value::Str(_)`, `name == "contains"`, `args.len() == 1`, `named.is_empty()`: eval đối số đúng một lần, nếu `Value::Str(sub)` trả `Value::Bool(s.contains(sub.as_str()))`; đối số sai kiểu rơi `builtin::method` với giá trị đã eval để giữ nguyên thông điệp trap; fallback đường cũ cho arity/named/receiver khác. Bỏ `Vec` đối số + `builtin::method`/`tra_id`/`str_method`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1655_str_contains_nhanh` kiểm true/false + Unicode + chuỗi rỗng.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.73.0` vs B=`v0.74.0`; log `/home/ps/vislogs/release-v0.74.0/ab-contains.log` (+ rerun `ab-contains-show-rerun.log`).
- `strcontains` (500.000 lần `if s.contains("cd")`, stdout `500000`): **`107 → 92 ms` (−14,02%)**; `strupper`: `59 → 60 ms` (+1,69%, 1 ms); `listbench47`: `109 → 109 ms` (0,00%); `showbench46`: lần đầu `359 → 382 ms` (+6,41% — layout/bimodal, báo cáo thật; rerun 21 cặp `353 → 353 ms` 0,00%); `pushbench`: `88 → 88 ms` (0,00%); `setaddbench`: `44 → 44 ms` (0,00%); `setrmbench`: `47 → 47 ms` (0,00%); `mapinsbench`: `86 → 77 ms` (−10,47% — layout, ngoài phạm vi); `opt-bench`: `27 → 28 ms` (+3,70%, 1 ms — nhiễu/layout, báo cáo thật); `mapbench`: `22 → 22 ms` (0,00%). stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các phương thức `str.*` khác hay `bytes/ list` tương ứng; `showbench46` lần đầu +6,41% (layout/bimodal, rerun 0,00%); `opt-bench` +3,70% (1 ms nhiễu); `mapinsbench` −10,47% layout ngoài phạm vi; các non-goal `v0.73.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1655`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 20/20 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.74.0`.
