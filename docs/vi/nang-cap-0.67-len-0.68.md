<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.67.0` lên `v0.68.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `set.has(k)` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.68.0`** (2026-12-26, `VD-1160`, `ST-1637`..`ST-1639`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.68.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.67.0`. Bản trước là `v0.67.0` (2026-12-26, `VD-1056`/`VD-1158`/`VD-1159`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `set.has(k)` một đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): thêm helper `#[inline(never)] set_has_nhanh`; trong `eval_call`, sau eval receiver, nếu receiver là `Value::Set` và `name == "has"` với `args.len() == 1`, không named: eval khoá đúng một lần rồi trả `Value::Bool(st.contains(&k))`, bỏ dispatch `builtin::method` + `Vec` đối số; kiểu khác/đối số khác rơi đường cũ — mirror fast path VM `try_fast_call_method`. VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1637_set_has_nhanh` kiểm khoá có (`true`) và không có (`false`) trong `Set`.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.67.0` vs B=`v0.68.0`; log `/home/ps/vislogs/release-v0.68.0/ab-sethas.log`.
- `sethasbench` (200.000 vòng `set.has` có/không khoá, stdout `200000`): **`51 → 49 ms` (−3,92%)**; `listbench47` (`731224000`): **`110 → 110 ms` (0,00%)**; `showbench46` (`29888890`): **`365 → 360 ms` (−1,37%, nhiễu/layout)**; `opt-bench` (`38995450`): **`23 → 23 ms` (0,00%)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `set.has` với số đối số/named khác hay phương thức khác; chưa cache literal; các non-goal `v0.67.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1637`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 15/15 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.68.0`.
