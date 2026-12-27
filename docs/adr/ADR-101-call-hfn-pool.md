<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-101 — Pool `Vec` tạm cho `call_hfn_than` (bỏ `HashSet` SipHash mỗi lời gọi hàm tên) (`v0.70.0`)

- **Trạng thái:** chấp nhận (`VD-1164`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp.rs`, `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1643`..`ST-1645`

## 1. Bối cảnh

Mỗi lời gọi hàm tên trong interpreter (`call_hfn_than`) đang: (a) cấp phát `Vec` mới cho `old` (giá trị tham số cũ), (b) dựng `std::collections::HashSet<u32>` mới (băm SipHash) gom toàn bộ khoá `env` trước khi chạy thân, rồi (c) `env.retain` với `HashSet::contains`. Trong vòng lặp gọi hàm nóng (hàng triệu lời gọi), đây là hai cấp phát + băm SipHash mỗi lời gọi dù `env` nhỏ; đây là chi phí thiết lập khung, không phải công việc của chương trình.

## 2. Quyết định

- Thêm hai pool tái dùng vào cuối `Interp` (không đổi offset các trường nóng phía trước): `truoc_pool: Vec<Vec<u32>>` và `old_pool: Vec<Vec<(u32, Option<Value>)>>`.
- Trong `call_hfn_than`: lấy `old` từ `old_pool` (clear rồi dùng; setup lỗi vẫn khôi phục tham số và trả `old` về pool), lấy `truoc` từ `truoc_pool`, gom khoá env vào `Vec<u32>` (thay `HashSet` SipHash), sau thân `retain(|k,_| consts.contains_key(k) || truoc.contains(k))` — cùng tập khoá được giữ như trước; khôi phục tham số xong trả cả hai `Vec` đã clear về pool. Lời gọi lồng nhau tự lấy buffer khác trong pool (pool phình tới độ sâu gọi tối đa, không rò rỉ vô hạn). Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `callbench` (1.000.000 lời gọi `cong(tong, i)`, stdout `499999500000`): `402 → 307 ms` (**−23,63%**); `listbench47`: `108 → 108 ms` (0,00%); `showbench46`: `356 → 361 ms` (+1,40%, 5 ms — nhiễu/layout, báo cáo thật); `opt-bench`: `23 → 23 ms` (0,00%); `mapbench`: `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.70.0/ab-callpool.log`.

## 4. Hệ quả

- Bỏ hai cấp phát + băm SipHash mỗi lời gọi hàm tên; test mới `st1643_pool_goi_ham_don_bien_cuc_bo` xác nhận đệ quy + không rò biến cục bộ `rieng` trong env; `vis-interp --lib` 17/17 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.69-pool-0.70.md` (ST-1644).
