<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-089 — Cấp phát sẵn bộ đệm cho nội suy chuỗi `HExpr::Interp` (`v0.58.0`)

- **Trạng thái:** chấp nhận (`VD-1140`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/eval.rs`, `ST-1607`..`ST-1609`

## 1. Bối cảnh

`HExpr::Interp` tạo `String::new()` rồi push từng mảnh; chuỗi nội suy nóng phải cấp phát/tăng bộ đệm nhiều lần (8→16→32 byte) dù độ dài xấp xỉ đã biết từ các phần literal và số nút nội suy.

## 2. Quyết định

- Dùng `String::with_capacity` với ước lượng `parts.iter().map(|p| match p { Str(t) => t.len() + 1, _ => 6 }).sum()`; nội dung ghép, thứ tự đánh giá, `show_into`/`ExprSpec`/trap giữ nguyên. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `117 → 115 ms` (**−1,71%**); `showbench46` `473 → 462 ms` (**−2,33%**); `opt-bench` `25 → 25 ms` (**0,00%**); `mapbench` `25 → 25 ms` (**0,00%**). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.58.0/ab-interpcap.log`.

## 4. Hệ quả

- Giảm realloc trong chuỗi nội suy nóng (showbench46 −2,33%); chi phí ước lượng nhỏ, không đổi hành vi. Tài liệu: `docs/vi/nang-cap-0.57-len-0.58.md` (ST-1608).
