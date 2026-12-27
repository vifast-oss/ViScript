<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.62.0` lên `v0.63.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh gán ghép `x += rhs` trên biến đơn

> **Trạng thái**: **bản chuẩn bị phát hành `v0.63.0`** (2026-12-26, `VD-1150`, `ST-1622`..`ST-1624`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.63.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.62.0`. Bản trước là `v0.62.0` (2026-12-26, `VD-1056`/`VD-1148`/`VD-1149`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh gán ghép `x += rhs` trên biến `var` đơn** (`crates/vis-interp/src/interp/stmt.rs`): trong `HStmt::Assign`, với `AssignOp::Add` và đích `HExpr::Var { sym: Some(id), .. }`, giữ đúng thứ tự: kiểm ô tồn tại (`t0566`) → eval RHS → cộng `(Int, Int)` bằng `checked_add` (tràn hoặc khác kiểu rơi `builtin::bin(BinOp::Add, …)` giữ nguyên trap) → `charge(Assign)` → `kiem_ghi_duoc` (`t0029` cho `let`) → ghi ô + `ghi_ngoai`. Bỏ dispatch `lvalue_get`/`lvalue_set`. Đường `s += …` chuỗi và `x = x + rhs` hiện có giữ nguyên; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Thêm test `cong_gan_bien_don_dung_ngu_nghia` kiểm int, chuỗi, thiếu ô (`t0566`) và `let` bất biến (`t0029`).

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.62.0` vs B=`v0.63.0`; log `/home/ps/vislogs/release-v0.63.0/ab-addassign.log`.
- `showbench46` (stdout `29888890`): **`416 → 397 ms` (−4,57%)**; `mapbench` (`15737616`): **`22 → 19 ms` (−13,64%)**; `opt-bench` (`38995450`): **`23 → 23 ms` (0,00%)**; `listbench47` (`731224000`): **`107 → 108 ms` (+0,93%, độ phân giải 1 ms, không dùng `x +=` biến đơn)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `-=`/`*=`/`/=`/`%=` trên biến đơn (giữ đường tổng quát); chưa cache literal; các non-goal `v0.62.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1622`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 11/11 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.63.0`.
