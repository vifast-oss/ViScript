<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-379c — Worker pool reuse `Vm`/`Interp`: **HOLD** (không đổi production)

**Nhánh**: `plan/st379c` từ `main` **`ea850c59`**. Worktree `/home/ps/viswt/st379c`.
Không merge/push/tag; không đụng repo chính; không đụng docs/sổ/QUEUE.
**Kết luận**: **HOLD — giữ nguyên code production**; chỉ journal + log đo.
0 đổi VBC1/API-STD/API công khai; 0 `unsafe`; 0 `.rs` cấp 1 mới. Không chạy gate/diff
(theo lệnh: HOLD ⇒ KHÔNG gate).

## 1. Repro tĩnh (trước khi sửa)

Log: `/home/ps/vislogs/st379c-before.log` — sha256
`7c16b7d6ab575e05df864ad7140b25cafcd0af032570bbc45000b284e64d103c`.

Chỗ dựng runner mỗi task:
- VM: `crates/vis-vm/src/vm/worker.rs:429` — `Vm::new(&image.module, &image.text)` trong
  `chay_than_vm` (gọi từ `spawn_task` → `pool.spawn_shared`).
- Interp: `crates/vis-interp/src/interp/worker.rs:113` — `Interp::new(...)` trong `tao_interp`
  (gọi từ `chay_than_worker` → `exec.rs:132-143` → `spawn_shared_batch`).
  ⚠️ Đề bài ghi `frame/worker.rs`, nhưng `frame/worker.rs` chỉ là frame driver nhận `&mut Interp`;
  điểm dựng thật là `interp/worker.rs:113`.
- Pool: `vis-runtime/src/worker/pool.rs:596/629/467` dựng `WorkerCtx` mới cho **mỗi** item;
  pool không giữ runner nào.

`Vm::new` (vm.rs:146-182) cấp `enum_tags` dài `m.consts.len()`, `Scheduler`, `WorkerState`,
các buffer/budget rỗng. `Interp::new` (interp.rs:114-...) ngoài quét `hir.items` còn chạy
`collect_fn_rets` + `MethodRet::from_hir_voi_bang` + `collect_sym_tys` (derived từ HIR,
không đổi giữa task).

## 2. Baseline A (release, N=10k, reps=3, toolchain 1.100.0)

Log: `/home/ps/vislogs/st379c-baseline-A.log` — `EXIT=0`, `KET_LUAN PASS`,
sha256 `cee4d4ac409b5c5898d5d79cc81e140473d3376cb8d3534bdd593ab2aec6f629`.
⚠️ Máy tải nặng: `load=11.32` lúc bắt đầu / `nproc=12` (các worktree khác đang build) ⇒ số
tuyệt đối nhiễu (pool W=4 `120,0` rồi `99,1 ms`; `board_delta` âm). Chỉ dùng tương đối.

| Chỉ số | W=1 | W=4 | Tỉ lệ |
|---|---:|---:|---:|
| batch interp (10k) | 20,4 ms | 110,0 ms | **5,39×** |
| batch VM (10k) | 17,4 ms | 117,7 ms | **6,77×** |

Mục tiêu `≤ 1,8×` W=1: **KHÔNG ĐẠT** (cả baseline lẫn sau reuse tiềm năng).
Tách chi phí: `vm_new 0,38 µs/task`, `vm_fresh 1,46`, `vm_reuse 1,13` (**1,28×** isolated),
`interp_run 2,22 µs/task`. Trong pool W=4: `pool_vm 65,7 ms`, `pool_interp 85,1 ms`,
`pool_vm_reuse 107,3 ms` (**0,61× — chậm hơn**, nhiễu tải) ⇒ reuse không phải đòn bẩy.
Đối chiếu journal `VD-283` đo có kiểm soát (`load 3,5–5,8`): batch W=1 `6,4–6,8 / 5,6–5,8 ms`,
W=4 `25,7 / 23,0 ms` ⇒ `~4,0×`; cùng kết luận cấu trúc.

## 3. Blast radius / vì sao HOLD

1. **Không đạt mục tiêu bằng reuse.** Đo trước đây (`agent/JOURNAL/st291-p2b-runner-reuse.md`,
   chốt `VD-283` `NO-GO`) trên chính repo này: batch 10k W=1 `6,4–6,8 ms` (interp) /
   `5,6–5,8 ms` (VM); W=4 `25,7 / 23,0 ms` ⇒ **~4,0×**. Phần lớn chênh là **envelope worker**
   (`pool.rs` 15,5 ms/10k không evaluator: Task/proxy/pending, snapshot/args `SendValue`,
   `WorkerCtx`+`BudgetLease`+`TaskOutput`, channel chunk/outcome, join), KHÔNG phải constructor.
   `Vm::new` chỉ 0,14 µs/task; reuse VM thread-local đo **1,03×** (gần như 0);
   `Interp::new`+chạy rỗng 0,76 µs/task. Dù xoá hoàn toàn constructor cũng không xuống
   `≤ 1,8×` W=1 (cần cắt ~12–15 ms/10k trong khi constructor chỉ chiếm 1,4–7,6 ms).
   `VD-419` nới mục tiêu `1,5× → 1,8×` nhưng không đổi kết luận cấu trúc này.
2. **Đường reuse an toàn vượt "bounded".** `Vm<'a>`/`Interp<'a>` mượn ảnh từ `Arc<...>` trong
   closure. Giữ runner trong `thread_local!` để dùng lại qua task bắt buộc một trong:
   - `Box::leak` ảnh ⇒ rò bộ nhớ, mâu thuẫn `worker_leak_it`;
   - `unsafe` transmute lifetime ⇒ phá luật **0 unsafe** của repo;
   - đổi ownership/lifetime + `reset_for_task` ⇒ chạm >6 tệp (vm.rs, vm/worker.rs, interp.rs,
     interp/worker.rs, pool/exec + test) và là redesign P2b-4b (>3h theo journal cũ).
   Cache bảng derived trong TLS (không lưu borrow) là bounded nhưng chỉ cắt được ~1 ms/tool
   và có nguy cơ stale khi hai HIR khác nhau trùng địa chỉ (ABA) — rủi ro hành vi.
3. **Nguy cơ đổi hành vi W>1 (tiêu chí HOLD trực tiếp).** Dùng lại runner phải reset sạch:
   Vm (`out/steps/globals/sched/worker(mode,image,budget,proxy,pool,cancel)/closure_cells/
   caps/budget_*/quota_*/depth/dinh/fs/net/db/ngoai`), Interp (`env/env_module/frame_ghi_ngoai/
   closure_dong/mutable/out/steps/last/loop_depth/fn_depth/depth/const_dang/worker_cancel*/
   worker_budget/sched/enum_tags`). Sót một ô là lọt cancel/dirty/output giữa hai task cùng
   worker ⇒ đổi `VS0506`/`VS0509`, spawn order hoặc frame isolation — đúng thứ
   `worker_leak_it` + `st317b` bảo vệ. Proto example cũng ghi rõ "`Vm::run` reset steps/
   globals/stdout nhưng **`Scheduler` không được reset**" (`vs3_worker_eval_proto.rs:368`).

=> Theo tiêu chí nhiệm vụ ("thay đổi hành vi W>1 quan sát được ⇒ HOLD"), giữ nguyên production.

## 4. Đề xuất cho A0 (không tự làm)

Nếu vẫn muốn đạt `≤ 1,8×`, phạm vi phải là **P2b-4b**: chunk-local evaluator + envelope
per-task nhẹ (bỏ `WorkerCtx` đầy cho task CPU thuần, slot outcome thay board) — redesign
đụng `pool.rs`/`ctx.rs`, kèm test cancel/outcome/frame. Không nằm trong time-box ST-379c
và vượt trần 6 tệp. Cần A0 chốt riêng.
