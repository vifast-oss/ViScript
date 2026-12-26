<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.47.0` lên `v0.48.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng fast-path ngân sách tắt

> **Trạng thái**: **bản chuẩn bị phát hành `v0.48.0`** (2026-12-26, `VD-1120`, `ST-1577`..`ST-1579`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.48.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.47.0`. Bản phát hành công khai trước là `v0.47.0` (2026-12-26, `VD-1056`/`VD-1118`/`VD-1119`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Fast-path ngân sách tắt** (`crates/vis-runtime/src/rt/fee.rs`): thêm `thread_local! BUDGET_ON: Cell<bool>` làm bản sao nhanh `Budget.enabled`, đồng bộ tại mọi điểm đổi trạng thái (`bat_dau_phien` nhánh unlimited/reset, `tat_ngan_sach_phien_for_test`, `enable_for_test`, `disable_for_test`, `enable_measure_for_test`). `fee::charge` kiểm `BUDGET_ON` trước: tắt ⇒ trả `None` ngay không `borrow_mut`; bật ⇒ giữ nguyên 100% luật ngân sách/quota/trace/trap `VS0510`.
- **`#[inline]`** cho `fee::charge` và `Interp::charge` (`crates/vis-interp/src/frame/core.rs`), giảm call overhead trên đường nóng interpreter.
- Giữ nguyên 100% semantics/API/ABI/format, 0 `unsafe`, 0 dependency mới; ghim `rusqlite =0.37.0`.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.47.0` vs B=refactor; log `/home/ps/vislogs/release-v0.48.0/ab-charge-fast.log`.
- `listbench47` (stdout `731224000`): median **`220 → 189 ms` (−14,09%)**; `showbench46` (stdout `29888890`): **`671 → 582 ms` (−13,26%)**; `opt-bench` (stdout `38995450`): **`39 → 34 ms` (−12,82%)**.
- Kiểm thêm 3 cặp ngân sách mặc định (không `--unlimited-budget`): `listbench47` `227 → 225 ms` (−0,88%), `showbench46` `667 → 660 ms` (−1,05%) — không hồi quy; không tuyên bố mạnh hơn nhiễu.
- **Trung thực**: cải thiện rõ nằm ở đường ngân sách tắt (`--unlimited-budget`/test-hook tắt); đường ngân sách bật giữ nguyên semantics và chỉ thêm một kiểm tra `Cell` nhỏ. Micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; không tối ưu thêm đường ngân sách bật; chưa đổi fns/tags/sym_ty/JSON parser/map/stream khác trong bản này.
- Các non-goal còn lại của `v0.47.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1577`)

- `cargo fmt --check` PASS; `cargo test -p vis-runtime --lib` 500/500 PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.48.0`; ghi trong báo cáo R238 và journal.
