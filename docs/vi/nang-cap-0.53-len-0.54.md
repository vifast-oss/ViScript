<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.53.0` lên `v0.54.0` (bản chuẩn bị phát hành 2026-12-26) — cache literal vô hướng + đường nhanh `x = x + rhs`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.54.0`** (2026-12-26, `VD-1132`, `ST-1595`..`ST-1597`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.54.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.53.0`. Bản phát hành công khai trước là `v0.53.0` (2026-12-26, `VD-1056`/`VD-1130`/`VD-1131`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Cache literal vô hướng trong `Interp`** (`crates/vis-interp/src/interp.rs`, `interp/eval.rs`): thêm `lit_cache: FnvMap<usize, Value>` khoá theo địa chỉ `HExpr::Lit` ổn định trong HIR; literal `Int`/`Float`/`Bool`/`Char`/`Size`/`Duration`/`Percent` giải mã một lần rồi tái dùng; literal `Str`/`Bytes`/`Path` vẫn giải mã mỗi lần để tránh clone sâu.
- **Đường nhanh `x = x + rhs`** (`crates/vis-interp/src/interp/stmt.rs`): trong fast path `HStmt::Assign` `Var(id)` `Set` không `Opt`/RHS `Call`, nhận dạng `value = Bin Add(Var(id), rhs)`; giữ đúng thứ tự `vao_expr(Bin)` → `vao_expr(lhs Var)` → nạp ô → eval RHS → cộng `checked_add` (tràn/rơi kiểu về `builtin::bin`) → charge `Assign` → `kiem_ghi_duoc` → chèn → `ghi_ngoai`; bỏ một lần tra env/clone.
- Ngữ nghĩa/VM/trap/budget giữ nguyên 100%; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 11 cặp xen kẽ A=baseline `v0.53.0` vs B=refactor; log `/home/ps/vislogs/release-v0.54.0/ab-lit-add.log`.
- `listbench47` (stdout `731224000`): median **`132 → 126 ms` (−4,55%)**; `showbench46` `521 → 515 ms` (−1,15%, biến động lớn — không tuyên bố); `opt-bench`/`mapbench` 0,00%.
- stdout khớp A/B mọi lượt. **Trung thực**: cải thiện tập trung ở literal vô hướng và `x = x + rhs`; micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal chuỗi/bytes/path; chưa mở rộng đường nhanh cho `-`/`*`/`Div`/`Rem`/float/percent/field/map/stream khác.
- Các non-goal còn lại của `v0.53.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1595`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.54.0`; ghi trong báo cáo R244 và journal.
