<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-042 — `std/sync` MVP: `AtomicInt`/`AtomicBool`/`Mutex` closure-scoped

- **Trạng thái**: `ACCEPTED` (2026-12-19, `ST-1418`, `VD-1017` theo `VD-1014`).

## Quyết định

1. Thêm module `std/sync` (module thứ 35, `API-STD = 579`, mô hình lỗi `579 = 249 Result + 64 Option + 266 không kênh`):
   - `sync.atomic_int_new(init: int) -> AtomicInt`, `atomic_int_load/store/add/sub/swap/cas` (`store` trả giá trị cũ; `add`/`sub` trả giá trị cũ, wrap hai bù i64; `cas` trả `bool`).
   - `sync.atomic_bool_new/load/store/swap/cas`.
   - `sync.mutex_new() -> Mutex`, `sync.mutex_with(m, f: fn() -> Result[T, Error]) -> Result[T, Error]`.
   Tất cả thao tác atomic dùng `Ordering::SeqCst`.
2. Handle là opaque `TypeRef` (`AtomicInt`/`AtomicBool`/`Mutex`), không phải khoá `map`/`set`, không `Eq`/`Ord`/`Hash`/`Default`; biểu diễn `Value::Sync(Arc<SyncHandle>)` (giữ `Value` 32B) và `SendValue::Sync` để gửi xuyên worker.
3. `Mutex` closure-scoped, **không poison**: guard RAII nhả khoá cả khi callback trap; cùng thread giữ khoá tái nhập ⇒ `Err(Error{kind:"sync", code:"sync.mutex_with"})` thay vì treo; callback `Pending`/`await` ⇒ trap `VS0501` (tránh retry frame chạy lại closure); callback trả không phải `Result` ⇒ `Err` hợp đồng. `Show` in `<atomic_int>`/`<atomic_bool>`/`<mutex>`, so sánh theo danh tính.
4. **Non-goal bản MVP**: `RwLock`/`Once`/`WaitGroup`/`Semaphore`/`Mutex[T]`/`try_with`/atomic khác; chờ cross-thread dùng `Condvar` (không block scheduler trong cùng thread).

## Cập nhật `ST-1420` (2026-12-19; `VD-1018`)

- Thêm 5 hàm (module vẫn 35, `API-STD` 579→**584**, `252 Result + 64 Option + 268 không kênh`):
  `sync.rwlock_new() -> RwLock`, `rwlock_read/write(r, f: fn() -> Result[T, Error]) -> Result[T, Error]`
  (nhiều reader khác thread hoặc một writer, RAII, không poison, tái nhập cùng thread kể cả read→read
  ⇒ `Err(Error{kind:"sync"})`); `sync.once_new() -> Once`,
  `sync.once_with(o, f: fn() -> Result[(), Error]) -> Result[bool, Error]` (chạy một lần: `Ok(true)` lần
  đầu, `Ok(false)` đã xong; callback `Err`/trap reset về Idle để lần sau thử lại; callback `Pending` ⇒ trap).
- Non-goal còn lại: `WaitGroup`/`Semaphore`/`Mutex[T]`/`try_with`.

## Cập nhật `ST-1421` (2026-12-19; `VD-1019`)

- Thêm 4 hàm (module vẫn 35, `API-STD` 584→**588**, `255 Result + 64 Option + 269 không kênh`):
  `sync.waitgroup_new() -> WaitGroup`, `sync.waitgroup_add(wg, n) -> Result[int, Error]`,
  `sync.waitgroup_done(wg) -> Result[int, Error]`, `sync.waitgroup_wait(wg, timeout_ms) -> Result[bool, Error]`.
  Bộ đếm không âm (`n<0`/underflow ⇒ `Err`), `add`/`done` trả bộ đếm mới; `wait` trả `true` khi 0,
  `false` hết hạn (không treo vô hạn), `timeout_ms<0` ⇒ `Err`.
- Non-goal còn lại: `Semaphore`/`Mutex[T]`/`try_with`.

## Cập nhật `ST-1424` (2026-12-19; `VD-1021`)

- Thêm 3 hàm (module vẫn 35, `API-STD` 588→**591**, `257 Result + 64 Option + 270 không kênh`):
  `sync.semaphore_new(n) -> Result[Semaphore, Error]` (`n<0` hoặc không đổi được `usize` ⇒ `Err` argument),
  `sync.semaphore_available(s) -> int`, `sync.semaphore_with(s, timeout_ms, f) -> Result[T, Error]`
  (permit RAII nhả cả khi callback trả `Err`/trap, timeout hữu hạn không treo vô hạn, `timeout_ms<0` ⇒ `Err`
  argument, tái nhập cùng thread ⇒ `Err(Error{kind:"sync"})`, callback `Pending` ⇒ trap).
- Non-goal còn lại: `Mutex[T]`/`try_with`.
