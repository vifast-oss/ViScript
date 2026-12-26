<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-076 — Nội suy chuỗi ghi trực tiếp vào buffer (`show_into`) (`v0.45.0`)

- **Trạng thái:** chấp nhận (`VD-1114`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-core/src/value/show_eq.rs`, `crates/vis-interp/src/frame/proc_expr.rs`, `crates/vis-interp/src/interp/eval.rs`, `ST-1568`..`ST-1570`

## 1. Bối cảnh

`Value::show_into` (ST-960) đã ghi trực tiếp `Show` vào buffer đích nhưng còn private; đường nội suy chuỗi của interpreter tạo `String` tạm mỗi mảnh biểu thức (`v.show()`) và ở frame dùng `format!("{out}{s}")` mỗi mảnh (cấp phát + sao chép lại toàn bộ buffer tích luỹ). Với vòng lặp nội suy `"k{i}"` hàng trăm nghìn lượt, đây là chi phí cấp phát/không cần thiết.

## 2. Quyết định

- Công khai `Value::show_into(&self, out: &mut String)` (cùng `vis-core`, không đổi API std, không đổi định dạng Show).
- Interpreter đường frame (`Work::InterpParts`/`InterpPartVal`) nối trực tiếp vào `out` bằng `push_str`/`show_into` thay cho `format!("{out}{piece}")`; đường synchronous eval (`interp/eval.rs`) dùng `v.show_into(&mut out)` thay `out.push_str(&v.show())`.
- Giữ nguyên 100% semantics: `InterpPart::Str`/`Expr`/`ExprSpec` (spec vẫn qua `dinh_dang`), thứ tự ghép, lỗi/trap, `Show` byte-identical; VM `fast_interp` không đổi.
- Không đổi API/ABI/format (`API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, 0 dep mới, ghim `rusqlite =0.37.0`).
- Đo A/B binary release (`taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget` trên vòng 2.000.000 `let s = "k{i}"`, stdout `14888890`, 5 cặp xen kẽ): median interp `567 → 530 ms` (−6,53%), stdout khớp mọi lượt; VM không đổi đường nội suy.

## 3. Hệ quả

- Giảm cấp phát tạm và tránh chép lại buffer tích luỹ ở nội suy interpreter; hành vi giữ nguyên (test interp≡VM, corpus Show byte-exact).
- Tài liệu: upgrade guide `docs/vi/nang-cap-0.44-len-0.45.md`, CHANGELOG/COMPATIBILITY/SPEC/README 5 ngữ.
