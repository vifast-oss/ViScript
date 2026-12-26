<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.54.0` lên `v0.55.0` (bản chuẩn bị phát hành 2026-12-26) — bỏ `charge` khi ngân sách tắt

> **Trạng thái**: **bản chuẩn bị phát hành `v0.55.0`** (2026-12-26, `VD-1134`, `ST-1598`..`ST-1600`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.55.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.54.0`. Bản phát hành công khai trước là `v0.54.0` (2026-12-26, `VD-1056`/`VD-1132`/`VD-1133`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Chụp trạng thái ngân sách vào `Interp`** (`crates/vis-runtime/src/rt/fee.rs`, `crates/vis-interp/src/interp.rs`, `frame/core.rs`): thêm `fee::budget_enabled()` (`#[inline]`); `Interp::new` chụp `budget_on` sau `bat_dau_phien`; `Interp::charge` trả `None` ngay khi `!self.budget_on && self.worker_budget.is_none()`, không gọi `fee::charge`/thread-local `BUDGET_ON` mỗi nút/stmt.
- Giữ nguyên nhánh worker lease (`worker_budget`) và test-hook bật ngân sách (`enable_for_test` trước khi tạo Interp); VM không đổi; ngữ nghĩa/budget/trap giữ nguyên 100%; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 11 cặp xen kẽ A=baseline `v0.54.0` vs B=refactor; log `/home/ps/vislogs/release-v0.55.0/ab-budgetflag.log`.
- `listbench47` (stdout `731224000`): median **`129 → 126 ms` (−2,33%)**; `showbench46` (stdout `29888890`): **`532 → 518 ms` (−2,63%)**; `opt-bench`/`mapbench` 0,00%.
- stdout khớp A/B mọi lượt. **Trung thực**: cải thiện tập trung khi ngân sách tắt; micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa tối ưu nhánh ngân sách bật/worker lease; chưa cache literal (`lit_cache` bị loại ở v0.54.0 do lệch `diag_cmp`); chưa mở rộng đường nhanh khác.
- Các non-goal còn lại của `v0.54.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1598`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; test ngân sách/test-hook và `cli_it` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.55.0`; ghi trong báo cáo R245 và journal.
