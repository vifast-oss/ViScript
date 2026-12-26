<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.59.0` lên `v0.60.0` (bản phát hành 2026-12-26) — ước lượng sức chứa O(1) cho nội suy chuỗi `HExpr::Interp`

> **Trạng thái**: **bản phát hành `v0.60.0`** (2026-12-26, `VD-1144`, `ST-1613`..`ST-1615`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.60.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.59.0`. Bản trước là `v0.59.0` (2026-12-26, `VD-1056`/`VD-1142`/`VD-1143`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Ước lượng sức chứa O(1)** (`crates/vis-interp/src/interp/eval.rs`): `v0.58.0` thêm `String::with_capacity` nhưng quét toàn bộ `parts` mỗi lần chạy để cộng `literal.len()+1`/6 byte; nay dùng `String::with_capacity(parts.len() * 8)` — O(1), không quét `parts`, vẫn một lần cấp phát. Nội dung ghép, thứ tự đánh giá, `show_into`, `ExprSpec`, trap giữ nguyên; VM không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 11 cặp xen kẽ A=baseline `v0.59.0` vs B=refactor; log `/home/ps/vislogs/release-v0.60.0/ab-interpcap2.log`.
- `listbench47` (stdout `731224000`): **`116 → 117 ms` (+0,86%, nhiễu layout)**, `showbench46` (stdout `29888890`): **`472 → 428 ms` (−9,32%)**; `opt-bench`/`mapbench`: **0,00%**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu sâu hơn định dạng từng kiểu trong nội suy; chưa cache literal; chưa mở rộng đường nhanh khác; các non-goal `v0.59.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1613`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; workspace/cli_it PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.60.0`.
