<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.69.0` lên `v0.70.0` (bản chuẩn bị phát hành 2026-12-26) — pool `Vec` tạm cho `call_hfn_than`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.70.0`** (2026-12-26, `VD-1164`, `ST-1643`..`ST-1645`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.70.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.69.0`. Bản trước là `v0.69.0` (2026-12-26, `VD-1056`/`VD-1162`/`VD-1163`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Pool `Vec` tạm cho `call_hfn_than`** (`crates/vis-interp/src/interp.rs`, `crates/vis-interp/src/interp/goi_ham.rs`): thêm hai pool cuối `Interp` (`truoc_pool: Vec<Vec<u32>>`, `old_pool: Vec<Vec<(u32, Option<Value>)>>`) để tái dùng bộ nhớ tạm khi gọi hàm tên. Mỗi lời gọi không còn cấp phát `Vec` `old` mới hay dựng `HashSet<u32>` (băm SipHash) `truoc` mới: `old` lấy từ pool (setup lỗi vẫn khôi phục tham số và trả `old` về pool), `truoc` là `Vec<u32>` quét tuyến tính với **cùng tập khoá giữ** (`consts` hoặc `truoc`) như trước, sau khôi phục tham số trả cả hai buffer đã clear về pool; lời gọi lồng nhau tự lấy buffer khác trong pool. Đặt cuối struct để không đổi offset các trường nóng; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1643_pool_goi_ham_don_bien_cuc_bo` (đệ quy + không rò biến cục bộ `rieng` trong env); giữ toàn bộ test cũ.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.69.0` vs B=`v0.70.0`; log `/home/ps/vislogs/release-v0.70.0/ab-callpool.log`.
- `callbench` (1.000.000 lời gọi `cong(tong, i)`, stdout `499999500000`): **`402 → 307 ms` (−23,63%)**; `listbench47` (`731224000`): **`108 → 108 ms` (0,00%)**; `showbench46` (`29888890`): **`356 → 361 ms` (+1,40%, 5 ms — nhiễu/layout, báo cáo thật)**; `opt-bench` (`38995450`): **`23 → 23 ms` (0,00%)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa gom pool cho `eval_args`/closure hay các đường khác; `showbench46` +1,40% (5 ms) do layout — báo cáo thật; các non-goal `v0.69.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1643`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 17/17 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.70.0`.
