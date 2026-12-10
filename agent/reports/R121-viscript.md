<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R121 — Báo cáo ViScript (Legacy purge P2+P3 · xoá mã chết + atomic sổ mã)

- **Round:** R121
- **HEAD:** `d0ae2d34`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-501a..b` trên `plan/legacy-purge` (lát P1 `--vm` tách riêng, chờ A0).
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

Legacy purge hai lát đầu (`VD-585`), thuần xoá mã chết — 0 đổi hành vi:

- **P2**: xoá `AsyncNet::new` (`crates/vis-host-native/src/async_net/conn.rs`) —
  wrapper panic giữ từ VD-559, **0 caller** toàn repo; `try_new` (8 điểm gọi) giữ
  nguyên. Doc link [`Self::new`] ở `try_new` sửa thành ghi chú đã xoá.
- **P3 (atomic)**: huỷ `VS0111` khỏi `CODES` (11→10) và `VS0205` khỏi
  `SYNTAX_CODES` (9→8) trong `crates/vis-diag/src/books.rs` (đều 0 emitter);
  thêm `VS0511`/`VS0512` cuối `RUNTIME_CODES` (10→12) mang thông điệp của hai
  hàng rào VM; `crates/vis-vm/src/vm_frame.rs` trỏ `SAFETY_FUEL_CODE`/
  `DEADLINE_CODE` vào `RUNTIME_CODES[10]/[11]` thay bản sao literal
  `VS0501-FUEL`/`VS0501-TIME`. Sửa 5 điểm hằng chỉ số bị lệch −1
  (`tyck/mod.rs`, `lower/expr.rs`, `lower/co_so.rs`, `parse/expr.rs` ×2) và test
  sổ trong `vis-diag`. Regen `agent/API-CODES.txt` bằng máy
  (`VIS_FREEZE_REGEN=1`, cấm sửa tay): −VS0111, −VS0205, +VS0511, +VS0512,
  tổng giữ **57**. Đồng bộ literal mã trong test VM/budget và bảng §7.2 của
  `docs/SPEC.md` + `docs/SPEC-lex.md`.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| Regen `API-CODES.txt` bằng máy | diff đúng dự kiến (−2/+2, giữ 57) |
| `cargo test -p vis-diag -p vis-vm` | PASS (ca deadline/fuel khóa mã VS0511/VS0512) |
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 |

## 3. Thay đổi

- 21 tệp (sổ mã + một nguồn hoá hằng trap + xoá wrapper + docs §7); 
  `agent/DECISIONS.md` — `VD-585`; `QUEUE` **945**; index **574**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4369/4369, smoke 78/78).
- Conformance giữ nguyên **577/577**.
- Không cần `vis-diff`: không đổi ngữ nghĩa chạy (chỉ xoá mã chết + đổi tên mã
  nội bộ của hai hàng rào VM, hợp đồng cổng `gate --fast` hai máy đã khóa parity).

## 5. Kiểm chứng subagent

Thiết kế + kiểm chứng legacy purge, hai bản nháp VD được trọng tài chéo và hợp
nhất, checklist áp dụng P2+P3 đối chiếu trực tiếp tại HEAD (0 caller, sổ 57
mã, literal FUEL/TIME đúng 18 dòng/7 tệp trước khi sửa).

## 6. Việc tiếp theo

- **Bin-hardening** (sóng 3 theo bản đồ v3) — hồ sơ mở sóng v2 + chuỗi thực thi
  A1→A3→B đã đóng gói; tiên quyết kỹ thuật cho process-P3 và release-local.
- **Legacy P1 (`--vm` native)** chờ A0 chốt giữ cờ hay xoá shim (lát riêng sau P2+P3).
