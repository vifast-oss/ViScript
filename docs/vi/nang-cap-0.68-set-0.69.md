<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.68.0` lên `v0.69.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `set.union/intersect/diff` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.69.0`** (2026-12-26, `VD-1162`, `ST-1640`..`ST-1642`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.69.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.68.0`. Bản trước là `v0.68.0` (2026-12-26, `VD-1056`/`VD-1160`/`VD-1161`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `set.union/intersect/diff` một đối số + gộp helper họ `set`** (`crates/vis-interp/src/interp/goi_ham.rs`): gộp `set.has` (`v0.68.0`) và `set.union/intersect/diff` một đối số vào helper `#[inline(never)] set_nhanh`; trong `eval_call`, receiver `Value::Set`, `args.len() == 1`, `named.is_empty()`, tên thuộc `has|union|intersect|diff`: eval đối số đúng một lần; `has` trả `Bool(s.contains(&k))`; 3 phép tập hợp yêu cầu đối số `Value::Set(other)` và trả `Value::Set(Rc::new(...))` qua `union_voi`/`loc_giu` — mirror fast path VM. Sai kiểu/khác rơi `builtin::method` cũ giữ trap; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1640_set_ops_nhanh` kiểm `union`/`intersect`/`diff`; giữ test `st1637_set_has_nhanh`.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.68.0` vs B=`v0.69.0`; log `/home/ps/vislogs/release-v0.69.0/ab-setops2.log`.
- `setopsbench` (50.000 vòng `set.union/intersect/diff`, stdout `500000`): **`34 → 32 ms` (−5,88%)**; `listbench47` (`731224000`): **`116 → 115 ms` (−0,86%, 1 ms)**; `showbench46` (`29888890`): **`355 → 358 ms` (+0,85%, 3 ms — nhiễu/layout, báo cáo thật)**; `opt-bench` (`38995450`): **`24 → 23 ms` (−4,17%, 1 ms, ngoài phạm vi nên chỉ nhiễu phân giải — báo cáo thật)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các phương thức set khác (`add/remove/to_list/…`) hay `set.has` với số đối số/named khác; chưa cache literal; các non-goal `v0.68.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1640`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 16/16 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.69.0`.
