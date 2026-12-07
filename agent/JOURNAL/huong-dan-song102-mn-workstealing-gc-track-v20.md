<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Sóng 102 (`ST-411a..c`) trên `track/v2.0` — `ADR-012` Pha 2 + Pha 3 (`#12`: `SendValue`/`SharedChan`, M:N Work-Stealing & `CycleTracker` 0 `unsafe`)

> **Quyết định chủ quản**: [`VD-479`](../DECISIONS.md) (A0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-07).
> **Bản thiết kế chuẩn**: [`docs/adr/ADR-012-vs4-concurrency-gc-chan0.md`](../../docs/adr/ADR-012-vs4-concurrency-gc-chan0.md) (§2.2 Pha 2 & §2.3 Pha 3).
> **Mục tiêu chiến lược**: Khép **mục nợ `chuyển VS3` CUỐI CÙNG (`#12`)** trên `origin/track/v2.0` (nâng tổng đóng lên **9/9** `chuyển VS3` — sau Sóng 102 chỉ còn Sóng 103 Pha 3 của `ADR-013`/`ADR-014` để cắt **`v2.0.0-beta.1`**!).

---

## 0. Ràng buộc Cứng (KHÔNG NGOẠI LỆ)

1. **Cách ly nhánh tuyệt đối**: Làm việc và push **CHỈ** lên **`origin/track/v2.0`** (bắt đầu từ `48964c45`). **CẤM** chạm, merge, hay push `origin/main` (`1.4.x` ổn định, bất biến). **CẤM** đụng tag `v1.0.0`–`v1.4.1`, **CẤM** xoá `origin/plan/st309-qa@623f3ba5`.
2. **Bất biến kiến trúc**:
   - **0 `unsafe`** (`#![forbid(unsafe_code)]`, R2).
   - **0 phụ thuộc Cargo bên thứ ba mới** (chỉ dùng `std::sync::{Arc, Mutex, Condvar}`, `std::collections::VecDeque`, `std::rc::{Rc, Weak}`).
   - **Giữ cứng DAG 24 crate / 5 tầng** (`./bin/vis-dag-check` OK).
   - **Giữ cứng `size_of::<Value>() == 32`** (`crates/vis-core/src/value/mod.rs:744-750`).
   - **Giữ trần R1 (≤ 1.000 dòng/tệp)** — tách `send.rs`, `gc.rs`, `steal.rs` thay vì phình `mod.rs`/`pool.rs`!
   - **Giữ trần R8 = `40/40`** — **CẤM tạo tệp `.rs` cấp 1 mới** trong `tests/`; mọi test mới thêm vào unit test trong crate hoặc module con của aggregator hiện có (`crates/vis-cli/tests/worker_it/`, `crates/vis-conformance/tests/worker_api_it/`, `crates/vis-cli/tests/async_it/`).
   - **Giữ `BLOCK_COUNT = 31`** — không thêm khối fenced `vis` trong `docs/`.
   - **Commit message tiếng Việt có dấu UTF-8 đầy đủ** (`VD-453`), tách rõ **3 commit tuyến tính**: `[ST-411a]`, `[ST-411b]`, `[ST-411c]`.
3. **5 bẫy kiến trúc A0 đã soi sẵn — BẮT BUỘC tránh từ đầu**:
   - **Bẫy 1 (`BATCH_CHUNK = 512` ở `crates/vis-runtime/src/worker/fast.rs:115,209`)**: Công thức `(i / 512) % n` gom toàn bộ `< 512` task nặng vào **một worker 0 duy nhất**, khiến workload 4–64 task CPU nặng chạy `1,0×`! Phải thay bằng hàng đợi **Work-Stealing** + kích thước lô động.
   - **Bẫy 2 (`CrossWrite` giả cho `Value::Chan` ở `vis-interp/src/interp/worker.rs:186` & `vis-vm/src/vm/worker.rs:471`)**: `Value::eq_value` giữa hai `Value::Chan` trả `false` (`show_eq.rs`). Nếu biến top-level `let ch = chan[int](4)` được chụp snapshot vào worker, so sánh `old.eq_value(new)` cuối task sẽ báo giả `VS0509 CrossWrite`! Phải coi hai `Value::Chan(a)` và `Value::Chan(b)` cùng trỏ chung `SharedChan` (`Arc::ptr_eq`) hoặc cùng `Rc::ptr_eq` là **không đổi (`same = true`)**.
   - **Bẫy 3 (`Scheduler.kenh: Vec<Rc<RefCell<Chan>>>` ở `crates/vis-runtime/src/rt/sched/scheduler.rs:27`)**: `Scheduler.kenh` giữ mạnh `Rc` tới **mọi** kênh tạo ra suốt phiên, ngăn `CycleTracker` thu hồi các chu trình kênh và gây rò tuyến tính ở stress test 10.000 kênh! Phải đổi `Scheduler.kenh` sang `Vec<Weak<RefCell<Chan>>>` kèm `next_chan_id: u32` (cắt tỉa `Weak` chết khi `len > 256`).
   - **Bẫy 4 (Soundness Bacon–Rajan với container `Rc` bất biến chia sẻ ra ngoài `live`)**: Trong `CycleTracker`, một `Rc<Closure>`/`Rc<Vec>`/`Rc<VisMap>`/`Rc<VisRecord>`/`Rc<VisEnum>` nằm trong nút `Env`/`Chan` chết vẫn có thể đang có tham chiếu sống từ bên ngoài `live`. Chỉ trừ `ext_rc` của các cạnh đi qua container trung gian khi **`internal_container_refs[ptr] == Rc::strong_count(container)`** (và trừ **đúng 1 lần** cho mỗi container đó) để **không bao giờ** xoá nhầm dữ liệu đang sống!
   - **Bẫy 5 (Biên dịch chéo & runtime WASI `wasm32-wasip1` / `wasm32-unknown-unknown`)**: Trong `WorkerPool`, bọc nhánh spawn OS thread bằng `#[cfg(not(target_arch = "wasm32"))]` (trên `wasm32` luôn dùng `PoolMode::Sequential`) để `./bin/vis-targets --wasm` xanh 100% (0 lỗi check, 0 panic WASI).

---

## 1. Commit 1 — `[ST-411a]`: Nâng cấp `SendValue` (`Arc<str>`/`Arc<[u8]>`, `SharedChan`) & Kênh Xuyên Luồng An toàn

### 1.1 Đưa `SendValue` + `SharedChan` về tầng đáy `crates/vis-core/src/value/send.rs`
- Tạo `crates/vis-core/src/value/send.rs` (và khai `mod send; pub use send::{SendValue, SharedChan, SharedChanErr};` trong `crates/vis-core/src/value/mod.rs`).
- Định nghĩa `SendValue` (`Send + Sync + Clone + Debug + PartialEq`, kiểm compile-time `fn _assert_send_sync<T: Send + Sync>() {}` cho `SendValue` và `SharedChan`):
  - Giữ đủ biến thể hiện có, nâng cấp **zero-copy**:
    - `Str(Arc<str>)`
    - `Bytes(Arc<[u8]>)`
    - `Path(Arc<str>)`
    - Thêm **`Chan(Arc<SharedChan>)`**!
  - Cung cấp helper constructor gọn gàng (`SendValue::str(impl Into<Arc<str>>)`, `SendValue::bytes(impl Into<Arc<[u8]>>)`, `SendValue::path(impl Into<Arc<str>>)`) để lời gọi gọn và sạch.
  - `PartialEq` cho `SendValue::Chan(a), SendValue::Chan(b)` so sánh `Arc::ptr_eq(a, b)`.
- Định nghĩa `SharedChan` (`Send + Sync + Debug`, 0 `unsafe`, **1 `Mutex<SharedChanInner>` duy nhất** + `cv_send: Condvar` + `cv_recv: Condvar` để loại trừ ABBA deadlock):
  - Hỗ trợ **cả kênh đệm (`cap >= 1`) lẫn kênh rendezvous (`cap == 0`)** xuyên OS thread:
    - `pub fn new(id: u32, cap: usize) -> Self`
    - `pub fn from_local(id: u32, cap: usize, closed: bool, buf: VecDeque<SendValue>) -> Self`
    - `pub fn id(&self) -> u32`, `pub fn cap(&self) -> usize`
    - `pub fn send(&self, v: SendValue, timeout: Option<Duration>) -> Result<bool, SharedChanErr>` (`Closed` ⇒ `Err(SharedChanErr::Closed)`; `cap > 0` chờ còn chỗ; `cap == 0` xếp `(token, v)` vào `pending_sends`, gọi `cv_recv.notify_one()`, chờ `taken_sends.remove(&token)` hoặc `closed` hoặc hết `timeout` ⇒ nếu timeout/closed gỡ token chưa taken rồi trả `Ok(false)` / `Err(Closed)`).
    - `pub fn recv(&self, timeout: Option<Duration>) -> Option<SendValue>` (`cap > 0` pop `buf` + `cv_send.notify_one()`; `cap == 0` pop `pending_sends` ⇒ chèn `token` vào `taken_sends` + `cv_send.notify_all()`; đóng & rỗng hoặc hết giờ ⇒ `None`).
    - `pub fn close(&self)` (`closed = true; cv_send.notify_all(); cv_recv.notify_all()`).
- Gắn vào `crates/vis-core/src/value/runtime.rs`:
  - Thêm trường `pub shared: Option<Arc<SharedChan>>` vào `pub struct Chan` (mặc định `None` khi tạo kênh cục bộ — **0 overhead** cho đơn luồng và **giữ nguyên `size_of::<Value>() == 32`**!).
  - Thêm `Chan::from_shared(sh: Arc<SharedChan>) -> Self`.

### 1.2 Chuyển đổi `Value ↔ SendValue` & Nối `vis-runtime/src/rt/chan.rs` + Vá Bẫy 2
- Trong `crates/vis-runtime/src/worker/proto.rs`:
  - Re-export `pub use vis_core::value::{SendValue, SharedChan, SharedChanErr};` (giữ 100% tương thích API công khai `vis_runtime::worker::SendValue`!).
  - Cập nhật `SendValue::to_value` và `impl ToSend for Value`:
    - `Value::Str(s)` → `SendValue::Str(Arc::from(s.as_str()))`, ngược lại `s.as_ref().to_string()`.
    - `Value::Bytes(b)` → `SendValue::Bytes(Arc::from(b.as_slice()))`, ngược lại `b.as_ref().to_vec()`.
    - `Value::Path(s)` → `SendValue::Path(Arc::from(s.as_str()))`, ngược lại `s.as_ref().to_string()`.
    - **`Value::Chan(c)`**:
      1. Đọc `c.borrow().shared.clone()`: nếu `Some(sh)` ⇒ trả `Ok(SendValue::Chan(sh))`.
      2. Nếu `None` ⇒ promote tại chỗ: chuyển toàn bộ phần tử hiện có trong `ch.buf` sang `VecDeque<SendValue>` bằng `ToSend::to_send` (nếu có phần tử không Sendable ⇒ trả `Err(VS0508)` và **không làm hỏng `ch.buf`**!), tạo `sh = Arc::new(SharedChan::from_local(ch.id, ch.cap, ch.closed, send_buf))`, xoá `ch.buf` cũ, gán `ch.shared = Some(Arc::clone(&sh))`, trả `Ok(SendValue::Chan(sh))`!
    - **`SendValue::Chan(sh)` → `Value`**: `Value::Chan(Rc::new(RefCell::new(Chan::from_shared(Arc::clone(sh)))))`.
    - Giữ nguyên `VS0508` cho `Range`/`Builtin`/`Fn`/`Vm`/`Task`/`Cap` (mọi test `st317b_worker_orchestrate.rs` phải tiếp tục PASS nguyên văn!).
- Trong `crates/vis-runtime/src/rt/chan.rs::method`:
  - Ngay đầu `method(...)`: lấy `let shared = c.borrow().shared.clone();` (nhả borrow `RefCell` ngay trước khi chặn!).
  - Nếu `Some(sh)` ⇒ xử lý cả 5 phương thức trên `SharedChan`:
    - `"send"` ⇒ `v.to_send()` (lỗi ⇒ trap `RT` nêu `VS0508`), gọi `sh.send(sv, None)` (`Err(Closed)` ⇒ `SEND_CLOSED` `VS0504`).
    - `"recv"` ⇒ `match sh.recv(None) { Some(sv) => Ok(Value::some(sv.to_value())), None => Ok(Value::none()) }`.
    - `"send_timeout"` ⇒ kiểm `tham_so_timeout` (`ms < 0` ⇒ `VS0501`), `sh.send(sv, Some(Duration::from_millis(ms as u64)))` (`Ok(b)` ⇒ `Value::Bool(b)`, `Err(Closed)` ⇒ `Value::Bool(false)` theo hợp đồng VS3-2b).
    - `"recv_timeout"` ⇒ kiểm `tham_so_timeout` (`ms < 0` ⇒ `VS0501`), `sh.recv(Some(Duration::from_millis(ms as u64)))` (`Some(sv)` ⇒ `Value::some(sv.to_value())`, `None` ⇒ `Value::none()`).
    - `"close"` ⇒ `sh.close(); Ok(Value::Unit)`.
  - Nếu `shared.is_none()` ⇒ đi **nguyên văn** đường cục bộ hiện có (không đổi bất kỳ dòng nào của đường đơn luồng/frame!).
- **Vá Bẫy 2 (`CrossWrite` giả cho `Value::Chan` top-level)**:
  - Tạo helper `same_top_val(a: &Value, b: &Value) -> bool` dùng ở `crates/vis-interp/src/interp/worker.rs:186` và `crates/vis-vm/src/vm/worker.rs:471`:
    - Nếu `(Value::Chan(x), Value::Chan(y))`: trả `Rc::ptr_eq(x, y)` hoặc cả hai có `shared = Some(sx), Some(sy)` với `Arc::ptr_eq(&sx, &sy)`.
    - Các kiểu khác: `a.eq_value(b)`.
- Cập nhật 4 tệp test/example gọi trực tiếp `SendValue::Str(...)` (`crates/vis-conformance/tests/worker_api_it/vs3_worker.rs`, `crates/vis-cli/examples/{vs3_worker_bench,vs3_worker_map_probe,vs3_worker_soak}.rs`).

### 1.3 Kiểm thử bắt buộc cho `ST-411a` (0 binary R8 mới)
1. Unit test trong `vis-core/src/value/send.rs`:
   - Compile-time `Send + Sync` cho `SendValue` & `SharedChan`; `size_of::<Value>() == 32`.
   - Zero-copy `SendValue::Str` & `SendValue::Bytes`: `.clone()` giữ `Arc::ptr_eq` trên payload 1 MB.
   - `SharedChan` đa luồng: (a) `cap = 4` với 4 producer × 500 phần tử + 4 consumer, kiểm đủ tổng; (b) `cap = 0` rendezvous 2 producer + 2 consumer xuyên OS thread; (c) `close()` đánh thức sender (`Err(Closed)`) và receiver (`None`); (d) `send_timeout`/`recv_timeout` hết giờ trả `Ok(false)`/`None`.
2. Tích hợp trong `crates/vis-conformance/tests/worker_api_it/vs3_worker_eval_vm.rs` (hoặc `vs3_worker_eval_parallel.rs`):
   - Chương trình ViScript chạy trên **cả interp & VM** với `W=4`: `main` tạo `chan[int](4)` và `chan[int](0)`, truyền vào `spawn` worker gửi/nhận xuyên luồng thật, so khớp kết quả `W=1 ≡ W=4` byte-bằng!
3. Commit `[ST-411a] triển khai ADR-012 Pha 2A trên track/v2.0: nâng cấp SendValue zero-copy (Arc<str>/Arc<[u8]>) và kênh xuyên luồng SharedChan (VD-479)`.

---

## 2. Commit 2 — `[ST-411b]`: Bộ Lập Lịch M:N Work-Stealing Thuần `std` + `VIS_WORKERS` + Nối `ADR-002` + KPI `≥ 1,6×`

### 2.1 Kiến trúc Work-Stealing Thuần `std` (`crates/vis-runtime/src/worker/steal.rs`)
- Tạo tệp mới `crates/vis-runtime/src/worker/steal.rs` (khai trong `worker/mod.rs`) giữ `pool.rs` ≤ 700 dòng (R1):
  - `pub(crate) struct StealPool<T>`:
    - `locals: Vec<Mutex<VecDeque<T>>>` (mỗi worker `0..W` có 1 deque cục bộ).
    - `global: Mutex<GlobalQueue<T>>` (`queue: VecDeque<T>`, `closed: bool`, `pending: usize`).
    - `cv: Condvar` (đánh thức worker đang ngủ khi có việc mới hoặc khi `close()`).
  - Các phép toán:
    - `push_local(worker_idx: usize, item: T)` / `push_global(item: T)` / `push_many_balanced(items: Vec<T>)`: phân tán đều ban đầu vào các deque + tăng `pending` + `cv.notify_all()` (hoặc `notify_one()`).
    - `pop_or_steal(worker_idx: usize) -> Option<T>`:
      1. Thử `locals[worker_idx].lock()` → `pop_front()` (nếu có ⇒ trả `Some(item)`).
      2. Thử `global.lock()` → nếu `!queue.is_empty()` rút 1 item (và nếu còn nhiều, rút thêm tối đa `(len / W).clamp(0, 8)` vào `locals[worker_idx]`) ⇒ trả `Some(item)`.
      3. **Work-stealing**: duyệt vòng các victim `k = 1..W`, `victim = (worker_idx + k) % W`: thử `locals[victim].try_lock()` (tránh nghẽn nếu victim đang bận) → nếu victim có việc, đánh cắp từ đuôi (`pop_back()`; nếu `len >= 4`, đánh cắp nửa đuôi vào `locals[worker_idx]` rồi trả 1 item!).
      4. Nếu tất cả rỗng: lock `global`, kiểm tra lại `pending == 0 && closed` ⇒ trả `None` (thoát sạch); nếu chưa đóng và vẫn không có việc (kiểm tra nhanh 1 vòng `locals` tránh mất tín hiệu wakeup) ⇒ `cv.wait_timeout(g, Duration::from_millis(2))` để không bao giờ busy-spin 100% CPU và không bao giờ ngủ quên!
    - `close()`: lock `global`, đặt `closed = true`, `cv.notify_all()`.
  - **Cổng WASI (Bẫy 5)**: trong `WorkerPool::new_inner`:
    - Trên `#[cfg(target_arch = "wasm32")]`: luôn chọn `PoolMode::Sequential` (không gọi `std::thread::spawn`).
    - Trên `#[cfg(not(target_arch = "wasm32"))]`: với `workers > 1`, dựng `Arc<StealPool<Job>>` và spawn `workers` OS thread chạy `worker_steal_loop(wi, steal, out_tx, budget)`.
- **Vá Bẫy 1 (`BATCH_CHUNK = 512` ở `worker/fast.rs`)**:
  - Trong `spawn_shared_batch` và `spawn_cpu_batch` (`crates/vis-runtime/src/worker/fast.rs`):
    - Tính kích thước lô động:
      - Khi `n_jobs <= workers * 8`: `chunk_size = 1` (đẩy từng task riêng để các worker rảnh **đánh cắp được từng task nặng một**!).
      - Khi `n_jobs > workers * 8`: `chunk_size = n_jobs.div_ceil(workers * 4).clamp(1, BATCH_CHUNK)`.
    - Đẩy các `Job` vào `StealPool` phân tán đều qua các `locals[i % workers]`, thay vì dồn hết vào `txs[0]`!
- **Bổ sung gom lô cho VM (`crates/vis-vm/src/vm/worker.rs`)**:
  - Hiện `vis-interp/src/rt/exec.rs` đã gom `pending` + `flush_jobs` (`spawn_shared_batch`), còn `vis-vm/src/vm/worker.rs:176` vẫn gọi `spawn_shared` từng cái. Đồng bộ `vis-vm/src/vm/worker.rs` hỗ trợ gom lô `pending` + `flush_jobs` tương tự `vis-interp` để VM tận dụng trọn vẹn `StealPool` và parity tốc độ interp ↔ VM!

### 2.2 Hỗ trợ Biến Môi Trường `VIS_WORKERS` (`crates/vis-cli/src/cli/run_cmd.rs` & `run.rs`)
- Trong `crates/vis-cli/src/cli/run_cmd.rs`:
  - Theo dõi cờ `da_dat_workers: bool` khi gặp `--workers <N>`.
  - Nếu `!da_dat_workers`, đọc `std::env::var("VIS_WORKERS")`:
    - Không đặt hoặc rỗng ⇒ mặc định `workers = 1` (bảo toàn 100% tương thích I/O/mut global & `vis-diff 100k` tất định).
    - `"auto"` (không phân biệt hoa thường) ⇒ `std::thread::available_parallelism().map(|n| n.get().clamp(1, 16)).unwrap_or(1)`.
    - Số nguyên `>= 1` ⇒ dùng giá trị đó (`VIS_WORKERS=1` ép tất định 1 luồng).
    - `"0"` hoặc sai định dạng ⇒ in thông báo lỗi rõ ra stderr và trả `ExitCode::from(2)`.
  - Cập nhật `usage_run()` trong `crates/vis-cli/src/cli/run.rs` mô tả `VIS_WORKERS` (`1` tất định / `<N>` / `auto`; `--workers` ghi đè `VIS_WORKERS`).

### 2.3 Kiểm thử & Đo KPI Bắt buộc cho `ST-411b` (0 binary R8 mới)
1. **Unit test work-stealing thật** trong `crates/vis-runtime/src/worker/pool_tests.rs`:
   - Bơm 1 task chậm (~40 ms) + 15 task vừa (~5 ms) vào worker 0 (hoặc qua `spawn_shared_batch` 16 task trên `W=4`): xác nhận có `≥ 2` `std::thread::ThreadId` khác nhau tham gia thực thi và toàn bộ 16 outcome trả về đầy đủ đúng thứ tự spawn!
   - Test `StealPool` đóng sạch không treo khi chưa có job / sau khi chạy xong.
2. **Test CLI `VIS_WORKERS`** trong `crates/vis-cli/tests/worker_it/vs3_worker_frame.rs`:
   - `VIS_WORKERS=1`, `VIS_WORKERS=4`, `VIS_WORKERS=auto` chạy thành công và stdout byte-bằng nhau.
   - `VIS_WORKERS=0` & `VIS_WORKERS=abc` trả exit 2.
   - `--workers 2` ghi đè `VIS_WORKERS=0` (hoặc `VIS_WORKERS=4`) thành công.
3. **KPI Đa nhân CPU-bound `≥ 1,6×` (`ADR-012` §2.2)**:
   - Thêm ca đo CPU-bound (8 task `async fn` tính toán nặng thuần CPU trên cả interp & VM, so `W=1` vs `W=4`) vào `crates/vis-conformance/tests/worker_api_it/vs3_worker_eval_vm.rs` (guard `if std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) >= 2` và chạy nhanh trong debug, chỉ assert tỷ lệ chặt khi release hoặc qua env `VIS_BENCH_KPI=1` để không flake khi gate chạy song song toàn bộ test!).
   - **Bắt buộc đo thật bằng bản release yên tĩnh trên `ps`** (`cargo build --release -p vis-cli` rồi đo `vis run --vm --time` với `VIS_WORKERS=1` vs `VIS_WORKERS=4` trên 8 task CPU-bound, và `VIS_BENCH_KPI=1 cargo test --release -p vis-conformance --test worker_api_it`!): ghi lại số thật `t_w1`, `t_w4`, **`speedup = t_w1 / t_w4 >= 1.6x`** vào báo cáo cuối Sóng 102!
4. Chạy `cargo test -p vis-conformance --test worker_leak_it` (50k task): **PASS, 0 rò thread/FD/RSS**.
5. Commit `[ST-411b] triển khai ADR-012 Pha 2B trên track/v2.0: bộ lập lịch M:N Work-Stealing thuần std, biến VIS_WORKERS, gom lô VM và xác minh KPI đa nhân >= 1.6x (VD-479)`.

---

## 3. Commit 3 — `[ST-411c]`: Bộ Thu Gom Chu Trình Cục Bộ `CycleTracker` 0 `unsafe` (`ADR-012` Pha 3 — Khép Trọn `#12`)

### 3.1 Cài đặt `CycleTracker` tại `crates/vis-core/src/value/gc.rs` (0 `unsafe`, 0 dep mới)
- Tạo `crates/vis-core/src/value/gc.rs` (và khai `pub mod gc;` trong `crates/vis-core/src/value/mod.rs`).
- Mỗi luồng OS (main hoặc từng worker) có một `CycleTracker` `thread_local!`:
  - Lưu `nodes: Vec<TrackedNode>` với:
    ```rust
    enum TrackedNode {
        Env(Weak<RefCell<HashMap<u32, Value>>>),
        Chan(Weak<RefCell<Chan>>),
    }
    ```
  - Lưu `threshold: usize` (khởi đầu `DEFAULT_THRESHOLD = 1024`), `total_collected: usize`, `total_runs: usize`.
  - API công khai:
    - `pub fn track_env(env: &Env)` — đăng ký `Rc::downgrade(env)`; nếu `nodes.len() >= threshold` ⇒ tự động gọi `collect()`.
    - `pub fn track_chan(chan: &Rc<RefCell<Chan>>)` — đăng ký `Rc::downgrade(chan)`; nếu `nodes.len() >= threshold` ⇒ tự động gọi `collect()`.
    - `pub fn collect() -> GcStats` — thực hiện **Bacon–Rajan Trial-Deletion 3 bước** chính xác & 100% sound:
      - **`GcStats { pub scanned: usize, pub collected: usize, pub live_after: usize }`**
      - **Bước 0 (Prune & Upgrade)**: Khử trùng lặp theo `Weak::as_ptr`, bỏ mọi `Weak` đã chết (`strong_count() == 0`), nâng tạm các nút còn sống vào `live: HashMap<usize, StrongNode>`. Khởi tạo `ext_rc[ptr] = strong_count - 1` (trừ đúng 1 `Rc` tạm nằm trong `live`).
      - **Bước 1 (Đếm container trung gian nội bộ — Vá Bẫy 4 để 100% Sound)**:
        - Duyệt mọi nút `u` trong `live`, duyệt đệ quy các `Value` trong `u` (không đi vào bên trong `Value::Chan` hay `Closure.env` ở bước đếm container — dừng ngay tại biên `Env`/`Chan`!).
        - Đếm `container_refs: HashMap<usize, (usize, usize)>` (`(seen_from_live, actual_strong_count)`) cho các `Rc` trung gian (`Closure`, `List`, `Set`, `Map`, `Record`, `Enum`).
        - Duyệt lại từ mọi nút `u` trong `live` để xây đồ thị cạnh nội bộ `edges[u]` và trừ `ext_rc[v]`:
          - Nếu gặp cạnh trực tiếp từ `u` (hoặc đi qua một chuỗi container trung gian mà **mọi** container trên đường đi đều có `seen_from_live == actual_strong_count`, tức 100% sở hữu nội bộ trong `live`) tới nút đích `v` nằm trong `live`:
            - Ghi cạnh `u -> v` vào `edges[u]`.
            - Trừ `ext_rc[v] = ext_rc[v].saturating_sub(1)` (mỗi container trung gian chỉ được duyệt nội dung **đúng 1 lần** bằng tập `visited_containers: HashSet<usize>` để không trừ lặp khi 2 nút trong `live` cùng chia sẻ 1 `Rc<Vec>` nội bộ!).
          - Nếu đi qua bất kỳ container nào có `seen_from_live < actual_strong_count` (có tham chiếu sống bên ngoài `live`): vẫn ghi cạnh `u -> v` vào `edges[u]` (nếu muốn giữ sống bảo thủ) nhưng **KHÔNG trừ `ext_rc[v]`** ⇒ bảo đảm **100% không bao giờ xoá nhầm nút còn sống**!
      - **Bước 2 (Mark reachable)**:
        - Mọi nút `u` có `ext_rc[u] > 0` đẩy vào hàng đợi BFS `reachable`.
        - BFS lan theo `edges[u]` (kể cả mọi nút đích có thể tới được từ `u` qua cả container chia sẻ!).
      - **Bước 3 (Sweep / Break isolated cycles)**:
        - Với mọi nút `u` trong `live` mà `!reachable.contains(&u)`:
          - `StrongNode::Env(rc)` ⇒ `if let Ok(mut m) = rc.try_borrow_mut() { m.clear(); }`
          - `StrongNode::Chan(rc)` ⇒ `if let Ok(mut c) = rc.try_borrow_mut() { c.buf.clear(); c.send_waiters.clear(); c.recv_values.clear(); }`
          - Tăng `collected += 1`.
        - Thả `live` (drop toàn bộ `Rc` tạm) ⇒ các nút chu trình đã bị cắt cạnh tự giải phóng hoàn toàn về `strong_count() == 0`!
        - Lọc lại `nodes.retain(|w| w.strong_count() > 0)` ⇒ `live_after = nodes.len()`.
        - Cập nhật ngưỡng động chống O(N²): `threshold = (live_after.saturating_mul(2)).max(DEFAULT_THRESHOLD)`.
    - `pub fn live_count() -> usize` & `pub fn reset_for_test()` (cho test đo chính xác).

### 3.2 Gắn Hook Nhẹ & Vá Bẫy 3 (`Scheduler.kenh` → `Weak`)
- **Vá Bẫy 3 (`crates/vis-runtime/src/rt/sched/scheduler.rs`, `ops.rs`, `frame_huy.rs`, `frame_ket_thuc.rs`, `select.rs`)**:
  - Trong `crates/vis-runtime/src/rt/sched/scheduler.rs:27`:
    - Đổi `pub kenh: Vec<Rc<RefCell<Chan>>>` thành `pub kenh: Vec<Weak<RefCell<Chan>>>` + thêm `pub next_chan_id: u32` (khởi đầu `1`).
  - Trong `crates/vis-runtime/src/rt/ops.rs:58-68`:
    - `let id = s.next_chan_id; s.next_chan_id = s.next_chan_id.wrapping_add(1).max(1);`
    - Nếu `s.kenh.len() > 256` ⇒ `s.kenh.retain(|w| w.strong_count() > 0);`
    - `s.kenh.push(Rc::downgrade(&c));`
    - Gọi `vis_core::value::gc::track_chan(&c);`!
  - Cập nhật 3 điểm duyệt `s.kenh` (`frame_huy.rs:113`, `frame_ket_thuc.rs:39`, `select.rs:477,487,511`) dùng `.iter().filter_map(Weak::upgrade)`.
- **Gắn `track_env` & dọn cuối phiên**:
  - Gọi `vis_core::value::gc::track_env(&env)` khi tạo `Env` mới cho closure (`vis-interp/src/interp/eval.rs:430`, `vis-interp/src/frame/proc_expr.rs:602`, `vis-interp/src/frame/expr.rs:724`, và `vis-interp/src/interp.rs:150`).
  - Gọi `let _ = vis_core::value::gc::collect();` ở cuối phiên `Interp::run` / cuối `chay_than_worker` / cuối `Vm::run` / cuối `chay_than_vm` để bảo đảm mỗi phiên/worker thả sạch 100% chu trình trước khi thoát!

### 3.3 Kiểm thử Bắt buộc cho `ST-411c` (0 binary R8 mới)
1. **Unit tests trong `crates/vis-core/src/value/gc.rs`** (có khoá `Mutex` nếu cần hoặc mỗi test chạy tuần tự/cô lập trên thread riêng):
   - **Test 1 (Soundness — KHÔNG xoá nhầm)**:
     - (a) Tạo `Env A` chứa `Value::Fn(cl)` nơi `cl` cũng đang được giữ sống bên ngoài (shared `Rc<Closure>`, `strong_count == 2`), đồng thời `Env A` tự tham chiếu chính nó ⇒ gọi `gc::collect()` ⇒ `Env A` bị gom nhưng `cl.env` (của closure sống ngoài) **KHÔNG** bị xoá và vẫn đọc đủ biến bắt!
     - (b) Tạo `Chan c1` còn giữ tham chiếu sống ở ngoài, chứa `Chan c2` ở trong `buf` ⇒ gọi `gc::collect()` ⇒ cả `c1` và `c2` giữ nguyên, `collected == 0`!
   - **Test 2 (Stress 10.000 chu trình `Env` đệ quy tương hỗ — `ADR-012` §2.3)**:
     - Vòng lặp 10.000 lần tạo cặp `(env_a, env_b)` chứa `Value::Fn` trỏ chéo sang nhau rồi drop cả hai biến cục bộ ⇒ gọi `gc::collect()` ⇒ xác nhận **`live_after == 0`**, `collected >= 20_000`, và `Weak::upgrade()` của mẫu kiểm trả `None`!
   - **Test 3 (Stress 10.000 chu trình `Chan` tự chứa chính nó + chu trình chéo `Chan <-> Env` — `ADR-012` §2.3)**:
     - Vòng lặp 10.000 lần tạo `Chan` đưa chính `Value::Chan` vào `buf` (và chu trình `Chan <-> Closure.env`) rồi drop ⇒ gọi `gc::collect()` ⇒ xác nhận **`live_after == 0`** và RSS không tăng tuyến tính (kiểm tra `/proc/self/status` `VmRSS` trên Linux sau warmup không phình quá 32 MB)!
2. **Test E2E ViScript (interp & VM)** trong `crates/vis-conformance/tests/worker_api_it/vs3_worker_eval_vm.rs` (hoặc `crates/vis-cli/tests/async_it/kenh_cap0.rs`):
   - Chương trình ViScript tạo vòng lặp 2.000 kênh (`chan[int](1)` gửi/nhận rồi bỏ qua scope) chạy trên cả interp & VM ⇒ exit 0, xác nhận `Scheduler.kenh` không phình vô hạn và `vis_core::value::gc::live_count() == 0` sau khi kết thúc phiên!
   - Chương trình ViScript tạo 2.000 closure bắt `var` trong vòng lặp chạy trên interp & VM ⇒ exit 0, `gc::live_count() == 0`!
3. Commit `[ST-411c] triển khai ADR-012 Pha 3 trên track/v2.0: bộ thu gom chu trình CycleTracker 0 unsafe (Bacon-Rajan), đổi Scheduler.kenh sang Weak và khép nợ #12 (VD-479)`.

---

## 4. Cổng Bắt buộc Cuối Sóng 102 (Đủ 7/7 Cổng trước khi Dừng Cứng)

Sau khi đẩy cả 3 commit `[ST-411a]`, `[ST-411b]`, `[ST-411c]` lên **`origin/track/v2.0`** (CHỈ nhánh này, KHÔNG chạm `main`), chạy đủ **7 cổng**:

| # | Cổng | Tiêu chí PASS |
|---|---|---|
| 1 | `./vis-dev gate --fast` (`ps`) | Exit 0 (gồm `doc-examples: OK` 31 khối + 12 fixture QD, L0 test 100%) |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` (`ps`) | Exit 0, 0 warning |
| 3 | `./bin/vis-dag-check` + `./vis-dev rules` | `24 crate / 5 tầng, 0 cạnh cấm`; `rules: OK` (`0 unsafe`, `R8 = 40/40`, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, 0 dep Cargo mới) |
| 4 | `./bin/vis-targets --wasm` (`ps`) | Check `x86_64-pc-windows-msvc` + `wasm32-unknown-unknown` `FAIL=0`; WASI `vis-wasm-sem` `390/390`, `vis-wasm-suite` `28/28`, `vis-wasm-conformance` `400×2` `0 hỏng` |
| 5 | `VIS_DIFF_N=100000 ./bin/vis-diff` (`ps`) | `lech=0` |
| 6 | KPI Đa nhân & Rò rỉ (`ps`) | (a) `cargo test -p vis-conformance --test worker_leak_it` PASS (50k task, 0 rò thread/FD/RSS); (b) đo release `VIS_WORKERS=1` vs `VIS_WORKERS=4` trên 8 task CPU-bound xác nhận **`speedup >= 1.6x`**; (c) stress test 10k chu trình `Env`/`Chan` ⇒ **`live_after == 0`** |
| 7 | `psvn` Windows (`track/v2.0`) | Sync `origin/track/v2.0` → `./vis-dev gate --fast` (nếu `vis-plugin-host` gặp flake môi trường Windows ngoài phạm vi thì rerun đơn lẻ xác nhận PASS và ghi trung thực) → dọn `target` + restore `main` sạch (`DIRTY=0`, `C:` ≥ 20G trống) |

**DỪNG CỨNG tại đây** sau khi báo cáo đầy đủ 3 SHA + bảng kết quả 7 cổng + số đo KPI `speedup` thực tế trình A0 kiểm toán và mở **Sóng 103 (`ADR-013` Pha 3 `#118` + `ADR-014` Pha 3 `dyn Trait`/`stream`/`VIS_PLUGIN_ABI_V2`/`vis migrate` → cắt `v2.0.0-beta.1`)**.
