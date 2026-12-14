<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R170: Async v2 C3 — sửa lỗi audit closure + scope sau `R169`

- **Round:** R170 (nối R169)
- **HEAD nền:** `0220685f` (`[ST-844c3]`); nhánh `plan/async-v2-c3` mở từ `3e0573c2`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-844c3` **DONE**; `VD-881`/`VD-882` đóng; chờ chủ dự án duyệt trước tag `v0.6.0`

## 1. Kết quả theo lát

| Task | Trạng thái | Nội dung chính |
|---|---|---|
| `ST-844c3` (closure) | **DONE** | Parser trả `spawn(...)`/`spawn (1)` về **lời gọi hàm tên `spawn`**; chỉ `spawn (…)(…)` mới là spawn lambda inline. VM codegen chọn closure theo `sym` (hết shadow `141` vs `42`), gọi closure trực tiếp `--tên` đánh giá đối số theo **thứ tự nguồn** rồi hoán vị (temp slot). `capture_tinh`: bỏ early-return, gom `Lam` toàn chương trình, quét thân lambda/`let … else`, cập nhật bảng khi closure bị gán lại — `VS0413` không bỏ sót/báo oan. Frame interp: task closure `by_value = true` (không ghi xuyên global); `Work::ApplyTry` (`?`) huỷ mọi scope còn mở như VM. |
| `ST-844c3` (scope audit) | **DONE** | **B1**: `join_all_off` bỏ qua task trong `scope_huy` (hết `VS0506` giả khi `return/break/?` trong task worker W=2/4). **B2**: `?` ở frame huỷ `cf.scopes` như `DoReturn`. **B3**: `task_cancel`/`t.cancel()` gọi `host.worker_cancel`; `ap_dung_user_cancel` giữ cờ huỷ. **B4**: `ap_dung_huy` để `kq=None`, `frame_task_done` không cache `Ok(Unit)` cho task `Huy`; `await` handle bị scope huỷ trap `VS0506`, không trả `()`. **M1/M2/L1**: lỗi thật của sibling vẫn surface; `scope_huy` dọn khi reclaim; `scope_exit` chỉ bỏ qua task do **scope** huỷ. |
| `VD-882` | **DONE** | Nghiệm thu sóng C3, ghi nhận các quyết định sửa lỗi; không đổi `VBC1`, `Value`, `API-*`. |

## 2. Test & cổng

- `./vis-dev gate --fast` tại `0220685f`: **PASS** (fmt, clippy, R1..R11, L0, build, doc-examples, web-lessons 145/145).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=79.5 toc_do=1257/s seed=3523158054`.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- Test đích mới:
  - `st844c3_closure_fix` 4/4: `spawn(1)` là lời gọi hàm; shadow closure vs hàm cấp tệp; frame closure task không ghi xuyên global; thứ tự nguồn `--tên`; gán lại closure.
  - `st844c3_scope_fix` 4/4: scope+`return` trong task worker W=1/2/4; `?` huỷ scope; `t.cancel()` worker trap `VS0506` và không chạy nốt; await handle bị scope huỷ trap `VS0506`.
  - `trait_cli::spawn_call_khong_bi_nham_lambda_inline` + `spawn_closure_vs0413_traversal_day_du`: parser + `VS0413` tĩnh.
- Hồi quy: `vm_p4b_cancel_worker_qua_trigger_frame` 1/1; `st844c2_spawn_closure_ten` 2/2; `st844b2_scope_worker` 4/4.

## 3. Bất biến

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `VBC1 VERSION = 2`; `API-CODES = 57`;
`API-STD = 420/27`; `R8 = 37/40` (test mới nằm trong `async_api_it/`, `lang_it/`); R1-mềm còn **1**
tệp >1.000 dòng: `crates/vis-vm/src/vm/fast_exec.rs` **1127** dòng.

## 4. Nợ mở / việc chờ duyệt

- `task_race` vẫn không huỷ loser (phase A); muốn race-and-cancel phải ADR mới.
- Graceful shutdown `SIGINT`/`SIGTERM` cho `http.serve` vẫn là nợ `ADR-020`.
- **Không tag `v0.6.0`** và không mở Pha 4 (`ST-847..855`) trước xác nhận của chủ dự án.
- Đối chiếu subagent: 4 session đọc-only (Muse Ember 1.1/Beam/Iceman/SubQ) đã trả audit closure
  (10 mục) và scope (`B1..B4/M1/M2/L1/N1/N2`); phiên chính tự tái hiện từng lỗi trước khi vá.

## 5. Log

- `[ST-00]` mở sóng `7ef70d54`; `[ST-844c3]` `0220685f`; báo cáo này `[ST-00]` kế tiếp.
- Gate/vis-diff/clippy chạy tại chỗ ngày 2026-12-15 (xem mục 2).
- Test đích chạy lại: `cargo test -p vis-conformance --test lib_api_it st844c3` (8 ca);
  `cargo test -p vis-cli --test lang_it spawn_` (2 ca).

## 6. Kết luận & chờ duyệt

Sóng C3 đóng toàn bộ lỗi audit của `R169`: parser `spawn`, shadow closure, `VS0413` traversal,
frame closure `by_value`, thứ tự `--tên`, và 4 lỗi scope thật (`B1..B4`) + dọn dẹp (`M1/M2/L1`).
Parity interp ≡ VM ở W=1/2/4. `ST-844` vẫn **DONE**; `v0.6.0` **chưa** tag.
