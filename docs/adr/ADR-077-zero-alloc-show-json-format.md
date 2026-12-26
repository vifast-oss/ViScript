<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-077 — Định dạng `Show`/JSON không cấp phát tạm (ghi trực tiếp buffer) (`v0.46.0`)

- **Trạng thái:** chấp nhận (`VD-1116`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-core/src/value/lit.rs`, `crates/vis-core/src/value/show_eq.rs`, `crates/vis-core/src/json/mod.rs`, `crates/vis-core/src/json/encode.rs`, `crates/vis-vm/src/vm/fast_ops.rs`, `ST-1571`..`ST-1573`

## 1. Bối cảnh

Sau `v0.45.0` (nội suy ghi trực tiếp buffer), `Value::show_into` vẫn còn tạo `String` tạm cho từng kiểu nguyên thuỷ: `show_float`/`show_percent` dùng `format!`, `show_size`/`show_duration` dùng `to_string`/`format!`, `show_bytes` cấp phát `format!("\\x{x:02x}")` **cho từng byte không in được**, `show_char` trả `String`; `fast_interp` của VM vẫn gọi `show_char`/`Value::show` tạm. Tương tự, `json/encode.rs::so_float` gọi `json::float_json(f) -> String`, tạo `String` tạm mỗi số thực (đôi khi 2 lần khi chuỗi dài > 96 B), dù bộ mã hoá đã có buffer đích `String`.

## 2. Quyết định

- Thêm các hàm ghi trực tiếp vào buffer đích trong `value::lit` (không đổi API std/ABI/format):
  - `ghi_so_u64`/`ghi_so_nguyen` dùng chung cho số nguyên, `size`, `duration`, `percent`.
  - `show_char_into`, `show_float_into`, `show_size_into`, `show_duration_into`, `show_percent_into`, `show_bytes_into`.
  - `Value::show_into` gọi các hàm `*_into` (giữ nguyên byte-exact mọi kiểu); `show_char` công khai vẫn giữ làm wrapper tương thích.
- Thêm `json::float_json_into(f, out)` ghi trực tiếp vào buffer đích bằng `write!` (cùng thuật toán: `Display`, > 96 B dùng `{:e}`, thêm `.0` khi thiếu dấu, không hữu hạn ⇒ `null`); `json::float_json` giữ làm wrapper; `Enc::so_float` gọi bản `_into`.
- VM `fast_interp`: nhánh `Char` gọi `show_char_into`, nhánh khác gọi `other.show_into(&mut s)` thay `other.show()` — bỏ `String` tạm thứ hai.
- Giữ 100% ngữ nghĩa/byte-exact (test `show_eq`, JSON roundtrip, `float_json_into` ghi nối/cắt đúng tiền tố); 0 `unsafe`, 0 dependency mới, không đổi `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.

## 3. Đo A/B (binary release, `taskset -c 2`, 5 cặp xen kẽ, `--time --no-cache --unlimited-budget`)

- `showbench` (`/tmp/opencode/showbench46.vis`, 500.000 vòng nội suy float/percent/bytes/size+duration+char/int, stdout `29888890`):
  - VM: median `527 → 420 ms` (**−20,30%**); interp: `811 → 726 ms` (**−10,48%**).
- `jsonfloatbench` (`/tmp/opencode/jsonfloatbench46.vis`, 200.000 lần `json.encode` cây Json có 6 số thực, stdout `11800000`):
  - VM: median `173 → 147 ms` (**−15,03%**); interp: `270 → 232 ms` (**−14,07%**).
- stdout khớp A/B mọi lượt; log `/home/ps/vislogs/release-v0.46.0/ab-show-json.log`. Đây là micro-benchmark định dạng/ghi buffer, không đại diện mọi workload.

## 4. Hệ quả

- Giảm cấp phát tạm và sao chép ở đường `Show`, nội suy VM/interp và JSON float; hành vi byte-exact được giữ nhờ test hiện có + test mới.
- Tài liệu: upgrade guide `docs/vi/nang-cap-0.45-len-0.46.md` (ST-1572), CHANGELOG/COMPATIBILITY/SPEC/README 5 ngữ.
