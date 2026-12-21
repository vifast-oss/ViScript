<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.14` lên `v0.15.0` (bản phát hành 2026-12-21)

> **Trạng thái:** **bản phát hành `v0.15.0`** (2026-12-21; dòng `0.x`, **chỉ tag `v0.15.0`**, không tag `1.0.0`, không `vis migrate`). Bản phát hành công khai trước là `v0.14.0` (2026-12-19, `VD-1010`/`VD-1011`). Tài liệu này tổng hợp các thay đổi trong kế hoạch `0.15` (`VD-1014`, các lát `ST-1397`..`ST-1444`) và **non-goal trung thực** còn lại.
>
> **Bất biến hiện hành trên `main`:** `API-STD = 594` hàm / **35 module** (`594 = 259 Result + 64 Option/T? + 271 không kênh`), `API-CODES = 59`, catalog `MsgId` **631** mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới ngoài ngoại lệ đã ghi (`regex-lite` lịch sử và `signal-hook-registry 1.4.8` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`/`VD-1032`). Không có `vis migrate`.

## 1. Tóm tắt thay đổi

`v0.15` là chu kỳ **hardening & production readiness** hướng `1.0.0`: hoàn thiện độ đúng mép runtime, đồng thời/cưỡng chế mạng, HTTP sản xuất, cưỡng chế plugin runtime, DX/tooling và tối ưu kích thước wasm. Phần lớn thay đổi là **additive**; không có thay đổi phá vỡ bắt buộc phải migrate mã người dùng.

### 1.1. Ngôn ngữ & runtime

- **`select:`** (`ST-1441`/`ST-1442`, `ADR-045`): chọn nhiều nguồn trong frame async bằng khối thụt lề `select:` (soft keyword đầu câu khi theo sau trực tiếp bởi `:`; `select` vẫn là định danh/hàm lệnh bình thường):
  - `recv <kênh> [as <pattern>] [if <guard>]:` — nhận `T?` (`Some(v)` hoặc `None` khi kênh đóng); không `as` chỉ tiêu thụ/dọn giá trị.
  - `send <kênh>, <giá trị> [if <guard>]:` — gửi khi kênh nhận được ngay; kênh đã đóng bị bỏ qua (không trap).
  - `await <Task[T]> [as <pattern>] [if <guard>]:` — task đã `Xong`/`Huy`; `as` bind `T`; task lỗi lan `VS0506` kèm mã gốc.
  - `timeout <ms> [if <guard>]:` (`ms=0` thăm dò tức thời; `ms>0` timer reactor; nhiều timeout chọn `ms` nhỏ nhất) và `else:` (mặc định khi không nguồn nào sẵn sàng).
  - Kênh/giá trị/`ms`/guard đánh giá **một lần** theo thứ tự nhánh khi vào; nhánh kênh quét xoay vòng tất định (fairness); không còn nhánh nào thức được và không timeout/else ⇒ deadlock `VS0505`; huỷ dọn sạch waiter/timer/claim. Vẫn giữ các hàm thấp `select_recv*`/`select_send*`.
- **`Error.kind`/`Error.code`/context** (`ST-1417`/`ST-1419`/`ST-1422`/`ST-1427`): `Error` có thêm trường phân loại máy đọc được (mặc định khi dựng theo cú pháp cũ), `.context(...)` giữ chuỗi `Error.source`, toàn bộ dispatch stdlib gắn `kind`/`code`; JSON/plugin/json-time phân loại tương ứng. Không đổi `API-CODES` 59.
- **`defer` LIFO khi trap/`panic`** (`ST-1416`): trap gốc thắng, defer lỗi vẫn chạy tiếp defer còn lại; `Pending` chỉ treo nên không chạy defer.
- **Bộ nhớ & chu trình**: `Drop` lặp cho `list`/`map`/`set`/`record`/`enum`/`ref` 50k lồng trên stack 1 MiB (`ST-1407`, `Value` vẫn 32B); `CycleTracker` thu vòng `ref` (`ST-1425`).
- **Stream**: `zip` kéo phía ngắn trước/không kéo thừa phía dài khi ước lượng được (`ST-1409`); `stream[Result].try_collect`/`try_for_each` dừng sớm ở `Err` (`ST-1415`); `stream.flat_map` nhận callback trả `list[U]` **hoặc** `stream[U]`, bung lười (`ST-1423`).
- **`std/sync`** (`ST-1418`..`ST-1424`, 26 hàm): `AtomicInt`/`AtomicBool` (12 hàm), `Mutex` (`mutex_new`/`mutex_with`), `RwLock` (`rwlock_new`/`read`/`write`), `Once` (`once_new`/`once_with`), `WaitGroup` (`new`/`add`/`done`/`wait(timeout_ms)`), `Semaphore` (`new`/`available`/`with` timeout) closure-scoped, non-poisoning, tái nhập ⇒ `Err`, `Value::Sync` 32B, gửi worker `SendValue::Sync`.
- **SSRF/DNS pinning** (`ST-1432`): bật `VIS_SSRF_GUARD` để chặn IP nội bộ/loopback/link-local/IPv4-mapped, kiểm sau phân giải và pin đúng `SocketAddr` cho TCP/TLS sync+async và `net.resolve`.
- **Huỷ hợp tác theo tín hiệu** (`ST-1436`/`ST-1438`, `ADR-043`/`ADR-044`): `SIGINT`/`SIGTERM`/Ctrl-C; có `http.serve` ⇒ tín hiệu đầu drain mềm rồi thoát `0`, tín hiệu hai thoát ngay `130`/`143`; handler vòng lặp dài bị huỷ tại safe point 1024 bước (`worker_tick`, VM fast-loop/`exec_raw`) ⇒ trả 500 rồi drain nhanh.

Ví dụ `select:` (chạy trong frame async; xem [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md)):

```python
async fn nhanh() -> int:
    7

fn main():
    let t = spawn nhanh()
    select:
        await t as v:
            print("task", v)
        timeout 100:
            print("het gio")
```

### 1.2. HTTP & plugin

- **HTTP server sản xuất** (`ST-1433`..`ST-1436`, `ST-1440`, `ADR-020`):
  - `http.sse(stream[str]) -> HttpResp` — SSE lười từng sự kiện, chunked HTTP/1.1/thô HTTP/1.0, backpressure 1 sự kiện, `HEAD` không kéo stream (`API-STD = 594/35`).
  - Graceful drain qua header nội bộ `X-Vis-Shutdown: 1` (mọi header `X-Vis-Shutdown` bị strip): ngừng accept, đóng keep-alive nhàn rỗi, ép `Connection: close`, drain request đang xử lý tối đa 5 s rồi `Ok(())`.
  - Vòng lặp không ngủ khi có tiến triển (`ST-1435`) và nhịp nghỉ thích nghi `100 µs` trong 20 ms sau hoạt động rồi về `1 ms` (`ST-1440`): đo debug keep-alive tuần tự 200 request `/ok`: `1224,5 → 241,8 µs/req` (~−80%).
- **`cap[Net]` fail-closed** (`ST-1437`): audit toàn bộ lối mạng (HTTP client/server/SSE, net connect/listen/udp/resolve, async) — thiếu cap ⇒ `VS0604` (async thêm `VS0506` exit 101); cap hẹp chặn host/đích khác.
- **Plugin ABI v3** (`ST-1401`/`ST-1439`, `ADR-040`): `memory_max` cưỡng chế động cả wasmtime/Python/Node, `fuel` wasmtime/Python, Node fail-closed; stress 100 plugin ác ý (80 vòng lặp vô hạn `timeout_ms=25` + 20 phình 128 MiB vượt `memory_max=32 MiB`) mọi lượt `VS0501`, fd Linux `4→4`, 3,21 s.

### 1.3. Tooling, DX, web/wasm

- `vis run --profile <tệp>` đếm đủ worker + async task + `async fn main` (`ST-1398`).
- `vis bench --compare <baseline> --threshold <pct>` có exit ngưỡng CI (`ST-1400`); bộ bench mở rộng lên 11 chương trình (`ST-1414`/`ST-1428`).
- `vis fmt --line-width N` ngắt dòng lossless/idempotent (`ST-1405`); `vis lint --fix` sửa được `L001 unused-var` (`ST-1431`).
- `vis test` fixture `before_each()`/`after_each()` hỗ trợ, `after_each` chạy cả khi test trap (`ST-1402`/`ST-1426`).
- REPL: giữ `use`/`from` qua lượt, chẩn đoán có `line:col`, `:doc <module>`, lịch sử bền `$VIS_HOME/repl-history` (`--history`/`--no-history`, mode 0600), `:doc`/Tab alias method thời gian (`ST-1399`/`ST-1412`/`ST-1406`/`ST-1413`).
- Wasm/web: profile release `z+LTO+1 CGU` đưa gzip-9 từ `2.055.526 B` xuống `1.335.798 B` ở `ST-1403` (−35,0%), và bản `v0.15.0` build lại còn `1.369.143 B` (wasm thô 3.922.021 B, sha256 `5f909ed6…`) dưới cổng cảnh báo 1,80 MiB/fail 1,90 MiB; web worker dùng `--vm` (`ST-1404`).

## 2. Nâng cấp từng bước

1. Cập nhật `vis`/`visup` lên `v0.15.0` khi bản phát hành được tag; **không cần** `vis migrate`, `vis.lock` v4 và `VBC1` v2 giữ nguyên.
2. Mã `0.14` tiếp tục chạy; khi muốn dùng tính năng mới:
   - Thêm `use std/sync` cho Atomic/Mutex/RwLock/Once/WaitGroup/Semaphore; giữ closure-scoped (không giữ lock xuyên `await`).
   - Dùng `select:` trong frame async thay cho các chuỗi `select_recv*`/`select_send*` khi cần nhiều kênh khác kiểu/task/timer; nhớ `recv ... as x` nhận `T?`.
   - Cân nhắc bật `VIS_SSRF_GUARD=1` khi gọi HTTP/TCP/TLS/`net.resolve` tới host do người dùng cung cấp.
   - Với HTTP server dài hạn: dùng `http.sse` cho stream, trả header `X-Vis-Shutdown: 1` khi cần drain; xử lý tín hiệu OS bằng hook có sẵn.
   - Kiểm tra các trường `Error.kind`/`Error.code` mới nếu chương trình phân loại lỗi máy đọc được.
3. Chạy lại `vis test`/`vis check`; nếu dùng `vis fmt --line-width`, kiểm tra định dạng idempotent.

## 3. Non-goal/giới hạn trung thực của đợt này

- **Chưa có bounded blocking pool** cho `fs`/DNS/`sqlite`/`proc` (các thao tác blocking ngoài frame async vẫn chạy đồng bộ; một số hàm UDP/DNS/`std.io` trong frame trả lỗi rõ thay vì chặn scheduler).
- **`select:`** chưa có nhánh `Future` lười (chưa có kiểu `Future` công khai), chưa dùng làm biểu thức; guard đánh giá một lần lúc vào; WASI đơn luồng tất định.
- **Chưa có**: HTTP multipart MVP, attribute `@json`/`@cfg`, labeled break/continue/`break value`, TLS server/HTTP2 server, `Decimal`, plugin bytes streaming, debugger DAP/coverage lcov, ViShell job control.
- **Bằng chứng dài**: soak 24h/fuzz 8h **chưa chạy** (chỉ soak 10 vòng + fuzz parser 300 s/lex 60 s trước phát hành); 3-OS native full PASS trên commit `b17e4f37a` (macOS `e7d5549e…`, Windows `0f061931…`), WASI `390/390` + suite `30/30` + conformance `404×2`; đã tag `v0.15.0`, **không tag `1.0.0`**.
- Không tuyên bố hoàn tất toàn bộ P0/P1 của `KE-HOACH-0.15.0.md`; bảng trạng thái chi tiết ở [`../../agent/ACTIVE.md`](../../agent/ACTIVE.md) và [`../../agent/KE-HOACH-0.15.0.md`](../../agent/KE-HOACH-0.15.0.md).

## 4. Tham chiếu

- [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md) — `select:`/channel/task/timer, `std/sync`.
- [`xu-ly-http.md`](xu-ly-http.md) — HTTP server, SSE, drain, tín hiệu.
- [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) — `cap[Net]`, SSRF guard, plugin sandbox.
- [`../adr/ADR-020-http-server-production.md`](../adr/ADR-020-http-server-production.md), [`../adr/ADR-043-signal-hook-va-http-drain.md`](../adr/ADR-043-signal-hook-va-http-drain.md), [`../adr/ADR-044-huy-hop-tac-tin-hieu-safe-point.md`](../adr/ADR-044-huy-hop-tac-tin-hieu-safe-point.md), [`../adr/ADR-045-cu-phap-select.md`](../adr/ADR-045-cu-phap-select.md).
- [`nang-cap-0.13-len-0.14.md`](nang-cap-0.13-len-0.14.md) — bản trước.
