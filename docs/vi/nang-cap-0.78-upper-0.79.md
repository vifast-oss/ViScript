<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.78.0` lên `v0.79.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.upper`/`str.lower` không đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.79.0`** (2026-12-26, `VD-1182`, `ST-1670`..`ST-1672`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.79.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.78.0`. Bản trước là `v0.78.0` (2026-12-26, `VD-1056`/`VD-1180`/`VD-1181`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.upper`/`str.lower` không đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): helper `str_case_nhanh(&mut self, recv, name, span)` trong `eval_call`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → `s.to_uppercase()`/`s.to_lowercase()` (Unicode, mở rộng `ß` → `SS`). Nếu `out.len() > STR_MAX_BYTES` rơi `crate::builtin::method` để giữ nguyên thông điệp trap; receiver/args/named khác rơi đường cũ. Trước đây cả hai đi R5c `format!("str.upper")` + `format!("std/str.upper")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1670_str_case_nhanh` (trong `goi_ham_tests.rs`) kiểm ASCII, Unicode mở rộng `ß` → `SS`, `đ` → `Đ`, rỗng.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.78.0` vs B=`v0.79.0`; log `/home/ps/vislogs/release-v0.79.0/ab-upper.log`.
- strupplow 56→50 ms (−10.71%, 6 ms), strtrims −2.13% (1 ms), strpreds/strascii/strends/list/push/setadd/map 0.00%, strstarts +1.85% (1 ms), strcontains −1.05% (1 ms), show −1.64% (6 ms layout), mapins +3.03% (2 ms), opt +4.35% (1 ms), stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.title`, `bytes.trim`, …) hay args/named khác; cải thiện `strupplow` khiêm tốn −10,71% (6 ms) vì kết quả `upper`/`lower` vẫn phải cấp phát `String` như stdlib; `strtrims` −2,13% (1 ms), `strpreds`/`strascii`/`strends`/`listbench47`/`pushbench`/`setaddbench`/`mapbench` 0,00%, `strstarts` +1,85% (1 ms), `strcontains` −1,05% (1 ms), `showbench46` −1,64% (6 ms layout), `mapinsbench` +3,03% (2 ms), `opt-bench` +4,35% (1 ms) báo cáo thật; các non-goal `v0.78.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1670`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 25/25 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.79.0`.
