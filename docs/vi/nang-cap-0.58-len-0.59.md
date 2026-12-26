<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.58.0` lên `v0.59.0` (bản phát hành 2026-12-26) — đường nhanh so sánh `int op int` và `%` không âm trong `HExpr::Bin`

> **Trạng thái**: **bản phát hành `v0.59.0`** (2026-12-26, `VD-1142`, `ST-1610`..`ST-1612`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.59.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.58.0`. Bản trước là `v0.58.0` (2026-12-26, `VD-1056`/`VD-1140`/`VD-1141`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `int op int` trong `HExpr::Bin`** (`crates/vis-interp/src/interp/eval.rs`): khi cả hai vế là `Int`, trả `Value::Bool` trực tiếp cho `Eq`/`Ne`/`Lt`/`Le`/`Gt`/`Ge` (cùng ngữ nghĩa `builtin::bin`) và `%` với số bị chia `>= 0`, số chia `> 0` dùng `checked_rem` (khớp `rem_euclid` vì dư cùng dấu số chia). Số âm/0/chia 0 rơi về `builtin::bin` giữ nguyên trap; VM không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 11 cặp xen kẽ A=baseline `v0.58.0` vs B=refactor; log `/home/ps/vislogs/release-v0.59.0/ab-intcmp-rem.log`.
- `listbench47` (stdout `731224000`): **`116 → 116 ms` (0,00%)**; `showbench46` (stdout `29888890`): **`461 → 460 ms` (−0,22%)**; `opt-bench` (stdout `38995450`): **`25 → 24 ms` (−4,00%)**; `mapbench` (stdout `15737616`): **`25 → 23 ms` (−8,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa fast path `int op int` cho `/`, `//`, `**`; chưa tối ưu float/string khác; các non-goal `v0.58.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1610`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; workspace/cli_it PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.59.0`.
