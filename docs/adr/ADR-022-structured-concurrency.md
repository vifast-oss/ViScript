<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-022 — Đồng thời có cấu trúc và tính công thái của bất đồng bộ

## Tóm tắt

Tài liệu này ghi nhận quyết định thiết kế nhằm hoàn thiện mô hình bất đồng bộ của ViScript theo hướng đồng thời có cấu trúc (*structured concurrency*). Quyết định được chấp thuận theo `VD-875` và được triển khai theo ba lát `ST-844` (phase A), `ST-844b` (phase B), `ST-844c` (phase C), cùng các lát hoàn thiện `ST-844b2` và `ST-844c2`; trạng thái hoàn tất của `ST-844` được chốt tại `VD-880`.

Phạm vi quyết định bao gồm: cơ chế huỷ tác vụ hợp tác, chờ có thời hạn, tổ hợp `task_all`/`task_race`, khối `scope:`, mở rộng `spawn` cho giá trị hàm/closure, và đối số có tên cho hàm bất đồng bộ. Quyết định không làm tăng bề mặt `std.*` (giữ `API-STD = 420/27`), không thay đổi `VBC1 = 2`, không thay đổi bố cục `Value = 32B`, và không bổ sung mã trong `API-CODES = 57`. Các kiểm thử mới được đặt trong aggregator sẵn có.

## Bối cảnh

Hạ tầng thực thi bất đồng bộ hiện có (khung `Scheduler`, mô hình frame/worker, và các ghi nhận trong `docs/xu-ly-bat-dong-bo.md`) đã cung cấp khả năng lập lịch và chờ tác vụ, nhưng còn thiếu các nguyên thủy cần thiết để biểu đạt vòng đời tác vụ một cách có kỷ luật: huỷ hợp tác, chờ có hạn mức thời gian, tổ hợp nhiều tác vụ, và ràng buộc phạm vi sống của tác vụ con.

Các thiếu hụt này tạo ra rủi ro thực dụng: tác vụ con có thể sống vượt quá ngữ cảnh sở hữu, việc dọn tài nguyên chờ (waiter/timer/kênh/đăng ký) khi huỷ thiếu một hợp đồng thống nhất, và cú pháp `spawn`/gọi hàm bất đồng bộ chưa đủ biểu đạt cho các mẫu sử dụng phổ biến. Đồng thời, hệ thống đang chịu các ràng buộc tương thích nghiêm ngặt (ABI/bytecode/bề mặt API/mã lỗi đóng băng), do đó lời giải cần tận dụng cơ chế sẵn có thay vì mở rộng bề mặt công khai.

Ngoài ra, một số dấu vết thiết kế đã tồn tại nhưng chưa có ngữ nghĩa thực thi đầy đủ (ví dụ nợ `scope:` trong `SPEC.md`), đòi hỏi quyết định phải phân tách lát triển khai theo mức độ xâm nhập xuyên tầng.

## Quyết định

### 1. Hợp đồng ngôn ngữ

| Cú pháp | Kiểu | Ngữ nghĩa quy định |
|---|---|---|
| `t.cancel() -> bool` | phương thức builtin của `Task[T]` | Huỷ theo cơ chế hợp tác, có tính lũy đẳng. Trả `true` nếu lần gọi chuyển tác vụ sang trạng thái `Huy`; trả `false` nếu tác vụ đã `Xong` hoặc đã bị huỷ. Tác vụ ở trạng thái `Moi`/`Pending` bị gỡ khỏi ready/waiters/reg/timer/kênh; tác vụ `DangChay` chỉ ghi nhận yêu cầu huỷ và được xử lý tại điểm an toàn kế tiếp (ranh giới frame). |
| `t.await_timeout(ms) -> T?` | phương thức builtin của `Task[T]` | `ms = 0`: thăm dò tức thời (`Some` nếu đã xong). `ms > 0`: chỉ hợp lệ trong frame async; khi hết hạn trả `None` và **không** huỷ tác vụ. Ngoài frame, `ms > 0` sinh lỗi dữ liệu `Err`, theo cùng chính sách với `chan.recv_timeout`. |
| `task_all(xs: list[Task[T]]) -> list[T]` | builtin trần | Chờ theo đúng thứ tự danh sách và bảo toàn thứ tự kết quả; nếu một tác vụ trap thì trap ngay (fail-fast). Danh sách rỗng trả `[]`. |
| `task_race(xs: list[Task[T]]) -> T` | builtin trần | Trả kết quả của tác vụ hoàn thành trước; các tác vụ còn lại **không** bị huỷ (người dùng tự gọi `cancel` nếu cần). Danh sách rỗng trap `VS0501`. |
| `scope:` | khối | Thoát khối theo đường bình thường: hợp nhất (join) mọi tác vụ con theo thứ tự tạo. Thoát bất thường (`trap`/`return`/`break` xuyên khối): huỷ các tác vụ anh em còn sống rồi mới thoát. Tác vụ con không được sống vượt quá phạm vi `scope`. |
| `spawn <biểu thức>` | `Task[T]` | Giữ nguyên `spawn f(…)`; mở rộng cho `spawn <closure/giá trị fn>` (phase C), kể cả lambda inline `spawn (fn…)(…)` và đối số `--tên`. Capture chỉ đọc (ghi bị chặn tĩnh bởi `VS0413`); với `--workers > 1`, closure/`Value::Fn`/`Value::Vm` cấp chương trình không `Sendable` và trap `VS0508`. |
| `async fn f(--ten: T, …)` | `Task[R]` | Cho phép đối số `--tên` khi gọi hàm bất đồng bộ; thứ tự đối số được xác định theo khai báo, không theo vị trí tại điểm gọi. |

`cancel` và `await_timeout` được hiện thực hóa như phương thức builtin trên `Task[T]` (bảng `builtin_method`), không phải `std.task.*`, nhằm không làm tăng module/API bị đóng băng. `task_all` và `task_race` là builtin trần cùng nhóm với `select_*` (SIGS), cũng không thuộc `API-STD`.

### 2. Ngữ nghĩa huỷ

- Trạng thái `TrangThai::Huy` đã tồn tại trong `vis-core`; việc `await` một tác vụ `Huy` gây trap `VS0506` với thông điệp "tác vụ đã bị huỷ" (tái sử dụng mã sẵn có, không bổ sung `API-CODES`).
- Huỷ tác vụ `Moi`: tác vụ bị gỡ khỏi `Scheduler.ready` và thân không bao giờ được thực thi.
- Huỷ tác vụ `Pending` (frame): hệ thống ghi nhận `cancel_req`; cơ chế `frame_cancel_process` (trước đây có tên thử nghiệm `frame_cancel_process_for_test`) dọn waiter/reg/timer/kênh/HTTP handle tại điểm an toàn, đánh dấu `Huy` và đánh thức tác vụ đang chờ. Quy trình không cắt ngang một bước đang chạy.
- Huỷ tác vụ `DangChay` trong chế độ run-to-completion (không frame): lời gọi trả `false` và không trap; tác vụ tiếp tục chạy đến hết do không thể cắt an toàn. Hành vi này được xem là giới hạn có chủ đích của cơ chế hợp tác.
- `task_race` ở phase A không huỷ tác vụ thua cuộc; nếu cần ngữ nghĩa "race-and-cancel", phương án được hoãn sang ADR sau (vì làm thay đổi ngữ nghĩa quan sát được).

### 3. Phân pha triển khai và quyết định kiến trúc

#### 3.1. Phase A (`ST-844`) — huỷ, timeout, tổ hợp, đối số có tên

Phase A chốt hợp đồng và hiện thực `cancel`/`await_timeout`/`task_all`/`task_race` cùng đối số có tên cho async. Lát này không đưa `scope` và `spawn` closure vào cùng một thay đổi để tránh mở rộng bề mặt rủi ro.

#### 3.2. Phase B (`ST-844b`, `ST-844b2`) — `scope`

`scope:` được tách thành lát riêng vì ngữ nghĩa đúng đòi hỏi thay đổi phối hợp xuyên bốn tầng (parser/HIR/tyck/runtime):

- Sổ scope tập trung tại `Scheduler`: `scopes` (handle → danh sách tác vụ con theo thứ tự tạo + `progress`) và `scope_stack` (`owner` → ngăn xếp handle). `owner = frame.current` khi chạy frame, ngược lại `0`. Mọi tác vụ tạo qua `Scheduler::tao` được ghi nhận làm con của scope trên cùng, do đó không cần sửa từng điểm gọi `spawn`/`$tac_vu`/`$spawn`.
- Builtin nội bộ (không thuộc `API-STD`, cùng khuôn `$kenh`/`$spawn`): `$scope_enter`, `$scope_exit`, `$scope_abort_one`. Không thêm opcode, giữ `VBC1 = 2`.
- Interp recursive: nhánh `HStmt::Scope` mở scope, chạy khối, gọi `$scope_exit` khi `Ctrl::Normal`, gọi `$scope_abort_one` khi `Break`/`Continue`/`Abort`.
- Interp frame: bổ sung `Work::ScopeEnter/ScopeExit`; mỗi `CallFrame` giữ `scopes`, mỗi `LoopState` giữ `scope_base`; `DoReturn`/`DoBreak`/`DoContinue` huỷ các scope mở thêm trước khi thoát; frame terminal huỷ mọi scope còn mở.
- VM: codegen `HStmt::Scope` phát `$scope_enter`/`$scope_exit`; `return`/`break`/`continue` phát `$scope_abort_one` đúng số scope từ vị trí nhảy; `Frame.scope_base` + `Return`/`Try` huỷ theo độ sâu; terminal `vm_frame` huỷ phần còn lại.
- Huỷ dây chuyền: `frame_cancel_one(id)` gọi `scope_abort_all_sched(id)` trước khi huỷ tác vụ cha.
- Hoàn thiện `ST-844b2`: `Scheduler.scope_huy` đánh dấu tác vụ bị huỷ do scope ⇒ `ap_dung_huy` nuốt outcome huỷ (flush output, `kq = None`), `flush_jobs` bỏ job `Huy` chưa gửi, `frame_final_join`/`final_join` chỉ bề mặt hoá lỗi không thuộc scope; `Frame.scope_base` của lời gọi lồng giữ scope caller (`Th::goi_ham_bytecode*`) nên `return` trong hàm con không huỷ scope của caller; interp frame dispatch `Value::Task` cho `t.cancel()`. Kiểm thử `st844b2_scope_worker` gồm 4 ca ở W=2/4 (join, return/break/cancel, con trap, scope trong thân worker).

#### 3.3. Phase C (`ST-844c`, `ST-844c2`) — `spawn` closure

- `Task` bổ sung trường `ham: Option<Value>` (doc-hidden); `than = u32::MAX` khi thân là giá trị hàm. Bố cục `Value`/ABI 32 B không đổi, `VBC1 = 2` không đổi.
- `Scheduler::spawn_fn` tạo task và đăng ký con scope như `spawn`; builtin nội bộ `$spawnfn(callee, args…)` (0 opcode) chặn `--workers > 1` bằng `Host::worker_parallel()` ⇒ `VS0508` trước khi tạo task.
- Thực thi: đường phẳng/Local chạy `Host::call` trong `await_task_off`; frame interp dựng `IFrame` từ `frame_body_static()` + snapshot môi trường của closure; frame VM dựng `Th` từ `prepare_closure_env` (capture chỉ đọc).
- Hoàn thiện `ST-844c2`: `capture_tinh` báo `VS0413` khi thân closure ghi vào biến không khai báo trong closure (biến khai báo trong closure/for/if-let vẫn gán được), áp dụng cho cả `spawn f(…)` lẫn lambda inline; `vis_hir::lambda_params` cung cấp bảng tĩnh `sym → tham số lambda` để tyck/codegen/interp xếp `--tên` của closure theo khai báo (sai/thiếu/thừa/trùng ⇒ `VS0412` tĩnh); parser mở `spawn (fn…)(…)`; closure spawn trong thân task worker chạy đúng ở W=1/2/4. Runtime vẫn cách ly bằng snapshot nên ghi trong task không xuyên ra ngoài.

#### 3.4. Đối số có tên cho async

Quyết định gỡ hai điểm chặn tại tyck (`tyck/expr/call.rs`, `tyck/expr/mod.rs`) và đồng thời sửa mọi điểm runtime từng bỏ qua `named` ở interp/VM/frame (vật chất hóa đối số theo `FnSig` trước khi tạo task). Việc chỉ gỡ tyck mà không sửa runtime bị cấm vì gây lệch byte giữa các engine.

## Lý do và phương án thay thế

1. **Không đưa vào `std.task.*`**: các thao tác `cancel`/`await_timeout` là hành vi gắn trực tiếp với giá trị `Task[T]` và cần tích hợp với scheduler/frame; đặt ở builtin method/builtin trần giữ `API-STD` đóng băng và tránh mở bề mặt module mới.

2. **Không thêm opcode/không đổi ABI**: các điểm vào `$scope_enter/$scope_exit/$scope_abort_one/$spawnfn` dùng cơ chế builtin nội bộ đã có, giữ `VBC1 = 2` và `Value = 32B`, giảm rủi ro tương thích bytecode.

3. **Huỷ hợp tác thay vì cưỡng bức**: hệ thống chỉ ghi nhận yêu cầu huỷ và xử lý tại điểm an toàn; điều này phù hợp với mô hình frame/worker hiện có và tránh trạng thái không nhất quán của waiter/timer/kênh. Phương án cắt ngang cưỡng bức bị loại bỏ vì không an toàn với tài nguyên đang chờ.

4. **`task_race` không huỷ loser ở phase A**: lựa chọn này giữ ngữ nghĩa tối thiểu, dễ quan sát và tránh dọn dẹp ngầm. Phương án "race-and-cancel" được xem là thay đổi ngữ nghĩa quan sát được, vì vậy bị hoãn sang ADR sau (`task_race_cancel`) nếu có nhu cầu.

5. **Tách `scope` thành lát riêng**: parser/HIR/tyck đã có nợ cú pháp, nhưng ngữ nghĩa đúng cần sổ scope trong `Scheduler`, quy tắc unwind ở interp/VM khi `return`/`break`/`trap` xuyên khối, và hành vi nhất quán giữa frame evaluator và worker pool. Gộp vào lát cancel sẽ tạo thay đổi xuyên bốn tầng với bán kính rủi ro cao.

6. **`spawn` closure chỉ cho capture chỉ đọc**: capture ghi tạo nguy cơ writeback xuyên frame và phá vỡ tính cô lập; do đó bị chặn tĩnh (`VS0413`). Với `--workers > 1`, closure/`Vm` cấp chương trình không `Sendable` nên bị chặn bằng `VS0508` thay vì cho phép chia sẻ ngầm.

7. **Đối số có tên async phải vật chất hóa một nguồn**: nếu chỉ nới tyck mà không sửa interp/VM/frame, các engine sẽ lệch hành vi/byte. Vì vậy quyết định yêu cầu sửa đồng bộ đường materialize theo `FnSig` trước khi tạo task.

## Hệ quả

### Tác động tích cực

- Cung cấp hợp đồng vòng đời tác vụ rõ ràng hơn: huỷ hợp tác, chờ có hạn, tổ hợp và phạm vi sở hữu tác vụ con.
- Giảm rò tài nguyên chờ nhờ lộ trình dọn waiter/reg/timer/kênh/HTTP handle tại điểm an toàn.
- Mở rộng khả năng biểu đạt của `spawn` và lời gọi async mà không phá vỡ các ràng buộc ABI/API/bytecode.

### Ràng buộc và lưu ý vận hành

- Huỷ là hợp tác, không đảm bảo dừng tức thời tác vụ `DangChay` ở chế độ không frame.
- `task_race` không tự huỷ tác vụ thua cuộc; việc đóng gói vòng đời nên dựa vào `scope` hoặc huỷ tường minh.
- Closure spawn chịu ràng buộc capture chỉ đọc và ràng buộc `Sendable` khi chạy nhiều worker.
- Đối số có tên async phải giữ tương đương ngữ nghĩa giữa interp và VM.

### Điều kiện kiểm chứng đã được quy định

1. `cancel` tác vụ `Moi` trước `await`: `await` trap `VS0506`; lần `cancel` thứ hai trả `false`.
2. `cancel` tác vụ đang `recv`/`select`/HTTP trong frame: không deadlock, waiter/reg được dọn sạch.
3. `await_timeout`: tác vụ xong trước hạn ⇒ `Some`; quá hạn ⇒ `None`; `ms=0` thăm dò; ngoài frame `ms>0` ⇒ `Err`.
4. `task_all`: giữ thứ tự; trap ở phần tử giữa ⇒ trap; danh sách rỗng.
5. `task_race`: tác vụ nhanh thắng; không huỷ loser; danh sách rỗng trap.
6. Đối số có tên async: tương đương interp ≡ VM; sai tên/thiếu đối số ⇒ lỗi tĩnh như hàm đồng bộ.
7. `scope`: join/huỷ anh em (ST-844b), spawn closure + `VS0508` (ST-844c).

### Rủi ro và biện pháp giảm thiểu

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| Rò waiter/timer/reg khi huỷ | Tái sử dụng `frame_cancel_one` sẵn có; kiểm thử ảnh chụp chẩn đoán baseline. |
| `race` không huỷ loser gây tác vụ sống ngoài ý muốn | Ghi rõ hợp đồng; dùng `scope` làm cơ chế đóng gói vòng đời. |
| `cancel` xen giữa HTTP async | Dựa trên backend `cancel_task_handles` sẵn có; bổ sung kiểm thử riêng. |
| `scope` xuyên function làm tăng độ phức tạp | Tách `ST-844b`, không gộp vào phase A. |
| Đối số có tên async lệch giữa các engine | Vật chất hóa một nguồn trước khi tạo task; kiểm thử tương đương interp ≡ VM. |

## Trạng thái

**ACCEPTED** — quyết định được chốt bởi `VD-875`. Phạm vi phase A/B/C đã được triển khai theo `ST-844`, `ST-844b`, `ST-844c` (kể cả `ST-844b2`, `ST-844c2`); `ST-844` được chốt hoàn tất tại `VD-880`.

## Tham chiếu

- Quyết định chấp thuận: `VD-875` (và mốc chốt hoàn tất `VD-880`).
- Các lát triển khai: `ST-844`, `ST-844b`, `ST-844c`, `ST-844b2`, `ST-844c2` (định danh lịch sử, giữ nguyên).
- Tài liệu ngữ cảnh: `docs/xu-ly-bat-dong-bo.md`, `SPEC.md`.
- Thành phần hiện hữu liên quan: `Scheduler`, frame/worker runtime, `vis-core` (`TrangThai::Huy`).
- Mã chẩn đoán và ràng buộc được nhắc trong quyết định: `VS0412`, `VS0413`, `VS0501`, `VS0506`, `VS0508`; ràng buộc `API-STD = 420/27`, `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`.
