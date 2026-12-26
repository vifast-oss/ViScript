<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.50.0` lên `v0.51.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng đường nhanh `assign_depth`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.51.0`** (2026-12-26, `VD-1126`, `ST-1586`..`ST-1588`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.51.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.50.0`. Bản phát hành công khai trước là `v0.50.0` (2026-12-26, `VD-1056`/`VD-1124`/`VD-1125`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `assign_depth` cho gán phần tử `xs[i] = v`** (`crates/vis-interp/src/interp/stmt.rs`): nhánh gán `HExpr::Index` có gốc `Var(id)` lấy `dep = opt_depth_ty(el)` trực tiếp nếu `sym_ty[id] == Type::List(el)`, `opt_depth_ty(v)` nếu `Type::Map(_, v)`; mọi trường hợp khác (không annot, bản ghi runtime, biểu thức gốc phức tạp) giữ nguyên `self.assign_depth(target, &cu)` → `expr_ty`/`infer_ty`.
- Bỏ chi phí `infer_ty` đệ quy + clone `Type` lặp lại mỗi vòng cho `xs[i] = v` khi kiểu đã biết; ngữ nghĩa nâng `Option`/trap/ghi ô giữ nguyên 100%, VM không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.50.0` vs B=refactor; log `/home/ps/vislogs/release-v0.51.0/ab-depth-fast.log`.
- `listbench47` (stdout `731224000`): median **`167 → 152 ms` (−8,98%)**; `showbench46` `536 → 535 ms` (−0,19%, nhiễu — không tuyên bố); `opt-bench` `30 → 30 ms` (0,00%); `mapbench` `27 → 27 ms` (0,00%).
- stdout khớp A/B mọi lượt. **Trung thực**: cải thiện tập trung ở vòng gán `list[i]`; micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh cho trường/đường phức tạp/JSON parser/map/stream khác.
- Các non-goal còn lại của `v0.50.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1586`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.51.0`; ghi trong báo cáo R241 và journal.
