<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-082 — Đường nhanh `assign_depth` cho gán phần tử `xs[i] = v` (`v0.51.0`)

- **Trạng thái:** chấp nhận (`VD-1126`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/stmt.rs`, `ST-1586`..`ST-1588`

## 1. Bối cảnh

Mỗi câu lệnh `xs[i] = v` trong interpreter gọi `assign_depth(target, &cu)` → `expr_ty` → `infer_ty` đệ quy + clone `Type` chỉ để biết đích có bao nhiêu lớp `Option` cần nâng vế phải; với `xs: list[T]`/`map[K,V]` có annotation sẵn trong `sym_ty`, thông tin này tra trực tiếp O(1) là đủ. Hồ sơ và A/B cho thấy đây là chi phí đáng kể trên vòng lặp ghi list.

## 2. Quyết định

- Trong nhánh gán `HExpr::Index { base: Var(id), .. }` của `Interp::exec_stmt`, lấy `dep = opt_depth_ty(el)` nếu `sym_ty[id] == Type::List(el)`, `opt_depth_ty(v)` nếu `Type::Map(_, v)`; mọi trường hợp khác giữ nguyên `self.assign_depth(target, &cu)` (kể cả fallback bản ghi runtime/không annot).
- 0 đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 5 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `167 → 152 ms` (**−8,98%**); `showbench46` `536 → 535 ms` (−0,19%, nhiễu — không tuyên bố); `opt-bench` `30 → 30 ms` (0,00%); `mapbench` `27 → 27 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.51.0/ab-depth-fast.log`.

## 4. Hệ quả

- Giảm chi phí suy kiểu lặp lại mỗi lần gán `xs[i] = v` có kiểu list/map đã annot; hành vi/trap giữ nguyên. Tài liệu: upgrade guide `docs/vi/nang-cap-0.50-len-0.51.md` (ST-1587).
