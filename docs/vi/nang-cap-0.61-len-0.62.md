<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.61.0` lên `v0.62.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh đọc literal số nguyên thập phân + bỏ cấp phát float không `_`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.62.0`** (2026-12-26, `VD-1148`, `ST-1619`..`ST-1621`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.62.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.61.0`. Bản trước là `v0.61.0` (2026-12-26, `VD-1056`/`VD-1146`/`VD-1147`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh đọc literal số nguyên thập phân** (`crates/vis-runtime/src/lit.rs`): thêm `parse_decimal_fast` chỉ nhận chuỗi ASCII toàn chữ số, độ dài `1..=18` (tối đa `999_999_999_999_999_999 < i64::MAX`, cộng dồn `u64` không tràn), tránh gọi `parse_int_lit`/`decode_signed_int` tổng quát cho literal ngắn phổ biến. Mọi trường hợp khác (dấu, `_`, tiền tố `0x`/`0o`/`0b`, quá 18 chữ số, rỗng) rơi về đúng `parse_int_lit` cũ, giữ nguyên giá trị và thông điệp lỗi.
- **Bỏ cấp phát `String` tạm cho literal float không `_`**: `LitKind::Float` chỉ gọi `replace('_', "")` khi chuỗi thực sự chứa `_`; còn lại parse trực tiếp `&lit.text`, kết quả/thông điệp lỗi giữ nguyên.
- Dùng chung cho interpreter và VM qua `lit_value`; VM không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.61.0` vs B=`v0.62.0`; log `/home/ps/vislogs/release-v0.62.0/ab-litfast.log`.
- `opt-bench` (stdout `38995450`): **`24 → 23 ms` (−4,17%)**; `mapbench` (stdout `15737616`): **`24 → 22 ms` (−8,33%)**; `listbench47` (`731224000`): **`108 → 107 ms` (−0,93%)**; `showbench46` (`29888890`): **`429 → 427 ms` (−0,47%)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa cache literal/constant pool; chưa tối ưu các loại literal khác (size/duration/percent/bytes/str); các non-goal `v0.61.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1619`)

- `cargo fmt --check` PASS; `cargo test -p vis-runtime --lib` 501/501 PASS (gồm test mới đối chiếu `parse_int_lit` + float); `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.62.0`.
