<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-022 — Structured concurrency & ergonomics async

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-875`; thi công theo lát `ST-844`, `ST-844b`, `ST-844c` |
| **Căn cứ** | `VD-875` §3; `Scheduler` frame/worker hiện có; `docs/xu-ly-bat-dong-bo.md` |
| **Phạm vi** | Không thêm `std.*` (giữ `API-STD = 420/27`); không đổi `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`; test mới trong aggregator sẵn có |

---

## 1. Hợp đồng ngôn ngữ

| Cú pháp | Kiểu | Ngữ nghĩa |
|---|---|---|
| `t.cancel() -> bool` | method `Task[T]` | Huỷ **hợp tác**, idempotent. `true` nếu lần gọi này chuyển task sang `Huy`; `false` nếu task đã `Xong`/đã huỷ. Task `Moi`/`Pending` bị gỡ khỏi ready/waiters/reg/timer/kênh; task `DangChay` chỉ ghi nhận request, xử lý ở safe point kế tiếp (frame). |
| `t.await_timeout(ms) -> T?` | method `Task[T]` | `ms = 0`: thăm dò tức thời (`Some` nếu đã xong). `ms > 0`: chỉ trong frame async; hết hạn trả `None`, task **không** bị huỷ. Ngoài frame `ms > 0` ⇒ `Err` dữ liệu, cùng chính sách `chan.recv_timeout`. |
| `task_all(xs: list[Task[T]]) -> list[T]` | builtin trần | Await theo đúng thứ tự list, giữ thứ tự kết quả; task trap ⇒ trap ngay (fail-fast). List rỗng ⇒ `[]`. |
| `task_race(xs: list[Task[T]]) -> T` | builtin trần | Trả kết quả task **hoàn thành trước**; các task còn lại **không** bị huỷ (người dùng tự `cancel` nếu muốn). List rỗng ⇒ trap `VS0501`. |
| `scope:` | khối | Ra khối bình thường ⇒ join mọi task con theo thứ tự tạo; thoát bất thường (trap/`return`/`break` xuyên khối) ⇒ huỷ anh em còn sống rồi mới thoát. Task con không được sống quá scope. |
| `spawn <biểu thức>` | `Task[T]` | `spawn f(…)` như cũ; mở thêm `spawn <closure/giá trị fn>` (phase C), kể cả lambda inline `spawn (fn…)(…)` và `--tên`. Capture **chỉ đọc** (ghi ⇒ `VS0413` tĩnh); `--workers > 1` với closure/Vm cấp chương trình ⇒ trap `VS0508` (không Sendable). |
| `async fn f(--ten: T, …)` | `Task[R]` | `--tên` được phép khi gọi async; thứ tự đối số theo khai báo, không theo vị trí gọi. |

`cancel`/`await_timeout` là **builtin method** trên `Task[T]` (bảng `builtin_method`), không phải
`std.task.*`, để không tăng module/API freeze. `task_all`/`task_race` là **builtin trần** cùng
nhóm `select_*` (SIGS), cũng không thuộc `API-STD`.

## 2. Ngữ nghĩa huỷ

- `TrangThai::Huy` đã có trong `vis-core`; await một task `Huy` trap **`VS0506`** với thông điệp
  "tác vụ đã bị huỷ" (dùng mã sẵn có, không thêm `API-CODES`).
- Huỷ `Moi`: gỡ khỏi `Scheduler.ready`; thân không bao giờ chạy.
- Huỷ `Pending` (frame): ghi `cancel_req`; `frame_cancel_process_for_test` (đổi tên thành API nội
  bộ `frame_cancel_process`) dọn waiter/reg/timer/kênh/HTTP handle tại safe point, đánh `Huy`,
  wake awaiter. Không cắt ngang một bước đang chạy.
- Huỷ `DangChay` trong run-to-completion (không frame) trả `false` + `Err`? Chốt: trả `false`,
  **không** trap; task chạy nốt (không thể cắt an toàn). Ghi rõ trong docs.
- `task_race` không huỷ loser ở phase A; nếu chủ dự án muốn "race-and-cancel" thì thêm
  `task_race_cancel` ở ADR sau (thay đổi ngữ nghĩa quan sát được).

## 3. `scope` — vì sao tách lát

Parser/HIR/tyck đã có nợ `scope:` trong `SPEC.md`; nhưng ngữ nghĩa đúng cần:
- `Scheduler` ghi scope hiện hành của từng task + danh sách con;
- interp/VM unwind khi `return`/`break`/trap xuyên khối, join/huỷ đúng thứ tự;
- frame evaluator và worker pool cùng tuân.

Đây là thay đổi xuyên 4 tầng, không thể gộp an toàn vào lát cancel. `ST-844` chốt hợp đồng và
làm phase A (cancel/timeout/all/race/named); `ST-844b` làm `scope`; `ST-844c` làm `spawn` closure.
Cả ba lát A/B/C đã xanh (kể cả `ST-844b2`/`ST-844c2`); `ST-844` chốt **DONE** ở `VD-880`.

## 4. `spawn` closure — giới hạn

- Phase C đã xong (`ST-844c`/`ST-844c2`); phase A giữ nguyên lỗi `VS0412` cho `spawn` không phải lời gọi hàm/closure.
- Khi mở: capture chỉ đọc; ghi vào capture là lỗi tĩnh (tránh writeback xuyên frame).
- `--workers > 1`: closure `Value::Fn`/`Value::Vm` không `Sendable` ⇒ trap `VS0508` (mã sẵn có).
- Không đổi `VBC1`; dùng builtin nội bộ `$spawnfn` (cùng khuôn `$tac_vu`) nếu cần.

## 4b. Triển khai phase C (`ST-844c`)

- `Task` thêm `ham: Option<Value>` (doc-hidden); `than = u32::MAX` khi thân là giá trị hàm.
  `Value`/ABI 32 B không đổi, `VBC1 = 2` không đổi.
- `Scheduler::spawn_fn` tạo task + đăng ký con scope như `spawn`; builtin nội bộ
  `$spawnfn(callee, args…)` (0 opcode) chặn `--workers > 1` bằng `Host::worker_parallel()`
  ⇒ `VS0508` trước khi tạo task.
- Thực thi: đường phẳng/Local chạy `Host::call` trong `await_task_off`; frame interp dựng
  `IFrame` từ `frame_body_static()` + env snapshot của closure; frame VM dựng `Th` từ
  `prepare_closure_env` (capture chỉ đọc).
- **`ST-844c2` (đã xong)**: `capture_tinh` báo `VS0413` khi thân closure ghi vào biến không
  khai trong closure (biến khai trong closure/for/if-let vẫn gán được), áp cho cả `spawn f(…)`
  lẫn lambda inline; `vis_hir::lambda_params` cung cấp bảng tĩnh `sym → tham số lambda` để
  tyck/codegen/interp xếp `--tên` của closure theo khai báo (sai/thiếu/thừa/trùng ⇒ `VS0412`
  tĩnh), parser mở `spawn (fn…)(…)`; closure spawn trong thân task worker chạy đúng W=1/2/4.
  Runtime vẫn cách ly bằng snapshot nên ghi trong task **không** xuyên ra ngoài.

## 5. Named args async

- Gỡ hai chỗ chặn tyck (`tyck/expr/call.rs`, `tyck/expr/mod.rs`) **kèm** sửa mọi điểm vứt
  `named` ở interp/VM/frame (materialize theo `FnSig` trước khi tạo task).
- Test parity interp ≡ VM cho `async fn f(a: int, --b: int = 2)` gọi `f(1, b: 3)`.
- Nếu chỉ gỡ tyck mà không sửa runtime ⇒ lệch byte; cấm.

## 6. Test đỏ-trước

1. `cancel` task `Moi` trước `await`: `await` trap `VS0506`; `cancel` lần hai trả `false`.
2. `cancel` task đang `recv`/`select`/HTTP trong frame: không deadlock, waiter/reg dọn sạch.
3. `await_timeout`: task xong trước hạn ⇒ `Some`; quá hạn ⇒ `None`; `ms=0` thăm dò; ngoài frame
   `ms>0` ⇒ `Err`.
4. `task_all`: giữ thứ tự; trap ở phần tử giữa ⇒ trap; list rỗng.
5. `task_race`: task nhanh thắng; không huỷ loser; list rỗng trap.
6. Named async args: parity interp ≡ VM; sai tên/thiếu đối số ⇒ lỗi tĩnh như hàm sync.
7. `scope`: join/huỷ anh em (ST-844b), spawn closure + `VS0508` (ST-844c).

## 6b. Triển khai phase B (`ST-844b`)

- **Sổ scope tập trung** ở `Scheduler`: `scopes` (handle → task con theo thứ tự tạo + `progress`)
  và `scope_stack` (`owner` → ngăn xếp handle). `owner = frame.current` khi chạy frame, ngược
  lại `0`. Mọi task tạo qua `Scheduler::tao` được ghi nhận làm con của scope trên cùng ⇒ không
  sửa từng call-site `spawn`/`$tac_vu`/`$spawn`.
- **Builtin nội bộ** (không thuộc `API-STD`, cùng khuôn `$kenh`/`$spawn`): `$scope_enter`,
  `$scope_exit`, `$scope_abort_one`. Không thêm opcode ⇒ giữ `VBC1 = 2`.
- **Interp recursive**: nhánh `HStmt::Scope` mở scope, chạy khối, `scope_exit` khi `Ctrl::Normal`,
  `scope_abort_one` khi `Break`/`Continue`/`Abort`.
- **Interp frame**: `Work::ScopeEnter/ScopeExit`; mỗi `CallFrame` giữ `scopes`, mỗi `LoopState`
  giữ `scope_base`; `DoReturn`/`DoBreak`/`DoContinue` huỷ scope mở thêm trước khi thoát; frame
  terminal huỷ mọi scope còn mở.
- **VM**: codegen `HStmt::Scope` phát `$scope_enter`/`$scope_exit`; `return`/`break`/`continue`
  phát `$scope_abort_one` đúng số scope từ vị trí nhảy; `Frame.scope_base` + `Return`/`Try` huỷ
  theo độ sâu; terminal `vm_frame` huỷ phần còn lại.
- **Huỷ cascade**: `frame_cancel_one(id)` gọi `scope_abort_all_sched(id)` trước khi huỷ task cha.
- **`ST-844b2` (đã xong)**: `Scheduler.scope_huy` đánh dấu task do scope huỷ ⇒
  `ap_dung_huy` nuốt outcome huỷ (flush output, `kq = None`), `flush_jobs` bỏ job `Huy` chưa gửi,
  `frame_final_join`/`final_join` chỉ surface lỗi không thuộc scope; `Frame.scope_base` của lời
  gọi lồng giữ scope caller (`Th::goi_ham_bytecode*`), nên `return` trong hàm con không huỷ scope
  của caller; interp frame dispatch `Value::Task` cho `t.cancel()`. Test `st844b2_scope_worker`
  4 ca ở W=2/4 (join, return/break/cancel, con trap, scope trong thân worker).

## 7. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Rò waiter/timer/reg khi huỷ | dùng `frame_cancel_one` sẵn có + test diag snapshot baseline |
| `race` không huỷ loser gây task sống ngoài ý | ghi rõ hợp đồng; `scope` là cách đóng gói |
| `cancel` giữa HTTP async | backend `cancel_task_handles` sẵn có; test riêng |
| `scope` xuyên function | tách ST-844b, không gộp |
| Named args lệch engine | materialize một nguồn trước khi tạo task; test parity |
