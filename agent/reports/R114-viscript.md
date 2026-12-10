<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R114 — Báo cáo ViScript (Sóng 181 · chẩn đoán đúng mã, đúng lúc)

- **Round:** R114
- **HEAD:** `b9a7d3ad`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-494a..b` trên `plan/std-diag-honest` — MASTER-PLAN Pha 1 (diag-thật).
  API-CODES giữ **57**, API-STD giữ **317**/26.

## 1. Tóm tắt

1. **`chan[T]()` thiếu dung lượng** trước đây hạ im lặng thành `HExpr::Error`: check xanh,
   lúc chạy ba engine lệch ba kiểu (interp thường `VS0501` "không hạ được", frame "chưa hỗ
   trợ", VM `error-expr`). Nay lower phát `VS0401` "`chan[T](n)` cần **đúng một** đối số"
   ngay khi thiếu — cùng chẩn đoán với trường hợp dư đối số đã có.
2. **`VS0508` phát thật:** thêm hằng `NOT_SENDABLE = RUNTIME_CODES[7]`; hai guard spawn
   (snapshot globals + đối số `to_send`) ở cả interp lẫn VM phát đúng mã này thay vì
   `VS0501` kèm chữ "(VS0508)" trong message.

Giới hạn ghi rõ: kết quả task không-Sendable vẫn qua `VS0506` (hợp đồng ST-60 của
`loi_task` — giữ mã gốc trong message); đổi hẳn cần đổi kiểu outcome, để sóng riêng nếu cần.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `chan[int]()` thiếu đối số (cả hai engine) | cùng chẩn đoán `VS0401`, exit như nhau |
| `vis check` chương trình trên | đỏ ngay từ kiểm tra (trước đây xanh) |
| spawn đối số không Sendable | diagnostic có `code.short == "VS0508"` (`w4_khong_sendable_vs0508`) |
| `cargo check --workspace` | 0 warning |

## 3. Thay đổi

- `crates/vis-types/src/lower/expr.rs` — chẩn đoán thiếu đối số `chan[T]`.
- `crates/vis-runtime/src/codes.rs` — `NOT_SENDABLE`.
- `crates/vis-interp/src/rt/exec.rs`, `crates/vis-vm/src/vm/worker.rs` (`loi_abort_ma`) — guard spawn.
- Test: `diff_loi::chan_thieu_dung_luong_hai_duong` mới; `st317b` tăng cường khẳng định theo mã.
- `agent/DECISIONS.md` — `VD-578`; `QUEUE` **931**; index **567**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** (gồm smoke trong cổng).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- psvn `./vis-dev gate --fast`: **PASS** 4360/4360.

## 5. Kiểm chứng subagent

Review correctness (`ses_da23eb0df...`) xác định cả hai P1 bằng đường code; phiên chính tự
kiểm chứng từng điểm trước khi sửa và đo lại bằng test đích sau sửa.

## 6. Việc tiếp theo

- **S182:** `VisMap`/`VisSet::remove` tăng dần (`HashIndex::xoa`) + `frame::index_of` ủy quyền `chi_so`.
- **S183:** P1 temp-dir driver của plugin host (create độc quyền + 0700 + không symlink).
