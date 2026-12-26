<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.55.0` lên `v0.56.0` (bản chuẩn bị phát hành 2026-12-26) — tách `charge` thành fast path inline + `charge_cham`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.56.0`** (2026-12-26, `VD-1136`, `ST-1601`..`ST-1603`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.56.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.55.0`. Bản trước là `v0.55.0` (2026-12-26, `VD-1056`/`VD-1134`/`VD-1135`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Tách `Interp::charge`** (`crates/vis-interp/src/frame/core.rs`): wrapper `#[inline]` chỉ kiểm `!self.budget_on && self.worker_budget.is_none()` rồi trả `None`; nhánh còn lại gọi `charge_cham(kind, span)` (`#[inline(never)]`) giữ nguyên logic worker lease/`fee::charge`/trap ngân sách. Nhờ thân fast path đủ nhỏ để inline tại call-site, bỏ hẳn lời gọi hàm mỗi nút/stmt khi ngân sách tắt.
- Giữ nguyên semantics/VM/trap/budget; nhánh bật ngân sách/worker lease/test-hook đi `charge_cham` như cũ; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 11 cặp xen kẽ A=baseline `v0.55.0` vs B=refactor; log `/home/ps/vislogs/release-v0.56.0/ab-chargesplit.log`.
- `listbench47` (stdout `731224000`): **`126 → 120 ms` (−4,76%)**; `showbench46` **`546 → 511 ms` (−6,41%)**; `opt-bench` **`31 → 29 ms` (−6,45%)**; `mapbench` **`27 → 25 ms` (−7,41%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; không tối ưu thêm nhánh ngân sách bật/worker; chưa cache literal; chưa mở rộng đường nhanh khác; các non-goal `v0.55.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1601`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; workspace/cli_it PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.56.0`.
