<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.63.0` lên `v0.64.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh phương thức `.len()` không đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.64.0`** (2026-12-26, `VD-1152`, `ST-1625`..`ST-1627`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.64.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.63.0`. Bản trước là `v0.63.0` (2026-12-26, `VD-1056`/`VD-1150`/`VD-1151`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `.len()` không đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): trong `eval_call`, sau khi eval receiver của phương thức không optional, nếu `name == "len"` và `args.is_empty() && named.is_empty()` trả trực tiếp `Value::Int` cho `str` (`chars().count()`, đúng Unicode scalar), `bytes`/`list`/`map`/`set` (`len()`); kiểu khác hoặc có đối số rơi về `builtin::method` cũ. Receiver vẫn eval đúng một lần, `charge(Builtin)` giữ trước đó; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Thêm test `st1625_len_nhanh_giu_ngu_nghia` kiểm `str` Unicode (`héllo` = 5), `bytes`, `list`, `map`.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.63.0` vs B=`v0.64.0`; log `/home/ps/vislogs/release-v0.64.0/ab-lenfast.log`.
- `showbench46` (stdout `29888890`): **`403 → 369 ms` (−8,44%)**; `listbench47` (`731224000`): **`108 → 108 ms` (0,00%)**; `opt-bench` (`38995450`): **`23 → 23 ms` (0,00%)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `.len()` có đối số hay phương thức khác; chưa cache literal; các non-goal `v0.63.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1625`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 12/12 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.64.0`.
