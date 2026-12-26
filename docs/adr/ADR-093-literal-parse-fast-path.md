<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-093 — Đường nhanh đọc literal số nguyên thập phân + bỏ cấp phát float không `_` (`v0.62.0`)

- **Trạng thái:** chấp nhận (`VD-1148`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-runtime/src/lit.rs`, `ST-1619`..`ST-1621`

## 1. Bối cảnh

Mỗi lần interpreter/VM đọc literal nguyên (`lit_value`, `LitKind::Int`) đều gọi `parse_int_lit` → `decode_signed_int` (xử lý dấu, tiền tố, dấu gạch dưới, kiểm tràn) dù đa số literal là số thập phân dương ngắn. Với `LitKind::Float`, `lit.text.replace('_', "")` cấp phát `String` mới ngay cả khi literal không có `_`. Các lệnh literal nằm trong vòng lặp nóng (`opt-bench`, `mapbench`, `listbench47`).

## 2. Quyết định

- Thêm `parse_decimal_fast(&str) -> Option<i64>` nội bộ trong `crates/vis-runtime/src/lit.rs`: chỉ nhận chuỗi ASCII toàn chữ số, độ dài `1..=18` (giá trị tối đa `999_999_999_999_999_999 < i64::MAX`, cộng dồn bằng `u64` không tràn). Mọi trường hợp khác (rỗng, dài hơn 18, có dấu/`_`/tiền tố/không phải chữ số) trả `None` để rơi về đúng `parse_int_lit` cũ, giữ nguyên thông điệp lỗi.
- `LitKind::Float`: chỉ gọi `replace('_', "")` khi chuỗi thật sự chứa `_`; còn lại parse trực tiếp `&lit.text` (không cấp phát chuỗi tạm), kết quả và thông điệp lỗi giữ nguyên.
- Không đổi API/ABI/format, semantics hay đường lỗi; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `108 → 107 ms` (**−0,93%**); `showbench46` (`29888890`): `429 → 427 ms` (**−0,47%**); `opt-bench` (`38995450`): `24 → 23 ms` (**−4,17%**); `mapbench` (`15737616`): `24 → 22 ms` (**−8,33%**). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.62.0/ab-litfast.log`.

## 4. Hệ quả

- Bỏ parse tổng quát + dấu kiểm tràn cho literal thập phân ngắn phổ biến và bỏ cấp phát `String` tạm cho float không `_`; opt-bench −4,17%, mapbench −8,33%, list/show giảm nhẹ; khả năng tương thích giữ nguyên nhờ fallback. Tài liệu: `docs/vi/nang-cap-0.61-len-0.62.md` (ST-1620).
