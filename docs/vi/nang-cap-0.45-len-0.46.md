<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.45.0` lên `v0.46.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng định dạng `Show`/JSON

> **Trạng thái**: **bản chuẩn bị phát hành `v0.46.0`** (2026-12-26, `VD-1116`, `ST-1571`..`ST-1573`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.46.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.45.0`. Bản phát hành công khai trước là `v0.45.0` (2026-12-26, `VD-1056`/`VD-1114`/`VD-1115`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **`Show` ghi trực tiếp buffer, không còn `String` tạm cho kiểu nguyên thuỷ** (`crates/vis-core/src/value/lit.rs`, `show_eq.rs`): thêm `show_char_into`, `show_float_into`, `show_size_into`, `show_duration_into`, `show_percent_into`, `show_bytes_into` và `ghi_so_u64`/`ghi_so_nguyen` dùng chung. `Value::show_into` gọi các hàm `*_into`; `show_char` công khai vẫn giữ wrapper. Định dạng đầu ra **byte-identical** (kể cả escape bytes, rounding `size`/`percent`, `i64::MIN`, float `NaN`/`inf`).
- **JSON float ghi trực tiếp** (`crates/vis-core/src/json/mod.rs`, `json/encode.rs`): thêm `json::float_json_into(f, out)` dùng `write!` vào đúng buffer đích (cùng luật `Display`, > 96 B chuyển `{:e}`, thêm `.0` khi thiếu dấu, không hữu hạn ⇒ `null`); `Enc::so_float` dùng bản `_into`, bỏ `float_json` tạo `String` tạm mỗi số thực.
- **VM `fast_interp`** (`crates/vis-vm/src/vm/fast_ops.rs`): nhánh `Char` gọi `show_char_into`, nhánh còn lại gọi `show_into(&mut s)` thay `show()` — bỏ thêm một `String` tạm cho float/percent/bytes/size/duration.
- Giữ nguyên 100% semantics/Show byte-exact, 0 `unsafe`, 0 dependency mới; không đổi API/ABI/format.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run [--interp] --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.45.0` vs B=refactor; log `/home/ps/vislogs/release-v0.46.0/ab-show-json.log`.
- `showbench` (`showbench46.vis`, 500.000 vòng nội suy float/percent/bytes/size+duration+char/int, stdout `29888890`):
  - VM median **`527 → 420 ms` (−20,30%)**; interp **`811 → 726 ms` (−10,48%)**.
- `jsonfloatbench` (`jsonfloatbench46.vis`, 200.000 lần `json.encode` cây Json có 6 số thực, stdout `11800000`):
  - VM median **`173 → 147 ms` (−15,03%)**; interp **`270 → 232 ms` (−14,07%)**.
- stdout khớp A/B mọi lượt. **Trung thực**: đây là micro-benchmark định dạng/ghi buffer, không đại diện mọi workload, không hứa hẹn cải thiện mọi chương trình.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor VM dispatch/JSON parser/map/stream khác trong bản này.
- Các non-goal còn lại của `v0.45.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1571`)

- `cargo fmt --check` PASS; `cargo test -p vis-core --lib` 208/208 PASS (có test mới `float_json_into` ghi nối/cắt tiền tố); `cargo test -p vis-vm --lib` 49/49 PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.46.0`; ghi trong báo cáo R236 và journal.
