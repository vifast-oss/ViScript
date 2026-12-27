<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.77.0` lên `v0.78.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.78.0`** (2026-12-26, `VD-1180`, `ST-1667`..`ST-1669`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.78.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.77.0`. Bản trước là `v0.77.0` (2026-12-26, `VD-1056`/`VD-1178`/`VD-1179`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): helper `str_trim_nhanh(&self, recv, name)` trong `eval_call`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → cắt theo đúng `str::trim`/`trim_start`/`trim_end` của Rust (khoảng trắng Unicode; chuỗi toàn khoảng trắng ⇒ rỗng; rỗng ⇒ rỗng). Nếu không cắt byte nào (`t.len() == s.len()`) trả lại chính `recv` nên khỏi cấp phát `String`; ngược lại `to_string()`. Trước đây cả ba đi R5c `format!("str.trim")` + `format!("std/str.trim")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi. Receiver/args/named khác rơi đường cũ. VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1667_str_trim_nhanh` (đặt trong `goi_ham_tests.rs`) kiểm ASCII, khoảng trắng Unicode NBSP, toàn khoảng trắng, rỗng và chuỗi không cần cắt.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.77.0` vs B=`v0.78.0`; log `/home/ps/vislogs/release-v0.78.0/ab-trim.log` + `ab-trim-rerun-*.log`.
- strtrims 107→50 ms (−53.27%; rerun 99→47 ms −52.53%), strpreds +2.27% (1 ms), strascii 0.00%, strstarts/strends +1.85% (1 ms), strcontains +1.05% (1 ms), list −1.80% (2 ms), show +1.08% (4 ms layout), push/setadd/opt/map 0.00%, mapins +1.49% (1 ms), stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.upper`, `str.lower`, `bytes.trim`, …) hay args/named khác; `strpreds` +2,27% (1 ms), `strstarts`/`strends` +1,85% (1 ms), `strcontains` +1,05% (1 ms), `mapinsbench` +1,49% (1 ms), `showbench46` +1,08% (4 ms layout — báo cáo thật), `listbench47` −1,80% (2 ms) báo cáo thật; các non-goal `v0.77.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1667`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 24/24 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.78.0`.
