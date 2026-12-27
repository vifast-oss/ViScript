<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.65.0` lên `v0.66.0` (bản chuẩn bị phát hành 2026-12-26) — `.len()` chuỗi ASCII nhanh trong interpreter

> **Trạng thái**: **bản chuẩn bị phát hành `v0.66.0`** (2026-12-26, `VD-1156`, `ST-1631`..`ST-1633`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.66.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.65.0`. Bản trước là `v0.65.0` (2026-12-26, `VD-1056`/`VD-1154`/`VD-1155`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **`.len()` chuỗi ASCII nhanh trong interpreter** (`crates/vis-interp/src/interp/goi_ham.rs`): nhánh `Value::Str(s)` của đường nhanh `.len()` không đối số dùng `if s.is_ascii() { s.len() } else { s.chars().count() }` — ASCII trả số byte = số Unicode scalar không duyệt `chars()`, ngoài ASCII giữ đếm scalar; đồng bộ ngữ nghĩa với fast path VM `try_fast_call_method`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test `st1625_len_nhanh_giu_ngu_nghia` mở rộng kiểm cả Unicode `héllo` (5) và ASCII `abc` (3).

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.65.0` vs B=`v0.66.0`; log `/home/ps/vislogs/release-v0.66.0/ab-lenascii.log`.
- `showbench46` (stdout `29888890`): **`365 → 359 ms` (−1,64%)**; `listbench47` (`731224000`): **`110 → 111 ms` (+0,91%, 1 ms)**; `mapbench` (`15737616`): **`19 → 19 ms` (0,00%)**; `opt-bench` (`38995450`): **`24 → 23 ms` (−4,17%, 1 ms, ngoài phạm vi thay đổi nên chỉ nhiễu phân giải — báo cáo thật)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `.len()` có đối số hay ASCII trong VM (VM đã tối ưu); chưa cache literal; các non-goal `v0.65.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1631`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 13/13 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.66.0`.
