<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.60.0` lên `v0.61.0` (bản phát hành 2026-12-26) — ghi trực tiếp ô env cho `xs[i] = v` (`list`/`map`)

> **Trạng thái**: **bản phát hành `v0.61.0`** (2026-12-26, `VD-1146`, `ST-1616`..`ST-1618`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.61.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.60.0`. Bản trước là `v0.60.0` (2026-12-26, `VD-1056`/`VD-1144`/`VD-1145`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Ghi trực tiếp ô env cho `xs[i] = v`** (`crates/vis-interp/src/interp/stmt.rs`): với đích `Index` trên biến `list[T]`/`map[K,V]` đã biết, sau khi eval index/RHS và `charge`, gọi `gan_chi_so` trực tiếp trên `env.get_mut(id)` một lần — không clone `cu`, không `tach_o`/`tra_o`/`ghi_o`; vẫn giữ `kiem_ghi_duoc`/`ghi_ngoai` và CoW alias nhờ `Rc::make_mut`. Kiểu khác giữ đường cũ; VM không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.60.0` vs B=refactor; log `/home/ps/vislogs/release-v0.61.0/ab-assignslot.log`.
- `listbench47` (stdout `731224000`): **`125 → 117 ms` (−6,40%)**; `showbench46` (stdout `29888890`): **`446 → 422 ms` (−5,38%)**; `opt-bench`/`mapbench`: **`23 → 24 ms` (+4,35%, độ phân giải 1 ms)**. stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu ghi trường/đường dài; chưa cache literal; chưa mở rộng đường nhanh khác; các non-goal `v0.60.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1616`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; clippy `-D warnings` PASS; workspace/cli_it PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.61.0`.
