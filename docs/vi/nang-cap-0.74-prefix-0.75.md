<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.74.0` lên `v0.75.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.starts_with`/`str.ends_with` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.75.0`** (2026-12-26, `VD-1174`, `ST-1658`..`ST-1660`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.75.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.74.0`. Bản trước là `v0.74.0` (2026-12-26, `VD-1056`/`VD-1172`/`VD-1173`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.starts_with(p)`/`str.ends_with(p)` một đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): mở rộng helper `#[inline(never)] str_contains_nhanh` nhận `name` (`contains`/`starts_with`/`ends_with`); receiver `Value::Str(_)`, 1 đối số không named: eval đối số đúng một lần, `Value::Bool` theo phương thức; đối số sai kiểu rơi `builtin::method` với giá trị đã eval giữ nguyên trap; arity/named/receiver khác đi đường cũ. `starts_with`/`ends_with` trước đây là std sugar R5c tốn **hai `format!`** + `Vec` args + dispatch mỗi lời gọi; fast path bỏ cả hai cấp phát. VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1658_str_starts_ends_nhanh` kiểm true/false + Unicode + chuỗi rỗng + prefix/suffix dài hơn.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.74.0` vs B=`v0.75.0`; log `/home/ps/vislogs/release-v0.75.0/ab-strstarts.log`.
- strstarts 112→56 ms (−50,00%), strends 110→54 ms (−50,91%), strcontains/listbench47/setaddbench/mapinsbench/opt-bench/mapbench 0,00%, showbench46 355→360 (+1,41%, 5 ms layout), pushbench 75→76 (+1,33%, 1 ms). stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`, `bytes.starts_with`, …) hay arity/named khác; `showbench46` +1,41% (5 ms layout) và `pushbench` +1,33% (1 ms) báo cáo thật; các non-goal `v0.74.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1658`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 21/21 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.75.0`.
