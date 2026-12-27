<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-097 — `.len()` chuỗi ASCII nhanh trong interpreter (`v0.66.0`)

- **Trạng thái:** chấp nhận (`VD-1156`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/goi_ham.rs`, `ST-1631`..`ST-1633`

## 1. Bối cảnh

Từ `v0.64.0`, interpreter đã có đường nhanh `.len()` không đối số nhưng nhánh `Value::Str` vẫn luôn gọi `chars().count()` (duyệt Unicode scalar) kể cả chuỗi ASCII — trong khi fast path VM `try_fast_call_method` đã dùng `s.is_ascii()` ⇒ `s.len()` cho ASCII. `showbench46` gọi `.len()` trên chuỗi nội suy ASCII ngắn 2,5 triệu lần.

## 2. Quyết định

- Trong nhánh `Value::Str(s)` của đường nhanh `.len()` tại `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`): nếu `s.is_ascii()` trả `s.len()` (số byte = số Unicode scalar với ASCII), ngược lại giữ `s.chars().count()`. Đồng bộ ngữ nghĩa/kết quả với VM `try_fast_call_method`; không đổi API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `showbench46` (stdout `29888890`): `365 → 359 ms` (**−1,64%**); `listbench47`: `110 → 111 ms` (+0,91%, 1 ms); `mapbench`: `19 → 19 ms` (0,00%); `opt-bench`: `24 → 23 ms` (−4,17%, 1 ms, ngoài phạm vi thay đổi nên chỉ nhiễu phân giải — báo cáo thật). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.66.0/ab-lenascii.log`.

## 4. Hệ quả

- Bỏ duyệt `chars()` cho chuỗi ASCII ở đường nhanh `.len()` interpreter, khớp VM; `showbench46` −1,64%; test Unicode `héllo` + ASCII `abc` kiểm cả hai nhánh. Tài liệu: `docs/vi/nang-cap-0.65-len-0.66.md` (ST-1632).
