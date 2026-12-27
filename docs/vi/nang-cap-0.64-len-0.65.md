<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.64.0` lên `v0.65.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `map.get(k)`/`map.has(k)` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.65.0`** (2026-12-26, `VD-1154`, `ST-1628`..`ST-1630`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.65.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.64.0`. Bản trước là `v0.64.0` (2026-12-26, `VD-1056`/`VD-1152`/`VD-1153`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `map.get(k)`/`map.has(k)` một đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): thêm helper `#[inline(never)] map_get_has_nhanh`; trong `eval_call`, sau eval receiver, nếu receiver là `Value::Map`, tên `"get"`/`"has"`, `args.len() == 1` và không named: eval khoá đúng một lần, trả `Value::opt(kv.get(&k).cloned())` hoặc `Value::Bool(kv.contains_key(&k))`; sai số đối số/có named/kiểu khác rơi về `builtin::method` cũ. Tách helper khỏi thân `eval_call` để hạn chế ảnh hưởng đường `.len()`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Thêm test `st1628_map_get_has_nhanh` kiểm `Some`/`None` và `true`/`false` kể cả khoá thiếu.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.64.0` vs B=`v0.65.0`; log `/home/ps/vislogs/release-v0.65.0/ab-mapget2.log`.
- `opt-bench` (stdout `38995450`): **`24 → 23 ms` (−4,17%)**; `listbench47` (`731224000`): **`107 → 107 ms` (0,00%)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**; `showbench46` (`29888890`): **`365 → 368 ms` (+0,82%, 3 ms — báo cáo trung thực, helper giảm từ +1,92% xuống +0,82%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `map.keys/values/entries` hay method khác; chưa cache literal; các non-goal `v0.64.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1628`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 13/13 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.65.0`.
