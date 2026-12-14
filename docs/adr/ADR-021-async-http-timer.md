<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-021 — Async I/O đầy đủ cho HTTP client + timer hợp tác

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-875`; thi công `ST-843` |
| **Căn cứ** | `VD-875` §2; `VD-289` (frame scheduler); `ST-312d`/`VS3-1d` (AsyncHttpEnv); `ADR-018` |
| **Phạm vi** | **0** API mới; **0** dep; **0** `unsafe`; **0** đổi `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`; giữ parity interp ≡ VM |

---

## 1. Vấn đề

Trong frame async, chỉ `http.get`/`http.get_timeout`/`http.head`/`http.head_timeout` đi qua
`AsyncHttpEnv`; `http.get_resp`, `http.request`, `post`, `post_json`, `put`, `patch`, `delete`
trả `Err` "chưa hỗ trợ" hoặc gọi `vis_http::http_request` **chặn**. `time.sleep_ms` trong frame
trả `Err` vì "chưa có timer động". Điều này làm chương trình async không dùng được HTTP thật và
không có timeout hợp tác.

## 2. HTTP async cho mọi method

### 2.1 Hình kết quả

Thêm `HinhDang` nội bộ trong `vis-http/src/async_http.rs`:

```rust
enum HinhDang { ThanStr, DauHead, DayDu }
```

- `ThanStr`: `http.get*` — trả `Result[str, Error]`, theo redirect như hiện tại.
- `DauHead`: `http.head*` — trả `Result[{status, headers}, Error]`, không theo redirect.
- `DayDu`: `http.get_resp*`, `http.request*`, `post*`, `put`, `patch`, `delete` — trả
  `Result[{status, headers, body}, Error]` cho **mọi** mã (kể cả 3xx/4xx/5xx), **không** theo
  redirect, đúng ngữ nghĩa `vis_http::http_request` sync.

`HttpAsync` thêm `hinh`, `method`, `headers_nguoi_dung`, `than`. Mặt nạ nhận diện state khi
redispatch so **đủ bộ** `(hinh, method, url_goc, headers, body)`; lệch ⇒ đóng state cũ, mở mới
(chống gửi nhầm thân/header khi frame id tái dùng).

### 2.2 Hàm mới

```rust
pub fn http_request_async(
    host: &mut dyn AsyncHttpEnv,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value>
```

- Validate **trước** mọi `poll_io`, sao chép nguyên văn lỗi sync: method rỗng/không chữ hoa ⇒
  `HTTP method không hợp lệ`; header người dùng sai ⇒ lỗi `kiem_header_nguoi_dung`; thân > 8 MiB
  ⇒ `thân request vượt giới hạn …`.
- Dựng request bằng `request::yeu_cau_http_than` (lọc header khung, tự `Content-Length`) để byte
  trên dây khớp sync.
- `get_resp`/`request`/`post`/`post_json`/`put`/`patch`/`delete` trong `dispatch.rs` rẽ sang hàm
  này khi `frame.enabled`; không có backend ⇒ `Err` rõ, không fallback blocking.
- HTTP/2 async: thân **rỗng** dùng h2 như cũ; thân **khác rỗng** trả `Err` rõ
  (`async HTTP/2 chưa hỗ trợ thân request`) — không âm thầm bỏ thân. Nối DATA frame là `ST-843b`
  (ngoài phạm vi, ghi nợ). `http://` loopback không bao giờ đi h2.

### 2.3 Bảo toàn sync

`frame.enabled == false` giữ nguyên nhánh `vis_http::http_request`; không đổi một byte thông điệp
`Err`/kết quả. Test sync cũ phải xanh nguyên.

## 3. Timer hợp tác cho `time.sleep_ms`

### 3.1 Không thêm `ReactorOp::Timer`

Thêm biến thể buộc sửa trait backend, mọi `match`, backend scripted, và mio không có timer wheel.
Dùng **timer tổng hợp** đúng tiền lệ `chan`/`select`: một `ReactorReg` có `deadline` + một
`ReactorEvent` có `deadline_ms`, không đăng ký token với backend.

### 3.2 `Scheduler::frame_reactor_sleep(ms, span)`

- Probe theo `(handle = "sleep:<frame>", frame)`:
  - chưa có ⇒ đăng ký reg `token=0`, `op=Read` tượng trưng, `deadline = now + ms`, event
    `seq = u64::MAX - key`, `outcome = Ready(Unit)`, chèn theo `(deadline_ms, key)`.
  - có ⇒ đến hạn nếu `fired[key] == gen` **hoặc** `results` có key **hoặc**
    `now >= reg.deadline`; đến hạn thì dọn **đúng một lần** cả `regs/events/results/fired`, trả
    `Ok(Ok(Unit))`. Chưa đến hạn (thức giả) ⇒ `Pending` lại với `gen` mới của reg, **không** reset
    deadline.
- Đường fake: `frame_idle` fire event theo `seq`; `timer_real_wait=true` ngủ tới `epoch+deadline`
  (giữ hành vi cũ); mặc định test fire ngay (tất định).
- Đường thật: `frame_idle_real` lấy deadline gần nhất trong **mọi** reg (gồm sleep) làm timeout
  cho `backend.wait`; hết hạn ⇒ đánh dấu `fired` + wake frame. Không busy-wait, không
  `thread::sleep` trong frame.
- Huỷ giữa sleep: `frame_cancel_one` đã gỡ reg/event/waiter theo `frame`; không cần code mới,
  chỉ thêm test.
- `time_sleep.rs`: giữ validate âm/trần; `frame.enabled` ⇒ `ms == 0` trả `Ok(())` ngay, ngược lại
  gọi `frame_reactor_sleep`; ngoài frame vẫn `thread::sleep` như cũ.

## 4. Test đỏ-trước

1. `http.post/put/patch/delete/request/post_json/get_resp` trong `async fn` qua server loopback
   thật; interp ≡ VM; body/header/status đúng; server nhận đúng method/thân.
2. `http.request` 404 trả `Ok` map `{status:404,...}` (không `Err`), khớp sync.
3. `sleep_ms(10)` trong task A không chặn task B chạy và in trước; tổng thời gian ≥ 10 ms.
4. Huỷ task đang sleep giữa chừng: không deadlock, waiter/reg được dọn (diag snapshot về baseline).
5. `sleep_ms(0)` trong frame trả ngay; âm/vượt trần vẫn `Err`.
6. Test cũ `st420a_tests.rs` kỳ vọng `Err` trong frame phải đổi sang kỳ vọng mới (đỏ-trước).
7. Sync ngoài frame: mọi test HTTP cũ xanh, không đổi byte.

## 5. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| h2 có thân chưa hỗ trợ | Err rõ + nợ `ST-843b`; không fallback blocking |
| Timer fire sớm ở fake `timer_real_wait` | test thật dùng backend; ghi caveat |
| Retry POST trên pool | giữ đúng sync (retry một lần khi write/EOF sạch) — parity thắng suy diễn |
| Reg/event rò | dọn 4 sổ đúng một lần; test diag snapshot |
