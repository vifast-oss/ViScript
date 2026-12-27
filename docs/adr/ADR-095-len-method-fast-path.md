<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-095 — Đường nhanh phương thức `.len()` không đối số (`v0.64.0`)

- **Trạng thái:** chấp nhận (`VD-1152`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1625`..`ST-1627`

## 1. Bối cảnh

Mỗi lời gọi phương thức `.len()` trên `str`/`bytes`/`list`/`map`/`set` trong interpreter đi qua `eval_call`: eval receiver → dựng `Vec` đối số → gọi `builtin::method` (dispatch chuỗi tên + khớp kiểu). `showbench46` gọi 5 lần `.len()` mỗi vòng (2,5 triệu lần) trên chuỗi nội suy ASCII ngắn.

## 2. Quyết định

- Trong `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`), ngay sau khi eval receiver của lời gọi phương thức `HExpr::Field { optional: false, .. }`, nếu `name == "len"` và `args.is_empty() && named.is_empty()`: trả trực tiếp `Value::Int(n)` cho `Str` (`chars().count()` — đúng Unicode scalar như `str.len` cũ), `Bytes` (`len`), `List` (`len`), `Map` (`len`), `Set` (`len`). Kiểu khác hoặc có đối số rơi về đường `builtin::method` cũ nguyên vẹn; receiver vẫn được eval đúng một lần; giữ `charge(Builtin)` trước đó, trap/thông điệp cũ cho trường hợp không phải phương thức.
- Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `showbench46` (stdout `29888890`): `403 → 369 ms` (**−8,44%**); `listbench47` (`731224000`): `108 → 108 ms` (0,00%); `opt-bench` (`38995450`): `23 → 23 ms` (0,00%); `mapbench` (`15737616`): `19 → 19 ms` (0,00%). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.64.0/ab-lenfast.log`.

## 4. Hệ quả

- Bỏ dispatch `builtin::method` + cấp `Vec` đối số cho `.len()` không đối số trên 5 loại giá trị dựng sẵn; `showbench46` −8,44%; test mới `st1625_len_nhanh_giu_ngu_nghia` kiểm str Unicode/bytes/list/map. Tài liệu: `docs/vi/nang-cap-0.63-len-0.64.md` (ST-1626).
