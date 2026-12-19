<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-036 — Async, `Future[T]`/`Task[T]`, `Iterator[T]`/stream, `select` và huỷ

- **Trạng thái**: `ACCEPTED` (2026-12-19, `v0.13.0`, `VD-1006`/`VD-1007`).

## Quyết định

1. **Future vs Task**: gọi `async fn` trả `Future[T]` lười (chưa chạy cho tới `await` hoặc `spawn`); `spawn fut` trả `Task[T]` đã đăng ký trong `scope:` hiện tại. `Future`/`Task` phải `must_use`; `await` chạy/hoàn tất và trả `T`; lỗi giữ `VS0506` kèm mã gốc; huỷ/timeout lan truyền theo `scope`.
2. **Iterator/stream**: `Iterator[T]` là trait lõi pull (`next(self) -> T?`), `Iterable` hỗ trợ `for`/`for await`. `list.map/filter` giữ **eager** trả `list`; `.iter()`/`.lazy()` mới trả iterator/stream lười. Chọn một tên cho async stream (`stream[T]`), lỗi theo **PA1**: `stream[Result[T, Error]]` với helper `try_collect`/`try_for_each`; đóng nguồn khi `break`/drop.
3. **`select`**: cú pháp khối `select { ... }` cho nhiều `Chan[T]`/`Future`/`Task`/timer khác kiểu, hỗ trợ `else`, timeout, guard; chọn nhánh khi nhiều nhánh sẵn sàng theo thứ tự/seed tất định có tài liệu; **bảng cancellation-safety** cho từng phép I/O/kênh (`read_line`, HTTP, file stream...) và test mất mát dữ liệu khi thua race.
4. **Đồng thời & I/O**: `std/sync` (Mutex/RwLock/Once/WaitGroup/Semaphore/Atomic theo mức) là **async-aware**, không block OS thread/WASI; I/O chặn thật (`fs`, `proc`, DNS, `rusqlite`) chạy trên bounded blocking pool + SQLite pool tách khỏi worker tính toán; thêm hook `SIGINT`/`SIGTERM`/Ctrl-C cho graceful shutdown.
5. **Trait/I/O**: thêm `Read`/`Write`/`BufRead`/`Seek` sync/async để ghép nối `fs`/`net`/`http`/`compress` không cần nạp toàn bộ `bytes`.

## Hệ quả & kiểm chứng

- Breaking so với `v0.12.0`: `async fn` trả `Future` lười thay vì `Task` eager; cần port test/tài liệu.
- Test bắt buộc: parity interp/VM/WASI, cancel/timeout/scope, `--workers >1`, `select` tất định, stream lỗi/đóng nguồn, must-use.
- Phần chưa làm kịp phải ghi non-goal có `VD`; không giữ API nửa cũ nửa mới.

## Cập nhật `ST-1423` (2026-12-19; `VD-1020`)

- `stream.flat_map` nhận callback trả `list[U]` **hoặc** `stream[U]`: stream con được bung lười
  từng phần tử (`StreamOp::FlatMap.inner` giữ `Value::Stream`), hết stream con mới kéo phần tử ngoài
  kế tiếp; callback rỗng liên tiếp được bỏ qua; stream con dùng chung qua nhiều phần tử được tiêu thụ
  một lần (giữ `Rc<RefCell<VisStream>>`, không clone trạng thái). Tyck nhận cả hai kiểu trả;
  `list.flat_map` giữ nguyên nghĩa. `Value::Stream` không đổi kích thước `Value` (32B); GC duyệt
  thêm `inner`; runtime kiểm tra `.inner` phải là stream, còn lại trap `VS0501` (`stream_flat_map`).

## Cập nhật `ST-1441` (2026-12-20; `VD-1037`)

- Cú pháp `select { ... }` được cụ thể hoá thành khối thụt lề `select:` (kênh `recv`/`send`,
  `timeout`, `else`, guard) — xem [`ADR-045`](ADR-045-cu-phap-select.md). Nhánh `Future`/`Task`
  trong `select` vẫn là non-goal của lát này.
