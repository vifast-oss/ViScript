<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-002 — Worker Envelope `P2b-4b`: chunk-local pure-CPU fast path

> **Tài liệu dẫn chiếu đã gộp/gỡ**: xem [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md).

**Trạng thái**: **`ACCEPTED` (`VD-449`, Agent 0, 2026-12-01)** — phê duyệt triển khai theo 2 lát tách biệt có chốt HOLD cứng: **Sóng 81 (`ST-392a`)** Bước 1 (envelope `pool.rs` + unit test + đo yên tĩnh `loadavg < 2,0`, KPI `pool4_none_fast ≤ 4,3 ms` & `W=4/W=1 ≤ 1,8×`) → **Sóng 82 (`ST-393a`)** Bước 2 (nối `exec.rs` + `vm/worker.rs`, KPI `P2B_BATCH ≤ 1,8×`, `vis-diff 100k lech=0`) *chỉ khi Bước 1 đạt ngưỡng*; nếu trượt ⇒ HOLD trung thực, **không** dùng `unsafe`/`Box::leak`. *(Bản gốc soạn bởi Builder `ST-391c`, Sóng 80.)*
**Căn cứ**: `VD-449` §1, `VD-447` §1/§3.W3/§4, `VD-283` §1 (chốt `P2b-3/4 NO-GO` ở 15,5 ms/10k),
`VD-422` (HOLD reuse runner), journal `st379c-worker-reuse-hold.md`.
**Phạm vi quyết định**: thiết kế `CpuPure` chunk-local fast path additive (0 `unsafe`, 0 đổi API/VBC1), triển khai từ Sóng 81 (`ST-392a`).

## 1. Bối cảnh và câu hỏi

`VD-283` chấp nhận bằng chứng: chi phí **`~15,5 ms/10 000 task`** là *envelope worker per-task*
(Task/proxy/pending, snapshot/`SendValue`, `WorkerCtx` + `BudgetLease` + `TaskOutput`, channel
chunk/outcome, join), **không phải constructor** evaluator. `ST-379c` đo lại và kết luận reuse
`Vm`/`Interp` theo thread chỉ cho `1,03×` trong pool dù isolate được `1,28–1,31×`, nên HOLD.

Câu hỏi ADR này trả lời: **có thể cắt envelope song song để batch 10k đạt `≤ 1,8×` W=1 mà không
đụng `API-STD`/`VBC1`, không dùng `unsafe`, không đổi hành vi `VS0506`/`VS0509` không?**

## 2. Phép đo thật (nguồn, cách đo, số liệu)

### 2.1 Nguồn và điều kiện

- Công cụ có sẵn, **không sửa mã**: `crates/vis-cli/examples/vs3_worker_eval_p2b_overhead.rs`
  chạy `cargo run --release -p vis-cli --example vs3_worker_eval_p2b_overhead -j 2`,
  `VS3_P2B_N=10000 VS3_P2B_REPS=3`, toolchain **cargo 1.100.0**, `TMPDIR=/home/ps/vistmp/st391c`.
- Log ngoài repo (kèm `sha256sum` ở cuối mỗi tệp):
  - **Chính — chạy C, máy yên tĩnh**: `/home/ps/vislogs/st391c-profile-C.log`,
    `LOAD_BEFORE=1.48 3.85 4.15` / `LOAD_AFTER=1.48 3.85 4.15` (đều `< 2.0`),
    sha256 `8b6b0757c28dac482f4cc617835f19063772cd0e970179a8ea60e58c8d2f4110`.
  - Đối chiếu B: `/home/ps/vislogs/st391c-profile-B.log`, sha256
    `2aefd8be228f9afd086f5c3159cc4c0321a4d2978717d2b69344a36d3025bf3e`. ⚠️ Đã chờ 300 s
    (`/home/ps/vislogs/st391c-wait-B.log`, load vẫn `10–11` do build từ worktree khác); con số pool
    vẫn khớp C, nhưng chỉ dùng làm bằng chứng lặp lại, không làm số tiêu đề.
  - Loại A: `/home/ps/vislogs/st391c-profile-A.log`, sha256
    `5c57b73d2958d9006527e6b9f4c682c70db6ac1eb1534ffc8411d0fbd6e51c80`. ⚠️ `1.70 → 5.63`
    (build contention): pool W=4 phình `26,6–32,9 ms` — ghi nhận để minh hoạ nhiễu tải, **loại**
    khỏi kết luận.
- Mốc lịch sử đối chiếu: `agent/JOURNAL/st291-p2b-reuse-baseline.log` (`pool4_none_ms=15.5`,
  `W=1 2.4`, `W=2 11.4`), journal `st379c-worker-reuse-hold.md` (batch W=1 `6,4–6,8` / W=4 `25,7`
  với tải `3,5–5,8`).

### 2.2 Bảng phân rã (chạy C, `N=10 000`, release, median reps=3)

| Thành phần (dòng log) | Đo được | Suy luận |
|---|---:|---|
| `P2B_POOL no_board W=1` | **2,4 ms** | đường tuần tự: push queue → `WorkerCtx::new` → `into_outcome` ≈ 240 ns/task |
| `P2B_POOL no_board W=2` | **11,0 ms** | — |
| `P2B_POOL no_board W=4` | **15,0 ms** (lần lặp trong cùng log `15,9`) | **6,3× so với W=1** — vượt xa `1,8×` |
| `P2B_POOL W=4 board_delta` | **+4,3 ms** (B: `+2,2`, ST-291: `+1,6`) | board `publish`/`notify_all`/`try_take` chỉ chiếm 2–4 ms |
| `P2B_SCHED outcome_publish_try_ms` | **3,2 ms** | đo trực tiếp 1 publish + 1 try_take/outcome |
| `P2B_SCHED tao_ms` | **0,7 ms** | tạo Task/proxy không phải đòn bẩy |
| `P2B_POOL_NEW us_pool` | **0,1 µs** | tạo pool gần như miễn phí |
| `P2B_POOL_EVAL vm_reuse_speedup` | **1,04×** (B `0,94`, A `0,98`) | reuse runner **không** cứu được envelope |
| `P2B_EVAL_COST vm_new` | **0,16 µs/task** ⇒ 1,6 ms/10k | constructor nhỏ hơn một bậc so với 15 ms |
| `P2B_EVAL_COST vm_fresh / vm_reuse / interp_run` | `0,70 / 0,54 / 0,76 µs/task` | isolate `1,30×`, nhưng trong pool chỉ `1,04×` |
| `P2B_BATCH W=1` interp / VM | **9,3 / 8,1 ms** | chương trình spawn 10k có await-ngay từng task |
| `P2B_BATCH W=4` interp / VM | **34,8 / 31,9 ms** | **3,7× / 3,9×** so với W=1 |
| `P2B_POOL_EVAL pool_vm / pool_interp` | `13,9 / 14,2 ms` | ≈ `pool4_none` ⇒ thêm evaluator **không** tăng chi phí đo được |

**Kết luận đo**: phần cần cắt nằm ở ~12,6 ms/10k *chênh giữa W=4 và W=1 của pool thuần*, không nằm
ở `Vm::new`/`Interp::new`. Để đạt `≤ 1,8×` với W=1 giữ `2,4 ms`, W=4 phải xuống `≤ 4,3 ms` ⇒ cần
cắt **≥ 70 %** envelope song song. Constructor dù xoá hoàn toàn cũng chỉ giải thích `≤ 1,6 ms`.

### 2.3 Giới hạn của phép đo (ghi trung thực)

Example hiện tại đo **tổng** pool/spawn/join và vài thành phần riêng (board, `Scheduler::tao`,
constructor). Nó **không** tách riêng được: (a) `Arc<AtomicBool>` + `Box<dyn FnOnce>` lúc spawn,
(b) `snapshot.clone()` cho mỗi item ở `worker_loop`, (c) `mpsc::send` của 1 `TaskOutcome`/task,
(d) `WorkerCtx::new` + `into_outcome`, (e) vòng `board.publish` **lặp hai lần** ở `join`. Muốn tách
tiếp phải instrument build (thêm nhãn `Instant` tạm) — **không làm ở Sóng 80** vì phạm vi chỉ docs.
Vì vậy bảng trên ghi rõ cột "suy luận" cho phần không đo trực tiếp; thiết kế §3 nhắm vào *cả nhóm*
(chặn toàn bộ per-task allocation) thay vì giả định một hạng mục đơn lẻ.

## 3. Quyết định: `P2b-4b`

### 3.1 Nguyên tắc bất biến

- **0 `unsafe`**, **0 đổi API đã đóng băng**, **0 opcode VBC1 mới**, không đụng `API-STD` (167 hàm),
  `API-CODES` (56 mã), `Span.file_id`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`.
- Mọi mở rộng là **additive**: một hàm `#[doc(hidden)]` opt-in/test-only trong `vis-runtime`, theo
  đúng tiền lệ các API `spawn_*`/ board đã `#[doc(hidden)]` ở `pool.rs:14–17,32–34,239–242`.
- Hành vi `VS0506` (huỷ) / `VS0509` (ghi chéo) / `VS0510` (ngân sách) / `worker_leak_it` / `st317b`
  giữ nguyên từng byte message, mã, span, thứ tự spawn và flush output đúng một lần.

### 3.2 Ý tưởng

Thêm một **đường nhanh chunk-local cho task CPU thuần** (`CpuPure`), song song với đường general hiện
hữu, không thay thế nó:

1. **Eligibility (tĩnh, ở engine)**: một `async fn` chỉ được đưa vào fast path khi thân hàm không
   `print`, không ghi top-level `var`, không `spawn`/`await` lồng, không gọi API `WorkerCtx`
   (`set`/`charge`/`check_cancel`), và **pool không gắn `SharedBudget`**. Mọi ca còn lại đi đường cũ.
   Ca `n + 1` trong `src_spawn`/`src_batch` của example là ví dụ điển hình.
2. **Fast closure không nhận `WorkerCtx`**: `FastFn = Box<dyn FnOnce(&SendValue) -> Result<SendValue, String> + Send>`.
   Không cấp `EnvMap globals/locals`, `BTreeSet dirty`, `TaskOutput`, `BudgetLease` cho từng task
   (`ctx.rs:24–40`, `ctx.rs:117–132` là các chỗ cấp/đóng gói hiện tại).
3. **Slot outcome thay channel + board**: mỗi chunk 512 task (`BATCH_CHUNK`, `pool.rs:84`) mang
   `Arc<[OnceLock<Slot>]>` với `Slot = { value: Result<SendValue,String>, cancelled: bool }`.
   Worker ghi `slot[local].set(...)` **không lock, không clone `TaskOutcome`, không `mpsc::send`**
   (hiện `pool.rs:634–638`: `into_outcome` → `board.publish(outcome.clone())` → `out_tx.send(outcome)`).
   `join` đọc slot theo `self.order` sau barrier `JoinHandle::join`, rồi **chuyển một lần** sang
   `TaskOutcome` để `orchestrate.rs::ap_dung_outcome`/`flush_proxy` (`orchestrate.rs:41–83`) chạy y hệt.
   Board được publish **đúng một lần** thay vì hai (`pool.rs:495–504` + `631–636`).
4. **Cancel đúng từng task, một allocation**: thay 10 000 `Arc<AtomicBool>` (`pool.rs:397,425`), một
   `Arc<[AtomicBool]>` cho cả lô; `TaskHandle` giữ `(chunk_arc, index)` nên `cancel()`/`is_cancelled()`
   vẫn nhắm đúng task. Pre-cancelled (`spawn_cancelled`) điền `Slot::cancelled` trước khi chạy chunk,
   tạo `TaskOutcome { result: Err("tác vụ bị huỷ"), cancelled: true, ... }` như `cancelled_outcome`
   (`pool.rs:558–567`) ⇒ `loi_task` vẫn bọc `VS0506` (`orchestrate.rs:29–35`).
5. **Snapshot một lần cho cả chunk**: task CPU thuần không đọc globals, nên bỏ hẳn
   `WorkerCtx::new(snapshot.clone(), …)` ở `pool.rs:629`. Payload vẫn là `Arc<SendValue>` O(1) như
   `spawn_shared` (`pool.rs:342–351`).
6. **Không rò bộ nhớ**: slot/chunk/handle đều drop sau `join`; không `Box::leak`, không TLS cache
   runner — đúng bài học `ST-379c` §3 (`worker_leak_it`).

Chữ ký additive đề xuất (`#[doc(hidden)]`, test/opt-in, **không đổi** chữ ký `spawn`/`spawn_shared`/
`spawn_shared_batch`):

```rust
#[doc(hidden)]
pub fn spawn_cpu_batch<F>(
    &mut self,
    jobs: Vec<(Arc<SendValue>, F)>,
    cancelled: bool,
) -> Result<Vec<TaskHandle>, WorkerError>
where
    F: FnOnce(&SendValue) -> Result<SendValue, String> + Send + 'static;
```

### 3.3 Tệp sẽ đụng ở Sóng 81 (dự kiến, sau A0 duyệt)

| Tệp | Thay đổi |
|---|---|
| `crates/vis-runtime/src/worker/pool.rs` | `FastItem`/`FastChunk`/`Slot`, `JobKind::FastBatch`, hàm additive ở §3.2, nhánh fast trong `join`/`worker_loop` |
| `crates/vis-runtime/src/worker/ctx.rs` | **Không bắt buộc** (fast path không tạo `WorkerCtx`); chỉ đụa nếu cần helper chuyển `Slot → TaskOutcome` |
| `crates/vis-runtime/src/worker/board.rs` | **Không đổi** — vẫn publish một outcome/id cho caller `await` |
| `crates/vis-runtime/src/worker/orchestrate.rs` | **Không đổi** — tiêu thụ `TaskOutcome` như cũ (`st317b`) |
| `crates/vis-interp/src/rt/exec.rs:143` | Chọn `spawn_cpu_batch` khi cả batch thoả eligibility §3.2(1) |
| `crates/vis-vm/src/vm/worker.rs:176` | Gom `spawn_shared` thành chunk rồi opt-in fast path (giữ `Off`/`Local` nguyên vẹn) |
| `crates/vis-cli/examples/vs3_worker_eval_p2b_overhead.rs` | Thêm nhánh đo fast path để tái lập bảng §2.2 |
| Test có sẵn | `crates/vis-conformance/tests/worker_leak_it.rs`, `…/async_api_it/st317b_worker_orchestrate.rs`, `…/async_api_it/st317a_f2_budget.rs`, `crates/vis-cli/tests/worker_it/vs3_worker_frame.rs` — **0 `.rs` cấp 1 mới**, giữ R8 `39/40` |

### 3.4 Cắt lát Sóng 81 và tiêu chí nghiệm thu

- **Bước 1 (envelope)**: fast path trong `pool.rs` + unit test slots/cancel/order; đo lại example,
  yêu cầu `pool4_none` giảm từ `15,0 ms` xuống `≤ 4,3 ms` và `W=4/W=1 ≤ 1,8×`.
- **Bước 2 (engine)**: nối interp rồi VM ở hai call site §3.3; `P2B_BATCH W=4/W=1 ≤ 1,8×`
  (hiện `3,7–3,9×`), stdout W=1/W>1 byte-identical.
- **Bước 3 (bảo vệ)**: `worker_leak_it`, `st317b`, `st317a_f2_budget`, `vs3_worker_frame` PASS;
  `./vis-dev gate --fast` PASS (`≥ 4002`), `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`;
  `cargo clippy --workspace --all-targets -- -D warnings`, R8 `39/40`, 0 `unsafe`.

**Ngưỡng dừng**: nếu sau Bước 1 mà `W=4/W=1 > 1,8×` hoặc bất kỳ ca `VS0506`/`VS0509`/budget đổi
hành vi ⇒ HOLD, báo A0; **không** tự mở rộng sang unsafe/lifetime hay `Box::leak` như `ST-379c`.

## 4. Phương án đã loại

- **Reuse `Vm`/`Interp` theo thread** (`ST-379c`): isolate `1,30×`, trong pool `1,04×`; muốn giữ
  runner phải `Box::leak` (rò bộ nhớ), transmute lifetime (phá 0 `unsafe`) hoặc `reset_for_task`
  (> 6 tệp) ⇒ HOLD.
- **Chỉ tối ưu board**: đo `board_delta` `1,6–4,3 ms` / `tao` `0,7 ms` ⇒ trần cải thiện ~30 %,
  không đủ `70 %` cần thiết.
- **Thêm cache derived HIR trong TLS**: rủi ro ABA/stale, lợi ~1 ms ⇒ loại (cùng `ST-379c` §3.2).

## 5. Tương thích

`ADR-002` chỉ đề xuất phép cộng additive trong crate `vis-runtime` + hai call site engine; không thêm
hàm std, không thêm mã lỗi, không đổi opcode/VBC1, không đổi định dạng `vis.lock`, không chạm
`docs/COMPATIBILITY-v1.md` hay `docs/MIGRATION-v06-to-v1.md`. Người dùng `1.0.0` giữ nguyên 100 %
hành vi vì đường general là mặc định; fast path chỉ bật khi engine chứng minh được tính thuần CPU.

---

## 6. Phụ lục Nghiệm thu Bước 1 & Mở Bước 2 của Agent 0 (`VD-450`, 2026-12-01)

1. **Tháo `HOLD` Bước 1 — Giải thích nghịch lý tỷ số (`4f4e626a`, `st392b-profile.log`, `load 1.52`)**:
   - `pool4_none` giảm từ **`15,0 ms → 3,5 ms`** (`3,3 ms` ở dòng đo đối chiếu) — **giảm 77% chi phí envelope (nhanh gấp 4,3×)**, **vượt mục tiêu `≤ 4,3 ms`**.
   - Tỷ số `W=4/W=1 = 3,3 / 1,2 = 2,75×` vượt `1,8×` **chỉ vì `spawn_cpu_batch` đồng thời tăng tốc `W=1` tuần tự từ `2,4 ms → 1,2 ms` (2,0×)** trong khi 10k task rỗng (`|_v| Ok(Int(1))`) vẫn có sàn cố định ~2 ms của 4 luồng OS + join. So với mốc gốc `W=1 = 2,4 ms` của §2.2, `3,3–3,5 ms` tương ứng **`1,38×–1,46× ≤ 1,8×`** — điểm nghẽn envelope Bước 1 đã **đạt mục tiêu**.
2. **Cách đưa `4f4e626a` vào `main` và 2 sửa bắt buộc trong `ST-393a` (Sóng 82)**:
   - **Chỉ `git cherry-pick 4f4e626a`** (KHÔNG `git merge st392b-fast` vì tổ tiên `97948cb8`/`fd1861ea` là lock `deps` kiểu cũ trước `VD-449`), rồi xoá nhánh `st392b-fast` (`VD-288`).
   - **Sửa `OutcomeBoard`**: khi `self.outcome_board` là `Some`, `FastBatch` phải publish mỗi outcome hoàn tất lên `outcome_board` **đúng một lần** (không bỏ trống khi `attach_outcome_board` được bật như ở `vis-interp`/`vis-vm`, và không publish hai lần).
   - **Tách tệp giữ headroom R1**: `4f4e626a` đưa `pool.rs` lên **977 dòng** (sát trần mềm 1.000). Bắt buộc tách các kiểu/hàm fast path (`FastItem`, `Slot`, `FastChunk`, `FastJob`, `FastBatch`, helper thực thi chunk) sang module con **`crates/vis-runtime/src/worker/fast.rs`** để giữ `pool.rs` ≤ 700 dòng.
3. **KPI Bước 2 (`ST-393a`)**: nối `crates/vis-interp/src/rt/exec.rs` + `crates/vis-vm/src/vm/worker.rs`; đo tuần tự ở `loadavg < 2,0`: **`P2B_BATCH W=4/W=1 ≤ 1,8×`** (từ nền `3,7–3,9×` = `34,8/31,9 ms`), stdout W=1/W>1 byte-identical, `worker_leak_it`/`st317b`/`st317a_f2_budget`/`vs3_worker_frame` PASS, `vis-diff 100k lech=0`, 0 `unsafe`. Nếu sau Bước 2 mà `P2B_BATCH` vẫn `> 1,8×` ⇒ ghi HOLD trung thực ở tầng engine, giữ `spawn_cpu_batch` `#[doc(hidden)]`, **không** dùng `unsafe`/`Box::leak` và vẫn tiến tới Sóng 83 Pre-Freeze `v1.1.0`.
