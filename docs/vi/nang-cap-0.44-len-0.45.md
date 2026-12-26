<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.44.0` lên `v0.45.0` (bản phát hành 2026-12-26) — kiến trúc & hiệu năng nội suy

> **Trạng thái**: **bản phát hành `v0.45.0`** (2026-12-26, `VD-1114`, `ST-1568`..`ST-1570`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.45.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.44.0`. Bản phát hành công khai trước là `v0.44.0` (2026-12-26, `VD-1056`/`VD-1112`/`VD-1113`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- Công khai `Value::show_into(&self, out: &mut String)` trong `vis-core` (cùng một hàm ST-960 đã ghi trực tiếp `Show` vào buffer đích; không đổi định dạng Show).
- `crates/vis-interp/src/frame/proc_expr.rs`: `Work::InterpParts`/`InterpPartVal` nối trực tiếp `push_str`/`show_into` vào buffer tích luỹ thay cho `format!("{out}{s}")`/`format!("{out}{piece}")` mỗi mảnh (bỏ cấp phát + sao chép lại buffer).
- `crates/vis-interp/src/interp/eval.rs`: đường synchronous dùng `v.show_into(&mut out)` thay `out.push_str(&v.show())`.
- Giữ nguyên 100% semantics: `InterpPart::Str`/`Expr`/`ExprSpec` (spec vẫn qua `dinh_dang`), thứ tự ghép, trap/lỗi, `Show` byte-identical; VM `fast_interp` không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget` trên vòng 2.000.000 `let s = "k{i}"` (stdout `14888890`), 5 cặp xen kẽ A=baseline `v0.44.0` vs B=refactor; log `/home/ps/vislogs/release-v0.45.0/ab-interp.log`.
- Kết quả median: **interp `567 → 530 ms` (−6,53%)**; stdout khớp `14888890` mọi lượt. VM không đi qua đường nội suy này (giữ `fast_interp` riêng).
- **Trung thực**: micro-benchmark một vòng nội suy chuỗi; không đại diện mọi workload, không hứa hẹn cải thiện mọi chương trình.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor VM dispatch/JSON/map/stream khác trong bản này.
- Các non-goal còn lại của `v0.44.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1568`)

- `cargo fmt --check` PASS; `cargo test -p vis-core --lib` 207/207 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.45.0`; ghi trong báo cáo R235 và journal.
