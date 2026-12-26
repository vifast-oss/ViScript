<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-091 — Ước lượng sức chứa O(1) cho nội suy chuỗi `HExpr::Interp` (`v0.60.0`)

- **Trạng thái:** chấp nhận (`VD-1144`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/eval.rs`, `ST-1613`..`ST-1615`

## 1. Bối cảnh

`v0.58.0` thêm `String::with_capacity` cho `HExpr::Interp` nhưng mỗi lần chạy lại **quét toàn bộ `parts`** để cộng `literal.len()+1`/6 byte — O(số phần) mỗi chuỗi nội suy nóng. Với `showbench46` (2,5 triệu chuỗi nội suy), vòng quét này là chi phí đáng kể so với chính việc ghép chuỗi.

## 2. Quyết định

- Đổi ước lượng thành O(1): `String::with_capacity(parts.len() * 8)`. Vẫn một lần cấp phát, không quét `parts`; nội dung ghép, thứ tự đánh giá, `show_into`, `ExprSpec`, trap giữ nguyên. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 2`, 11 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `116 → 117 ms` (**+0,86%**, nhiễu layout — benchmark không dùng nội suy); `showbench46` `472 → 428 ms` (**−9,32%**); `opt-bench` `24 → 24 ms` (**0,00%**); `mapbench` `23 → 23 ms` (**0,00%**). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.60.0/ab-interpcap2.log`.

## 4. Hệ quả

- Bỏ vòng quét `parts` mỗi chuỗi nội suy; showbench46 −9,32%; giữ một lần cấp phát. Tài liệu: `docs/vi/nang-cap-0.59-len-0.60.md` (ST-1614).
