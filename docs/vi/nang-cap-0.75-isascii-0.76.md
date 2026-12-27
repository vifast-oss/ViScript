<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.75.0` lên `v0.76.0` (bản chuẩn bị phát hành 2026-12-26) — đường nhanh `str.is_ascii()` không đối số

> **Trạng thái**: **bản chuẩn bị phát hành `v0.76.0`** (2026-12-26, `VD-1176`, `ST-1661`..`ST-1663`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.76.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.75.0`. Bản trước là `v0.75.0` (2026-12-26, `VD-1056`/`VD-1174`/`VD-1175`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `str.is_ascii()` không đối số** (`crates/vis-interp/src/interp/goi_ham.rs`): trong `eval_call`, receiver `Value::Str(_)`, `name == "is_ascii"`, `args.is_empty()`, `named.is_empty()` → trả ngay `Value::Bool(s.is_ascii())`; giữ ngữ nghĩa rỗng ⇒ `true`; sai arity/named/receiver khác rơi đường cũ. Trước đây `s.is_ascii()` đi R5c `format!("str.is_ascii")` + `format!("std/str.is_ascii")` — hai cấp phát `String` + `Vec` args + dispatch mỗi lời gọi; fast path bỏ cả hai. VM không đổi; 0 `unsafe`, 0 dependency mới.
- Test mới `st1661_str_is_ascii_nhanh` kiểm ASCII/non-ASCII/rỗng.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.75.0` vs B=`v0.76.0`; log `/home/ps/vislogs/release-v0.76.0/ab-isascii.log`.
- strascii 97→45 ms (−53,61%), strstarts/strends 0,00%, strcontains 92→91 (−1,09%, 1 ms), list 110→111 (+0,91%, 1 ms), show 363→368 (+1,38%, 5 ms layout), push 0,00%, setadd 38→37 (−2,63%, 1 ms), mapins/opt/map 0,00%, stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.trim`, `bytes.is_ascii`, …) hay args/named khác; `showbench46` +1,38% (5 ms layout), `listbench47` +0,91% (1 ms) và `strcontains` −1,09% (1 ms), `setaddbench` −2,63% (1 ms) báo cáo thật; các non-goal `v0.75.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1661`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 22/22 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.76.0`.
