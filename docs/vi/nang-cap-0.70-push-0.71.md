<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.70.0` lên `v0.71.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `list.push(v)` một đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.71.0`** (2026-12-26, `VD-1166`, `ST-1646`..`ST-1648`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.71.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.70.0`. Bản trước là `v0.70.0` (2026-12-26, `VD-1056`/`VD-1164`/`VD-1165`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `list.push(v)` một đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): helper `#[inline(never)] list_push_nhanh`; trong `eval_call` nhánh `name == "push"` sau khi tính `push_depth`, nếu `push_depth == 0`, `args.len() == 1`, `named.is_empty()` và receiver `Value::List(_)`: eval đối số đúng một lần, `Rc::make_mut(rc).push(arg)` (CoW đúng ngữ nghĩa), giữ writeback `var` độc lập y hệt (`push_cau_lenh`/`mutable`/`HExpr::Var`) rồi trả `Value::List`; fallback `builtin::method` cũ cho `push_depth > 0` (lift Optional), sai arity/named hoặc receiver khác. Bỏ `builtin::method` + `Rc::unwrap_or_clone` + dựng `Rc`/`Vec` mới mỗi lần push — mirror fast path VM; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1646_list_push_nhanh` kiểm CoW alias và writeback `var` độc lập/biểu thức.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.70.0` vs B=`v0.71.0`; log `/home/ps/vislogs/release-v0.71.0/ab-listpush.log`.
- `pushbench` (500.000 lần `xs.push(i)`, stdout `500000`): **`94 → 77 ms` (−18,09%)**; `listbench47` (`731224000`): **`108 → 106 ms` (−1,85%, 2 ms)**; `showbench46` (`29888890`): **`361 → 358 ms` (−0,83%, 3 ms)**; `opt-bench` (`38995450`): **`24 → 24 ms` (0,00%)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**; `callbench` (`499999500000`): **`315 → 326 ms` (+3,49%, 11 ms — layout/bimodal, báo cáo thật)**; rerun 21 cặp callbench: `305 → 306 ms` (+0,33%, trong nhiễu, log `ab-listpush-callbench-rerun.log`). stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `set.add/remove`, `map.insert` hay `list.push` nhiều đối số/optional (`push_depth > 0` vẫn đường cũ); `callbench` +3,49% (11 ms layout/bimodal, báo cáo thật; rerun +0,33%); các non-goal `v0.70.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1646`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 18/18 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.71.0`.
