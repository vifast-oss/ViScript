<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.71.0` lên `v0.72.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `set.add(v)`/`set.remove(v)` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.72.0`** (2026-12-26, `VD-1168`, `ST-1649`..`ST-1651`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.72.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.71.0`. Bản trước là `v0.71.0` (2026-12-26, `VD-1056`/`VD-1166`/`VD-1167`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `set.add(v)`/`set.remove(v)` một đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): helper `#[inline(never)] set_add_remove_nhanh`; trong `eval_call`, receiver `Value::Set(_)`, `args.len() == 1`, `named.is_empty()`, tên thuộc `add|remove`: eval đối số đúng một lần, nếu `gan` khớp `HExpr::Var` cùng `id` gọi `self.tach_o(id, &recv)` sau eval đối số (đúng thứ tự đường chuẩn), rồi `Rc::make_mut(&mut rc).insert(arg)` / `.remove(&arg)`, trả `Value::Set(rc)`. Trường hợp không gán (`let b = a.add(v)`/lời gọi độc lập) `gan = None`, `Rc::make_mut` tự CoW đúng ngữ nghĩa; sai arity/named/receiver khác rơi `builtin::method` cũ giữ trap — mirror fast path VM; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1649_set_add_remove_nhanh` kiểm CoW alias, `has`, trả về set mới khi không gán.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.71.0` vs B=`v0.72.0`; log `/home/ps/vislogs/release-v0.72.0/ab-setadd.log`.
- `setaddbench` (200.000 lần `s = s.add(i)`, stdout `200000`): **`41 → 37 ms` (−9,76%)**; `setrmbench` (200.000 cặp `add`+`remove`, stdout `0`): **`47 → 39 ms` (−17,02%)**; `pushbench` (`500000`): **`76 → 76 ms` (0,00%)**; `listbench47` (`731224000`): **`111 → 110 ms` (−0,90%, 1 ms)**; `showbench46` (`29888890`): **`357 → 362 ms` (+1,40%, 5 ms — layout, báo cáo thật)**; `opt-bench` (`38995450`): **`23 → 23 ms` (0,00%)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `map.insert/remove/merge`, `set.union/intersect/diff` đã có từ `v0.69.0`, hay `set.add/remove` nhiều đối số/named; `showbench46` +1,40% (5 ms layout) do layout — báo cáo thật; các non-goal `v0.71.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1649`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 19/19 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.72.0`.
