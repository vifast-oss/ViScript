<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-112 — Đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số trong interpreter (`v0.81.0`)

- **Trạng thái:** chấp nhận (`VD-1186`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `crates/vis-interp/src/interp/goi_ham_tests.rs`, `ST-1676`..`ST-1678`

## 1. Bối cảnh

`str.parse_int`/`str.parse_float`/`str.parse_bool` không nằm trong bảng phương thức lõi nên `s.parse_int()`/`s.parse_float()`/`s.parse_bool()` đi R5c: `builtin::method` `format!("str.<tên>")` rồi `call` `format!("std/str.<tên>")` — hai `format!` + `Vec` args + dispatch mỗi lời gọi, dù kết quả là `Option` không cấp phát. Đo 120.000 vòng × 3 lời gọi: 220 ms.

## 2. Quyết định

- Thêm helper `str_parse_nhanh(&self, recv, name)` trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`) cho zero-arg `parse_int`/`parse_float`/`parse_bool`: receiver `Value::Str(_)`, `args.is_empty()`, `named.is_empty()` → `Value::opt(s.parse::<i64>().ok().map(Value::Int))`; `Value::opt(s.parse::<f64>().ok().filter(|f| f.is_finite()).map(Value::Float))` (từ chối `inf`/`NaN`/tràn, giữ underflow hữu hạn); bool chỉ đúng `"true"`/`"false"` (phân biệt hoa thường) ⇒ `Value::opt(Some(Value::Bool(..)))`, còn lại `None`. Đồng thời siết `str_meta_nhanh` khớp tên tường minh (`_ => return None`) để tên mới không rơi nhầm nhánh `reverse`. Receiver/args/named khác rơi đường cũ. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `strparse` (120.000 vòng × `parse_int` + `parse_float` + `parse_bool`, stdout `360000`): `220 → 154 ms` (**−30,00%**, 66 ms); `strmeta` −2,33% (1 ms); `strupplow` +2,00% (1 ms); `strtrims`/`strpreds`/`strstarts`/`listbench47`/`setaddbench`/`opt-bench`/`mapbench` 0,00%; `strascii` +2,22% (1 ms); `strends` −1,79% (1 ms); `strcontains` +4,21% (4 ms, bimodal; rerun 21 cặp 0,00%); `showbench46` +1,65% (6 ms layout); `pushbench` −1,30% (1 ms); `mapinsbench` −2,94% (2 ms). stdout khớp mọi lượt; log `ab-parse.log` + `ab-parse-rerun.log`.

## 4. Hệ quả

- Ba phương thức bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1676_str_parse_nhanh` kiểm số hợp lệ/có dấu/khoảng trắng/tràn/`inf`/`true,false,True`; `vis-interp --lib` 27/27 PASS, clippy `-D warnings` PASS. Tài liệu: `docs/vi/nang-cap-0.80-parse-0.81.md` (ST-1677).
