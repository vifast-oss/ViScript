<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.57.0` lên `v0.58.0` (bản phát hành 2026-12-26) — cấp phát sẵn bộ đệm cho nội suy chuỗi `HExpr::Interp`

> **Trạng thái**: **bản phát hành `v0.58.0`** (2026-12-26, `VD-1140`, `ST-1607`..`ST-1609`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.58.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.57.0`. Bản trước là `v0.57.0` (2026-12-26, `VD-1056`/`VD-1138`/`VD-1139`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Cấp phát sẵn bộ đệm `HExpr::Interp`** (`crates/vis-interp/src/interp/eval.rs`): trước đây `String::new()` rồi push từng mảnh khiến chuỗi nội suy nóng phải realloc nhiều lần; nay dùng `String::with_capacity` ước lượng `literal.len()+1` cho mỗi phần `Str` và 6 byte cho mỗi nút nội suy. Nội dung ghép, thứ tự đánh giá, `show_into`, `ExprSpec` và trap giữ nguyên; VM không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 11 cặp xen kẽ A=baseline `v0.57.0` vs B=refactor; log `/home/ps/vislogs/release-v0.58.0/ab-interpcap.log`.
- `listbench47` (stdout `731224000`): **`117 → 115 ms` (−1,71%)**; `showbench46` (stdout `29888890`): **`473 → 462 ms` (−2,33%)**; `opt-bench` (stdout `38995450`): **`25 → 25 ms` (0,00%)**; `mapbench` (stdout `15737616`): **`25 → 25 ms` (0,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu sâu hơn định dạng từng kiểu trong nội suy; chưa cache literal; chưa mở rộng đường nhanh khác; các non-goal `v0.57.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1607`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; workspace/cli_it PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.58.0`.
