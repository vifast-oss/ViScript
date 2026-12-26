<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-092 — Ghi trực tiếp ô env cho `xs[i] = v` (`list`/`map`) (`v0.61.0`)

- **Trạng thái:** chấp nhận (`VD-1146`, 2026-12-26, Agent 0/2 theo `VD-1056`; tiếp tục định hướng kiến trúc & hiệu năng)
- **Liên quan:** `crates/vis-interp/src/interp/stmt.rs`, `ST-1616`..`ST-1618`

## 1. Bối cảnh

Nhánh `HStmt::Assign` đích `xs[i] = v` với `xs: list[T]/map[K,V]` vẫn đi qua `doc_o` (clone `Value`, tăng refcount `Rc`) → `tach_o` (borrow_mut lần nữa, so con trỏ, đặt ô `Unit`) → `gan_chi_so(&mut bản_sao)` → `ghi_o` (insert lại ô + kiểm mutable). Trong `listbench47`, 63.200 lần ghi `xs[i] = xs[i] + 1`.

## 2. Quyết định

- Với đích `Index` trên biến có kiểu `list[T]`/`map[K,V]` đã biết: giữ nguyên thứ tự kiểm ô → eval index → eval RHS → `charge` → `kiem_ghi_duoc`; sau khi eval xong, lấy `get_mut` ô env **một lần** và gọi `gan_chi_so(slot, …)` trực tiếp (`Rc::make_mut` tự CoW nếu còn alias), rồi `ghi_ngoai`. Không clone `cu`, không `tach_o`/`tra_o`/`ghi_o`. Kiểu khác/không rõ giữ đường cũ nguyên vẹn. Không đổi semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới, ghim `rusqlite =0.37.0`; `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B.

## 3. Đo A/B (binary release, `taskset -c 3`, 21 cặp xen kẽ `--interp --time --no-cache --unlimited-budget`)

- `listbench47` (stdout `731224000`): `125 → 117 ms` (**−6,40%**); `showbench46` `446 → 422 ms` (**−5,38%**); `opt-bench` `23 → 24 ms` (+4,35%, độ phân giải 1 ms) và `mapbench` `23 → 24 ms` (+4,35%, độ phân giải 1 ms; benchmark không ghi `xs[i]`). stdout khớp mọi lượt; log `/home/ps/vislogs/release-v0.61.0/ab-assignslot.log`.

## 4. Hệ quả

- Giảm clone/refcount và hai lần borrow ô cho ghi phần tử `list`/`map`; listbench47 −6,40%, showbench46 −5,38%; CoW alias vẫn đúng nhờ `Rc::make_mut` tại chỗ. Tài liệu: `docs/vi/nang-cap-0.60-len-0.61.md` (ST-1617).
