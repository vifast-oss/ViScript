<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-021 — Cơ chế I/O bất đồng bộ cho máy khách HTTP và bộ hẹn giờ hợp tác

| Trường | Nội dung |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — đã được chốt bởi `VD-875`; triển khai theo `ST-843` |
| **Căn cứ quyết định** | `VD-875` §2; `VD-289` (bộ lập lịch khung); `ST-312d`/`VS3-1d` (`AsyncHttpEnv`); `ADR-018` |
| **Phạm vi ràng buộc** | Không bổ sung API mới; không thêm phụ thuộc; không dùng `unsafe`; không thay đổi `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`; bảo toàn tính tương đương hành vi giữa trình thông dịch và VM (`interp ≡ VM`) |

---

## Tóm tắt

Văn bản này ghi nhận quyết định kiến trúc nhằm hoàn thiện năng lực I/O bất đồng bộ trong khung thực thi async của ViScript cho hai nhóm năng lực: (1) các thao tác HTTP phía máy khách thuộc mọi phương thức, và (2) cơ chế tạm dừng theo thời gian `time.sleep_ms` theo mô hình hợp tác. Quyết định được thiết kế để tái sử dụng hạ tầng phản ứng (reactor) hiện có, không mở rộng bề mặt API, không làm thay đổi định dạng bytecode/giá trị, và bảo toàn ngữ nghĩa của đường thực thi đồng bộ hiện hành.

## Bối cảnh

Trong khung async, chỉ các lời gọi `http.get`, `http.get_timeout`, `http.head` và `http.head_timeout` được dẫn qua `AsyncHttpEnv`. Các lời gọi `http.get_resp`, `http.request`, `post`, `post_json`, `put`, `patch`, `delete` hoặc trả về lỗi "chưa hỗ trợ", hoặc gọi trực tiếp `vis_http::http_request` theo cách chặn (blocking). Đồng thời, `time.sleep_ms` khi thực thi trong khung async trả về lỗi do chưa có cơ chế hẹn giờ động.

Hệ quả là chương trình async không thể sử dụng HTTP thực một cách đầy đủ và không có khả năng chờ theo thời gian theo mô hình hợp tác. Tình trạng này tạo ra sự bất đối xứng giữa đường đồng bộ và đường bất đồng bộ, làm giảm tính khả dụng của mô hình async đã được thiết lập bởi kiến trúc bộ lập lịch khung.

## Quyết định

### 1. Mở rộng HTTP bất đồng bộ cho mọi phương thức

#### 1.1. Phân loại hình dạng kết quả

Bổ sung một kiểu liệt kê nội bộ `HinhDang` trong `vis-http/src/async_http.rs`:

```rust
enum HinhDang { ThanStr, DauHead, DayDu }
```

Ý nghĩa của từng biến thể:

- `ThanStr`: áp dụng cho `http.get*`; trả về `Result[str, Error]`, và tiếp tục theo chuyển hướng (redirect) như hành vi hiện tại.
- `DauHead`: áp dụng cho `http.head*`; trả về `Result[{status, headers}, Error]`, không theo chuyển hướng.
- `DayDu`: áp dụng cho `http.get_resp*`, `http.request*`, `post*`, `put`, `patch`, `delete`; trả về `Result[{status, headers, body}, Error]` cho **mọi** mã trạng thái (bao gồm 3xx/4xx/5xx), **không** theo chuyển hướng, phù hợp với ngữ nghĩa của `vis_http::http_request` trên đường đồng bộ.

Cấu trúc `HttpAsync` được mở rộng với các trường `hinh`, `method`, `headers_nguoi_dung`, `than`. Khi tái phân phối (redispatch), mặt nạ nhận diện trạng thái phải so khớp **đủ bộ** `(hinh, method, url_goc, headers, body)`. Nếu có sai lệch, trạng thái cũ phải bị đóng và trạng thái mới phải được mở, nhằm ngăn ngừa việc gửi nhầm thân yêu cầu hoặc header khi định danh khung (frame id) được tái sử dụng.

#### 1.2. Điểm vào bất đồng bộ thống nhất

Bổ sung hàm:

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

Các quy tắc bắt buộc:

- Thực hiện kiểm tra hợp lệ **trước** mọi thao tác `poll_io`, đồng thời sao chép nguyên văn thông điệp lỗi của đường đồng bộ: phương thức rỗng hoặc không phải chữ hoa ASCII hợp lệ ⇒ `HTTP method không hợp lệ`; header do người dùng cung cấp không hợp lệ ⇒ lỗi của `kiem_header_nguoi_dung`; thân yêu cầu vượt quá 8 MiB ⇒ `thân request vượt giới hạn …`.
- Dựng yêu cầu bằng `request::yeu_cau_http_than` (lọc header khung, tự sinh `Content-Length`) để byte trên dây truyền khớp với đường đồng bộ.
- Trong `dispatch.rs`, các hàm `get_resp`/`request`/`post`/`post_json`/`put`/`patch`/`delete` phải chuyển sang hàm này khi `frame.enabled`; nếu không có backend thì trả về lỗi rõ ràng, không quay lui (fallback) sang hành vi chặn.
- Đối với HTTP/2 bất đồng bộ: trường hợp thân **rỗng** tiếp tục dùng h2 như hiện tại; trường hợp thân **khác rỗng** trả về lỗi rõ ràng (`async HTTP/2 chưa hỗ trợ thân request`) và **không** được âm thầm bỏ qua phần thân. Việc nối tiếp khung DATA được ghi nhận là khoản nợ kỹ thuật `ST-843b` (ngoài phạm vi của quyết định này). Đường `http://` loopback không bao giờ đi qua h2.

#### 1.3. Bảo toàn đường đồng bộ

Khi `frame.enabled == false`, hệ thống giữ nguyên nhánh gọi `vis_http::http_request`; không thay đổi một byte nào đối với thông điệp lỗi hoặc kết quả. Các kiểm thử đồng bộ hiện có phải tiếp tục đạt trạng thái xanh nguyên vẹn.

### 2. Bộ hẹn giờ hợp tác cho `time.sleep_ms`

#### 2.1. Quyết định không mở rộng `ReactorOp::Timer`

Quyết định này không thêm biến thể `Timer` vào `ReactorOp`. Lý do là thay đổi đó buộc phải sửa trait backend, mọi điểm `match` liên quan, backend kịch bản (scripted), trong khi backend mio không có sẵn timer wheel tương ứng. Thay vào đó, cơ chế được thiết kế theo mô hình **hẹn giờ tổng hợp** (synthetic timer), nhất quán với tiền lệ đã dùng cho `chan`/`select`: một `ReactorReg` mang `deadline` và một `ReactorEvent` mang `deadline_ms`, không đăng ký token với backend.

#### 2.2. Hành vi của `Scheduler::frame_reactor_sleep(ms, span)`

- Thăm dò theo cặp `(handle = "sleep:<frame>", frame)`:
  - Nếu chưa tồn tại: đăng ký một reg với `token=0`, `op=Read` tượng trưng, `deadline = now + ms`, event có `seq = u64::MAX - key`, `outcome = Ready(Unit)`, và chèn theo khóa `(deadline_ms, key)`.
  - Nếu đã tồn tại: coi là đến hạn khi `fired[key] == gen` **hoặc** `results` có key **hoặc** `now >= reg.deadline`. Khi đến hạn, dọn dẹp **đúng một lần** cả bốn cấu trúc `regs/events/results/fired`, rồi trả về `Ok(Ok(Unit))`. Khi chưa đến hạn (trường hợp thức giả/spurious wake), đăng ký chờ lại với `gen` mới của reg và **không** đặt lại deadline.
- Đường giả lập (fake): `frame_idle` kích hoạt event theo `seq`; khi `timer_real_wait=true` thì ngủ đến `epoch+deadline` (giữ hành vi cũ); theo mặc định trong kiểm thử, hệ thống kích hoạt ngay để bảo đảm tính tất định.
- Đường thật (real): `frame_idle_real` lấy deadline gần nhất trong **mọi** reg (bao gồm cả sleep) làm timeout cho `backend.wait`; khi hết hạn thì đánh dấu `fired` và đánh thức frame. Cơ chế này không dùng busy-wait và không gọi `thread::sleep` trong frame.
- Hủy khi đang ngủ: `frame_cancel_one` đã chịu trách nhiệm gỡ reg/event/waiter theo `frame`; do đó không cần thêm mã hủy riêng, chỉ cần bổ sung kiểm thử xác nhận.
- Đối với `time_sleep.rs`: giữ nguyên kiểm tra tham số âm/vượt trần; khi `frame.enabled` thì `ms == 0` trả về `Ok(())` ngay, ngược lại gọi `frame_reactor_sleep`; ngoài frame vẫn sử dụng `thread::sleep` như trước.

### 3. Điều kiện nghiệm thu được xác định trước khi triển khai

Các kiểm thử đỏ-trước (red-first) làm cơ sở nghiệm thu quyết định:

1. `http.post`/`put`/`patch`/`delete`/`request`/`post_json`/`get_resp` trong `async fn` thông qua máy chủ loopback thật; xác nhận `interp ≡ VM`; thân/header/trạng thái đúng; máy chủ nhận đúng phương thức và thân.
2. `http.request` với mã 404 trả về `Ok` cùng map `{status:404,...}` (không phải `Err`), khớp với đường đồng bộ.
3. `sleep_ms(10)` trong task A không chặn task B thực thi và in kết quả trước; tổng thời gian ≥ 10 ms.
4. Hủy task đang sleep ở giữa chừng: không deadlock, waiter/reg được dọn sạch (ảnh chụp chẩn đoán trở về baseline).
5. `sleep_ms(0)` trong frame trả về ngay; giá trị âm hoặc vượt trần vẫn trả về `Err`.
6. Kiểm thử cũ trong `st420a_tests.rs` vốn kỳ vọng `Err` trong frame phải được cập nhật sang kỳ vọng mới (đỏ-trước).
7. Đường đồng bộ ngoài frame: toàn bộ kiểm thử HTTP cũ phải xanh, không thay đổi byte kết quả/thông điệp.

## Lý do và phương án thay thế

### 1. Vì sao chọn mở rộng `AsyncHttpEnv` theo hình dạng kết quả thay vì thêm API mới

Việc phân loại theo `HinhDang` cho phép dùng chung một cơ chế vận chuyển bất đồng bộ cho nhiều nhóm API hiện có, đồng thời giữ nguyên bề mặt API và ngữ nghĩa trả về theo từng nhóm hàm. Phương án thay thế là bổ sung API async chuyên biệt cho từng nhóm lời gọi HTTP; phương án này bị loại vì làm tăng bề mặt API, tăng chi phí bảo trì và vi phạm ràng buộc phạm vi (0 API mới).

### 2. Vì sao không thêm `ReactorOp::Timer`

Phương án thêm biến thể `Timer` vào reactor được xem xét nhưng không được chọn. Phương án đó làm phát sinh thay đổi xâm lấn trên trait backend, toàn bộ điểm phân nhánh `match`, backend scripted, và đòi hỏi năng lực timer wheel mà backend mio không cung cấp sẵn. Quyết định hiện hành chọn hẹn giờ tổng hợp dựa trên `ReactorReg`/`ReactorEvent` có deadline, phù hợp với tiền lệ `chan`/`select`, giảm độ xâm lấn và tận dụng cơ chế lập lịch hiện có.

### 3. Vì sao không quay lui sang gọi chặn trong ngữ cảnh async

Phương án fallback sang `vis_http::http_request` trong frame async bị loại bỏ vì sẽ phá vỡ tính hợp tác của bộ lập lịch, làm một tác vụ chặn toàn bộ tiến trình chờ I/O. Quyết định hiện hành yêu cầu khi có `frame.enabled` thì phải đi qua đường async; nếu thiếu backend, hệ thống trả lỗi rõ ràng thay vì âm thầm chặn.

### 4. Vì sao HTTP/2 có thân chưa được hỗ trợ trong phạm vi này

Đối với HTTP/2, trường hợp thân rỗng được giữ nguyên cơ chế hiện có. Trường hợp có thân yêu cầu chưa được nối khung DATA; vì vậy hệ thống trả lỗi rõ ràng để tránh hành vi sai ngầm (bỏ mất thân). Đây là đánh đổi có chủ đích nhằm ưu tiên tính đúng đắn và khả năng quan sát; phần mở rộng được ghi nhận thành nợ kỹ thuật `ST-843b`.

### 5. Vì sao bảo toàn ngữ nghĩa đồng bộ là ràng buộc ưu tiên

Đường đồng bộ đã có hành vi ổn định và được kiểm thử. Do đó, mọi thay đổi ở đường async phải giữ nguyên thông điệp lỗi, kết quả và byte trên dây ở đường đồng bộ. Quyết định này lấy tính tương thích hành vi làm bất biến triển khai, thay vì tối ưu hóa bằng cách hợp nhất hai đường theo hướng làm thay đổi ngữ nghĩa cũ.

## Hệ quả

### Tác động tích cực

- Hoàn thiện khả năng HTTP bất đồng bộ cho đầy đủ các phương thức/biến thể lời gọi đã nêu, làm nhất quán hơn giữa async và sync.
- Cung cấp cơ chế `time.sleep_ms` hợp tác trong frame async, cho phép chờ theo thời gian mà không chặn các tác vụ khác.
- Tận dụng hạ tầng scheduler/reactor hiện có, hạn chế độ xâm lấn kiến trúc và không mở rộng bề mặt API.

### Đánh đổi và rủi ro

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| HTTP/2 có thân chưa được hỗ trợ trên đường async | Trả lỗi rõ ràng; ghi nhận nợ `ST-843b`; không quay lui sang chặn |
| Khả năng kích hoạt hẹn giờ sớm trong giả lập `timer_real_wait` | Sử dụng kiểm thử với backend thật; ghi nhận caveat trong đánh giá |
| Hành vi thử lại (retry) với POST trên pool có thể gây khác biệt | Giữ đúng hành vi đồng bộ (retry một lần khi write/EOF sạch) — ưu tiên tính tương đương |
| Rò rỉ reg/event/waiter | Dọn bốn cấu trúc quản lý đúng một lần; xác nhận bằng kiểm thử ảnh chụp chẩn đoán |

### Hệ quả đối với kiểm thử và bảo trì

- Cần cập nhật các kiểm thử kỳ vọng lỗi cũ trong ngữ cảnh frame async (đặc biệt `st420a_tests.rs`) để phản ánh năng lực mới.
- Cần bổ sung kiểm thử loopback thật cho HTTP async, kiểm thử tương đương interp/VM, và kiểm thử hủy tác vụ đang sleep.
- Đường đồng bộ phải được xem là hợp đồng hành vi cần bảo toàn; mọi sai lệch thông điệp/lỗi/byte đều được coi là hồi quy.

## Trạng thái

Quyết định này ở trạng thái **`ACCEPTED`**. Nội dung quyết định đã được chốt bởi `VD-875` và được triển khai thông qua `ST-843`. Các ràng buộc phạm vi (0 API mới, 0 phụ thuộc, 0 `unsafe`, không đổi `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`, bảo toàn `interp ≡ VM`) là điều kiện bắt buộc khi thực hiện.

## Tham chiếu

- Tài liệu quyết định và phạm vi: `VD-875` (đặc biệt §2), `ST-843`.
- Nền tảng kiến trúc liên quan: `VD-289` (bộ lập lịch khung), `ST-312d`/`VS3-1d` (`AsyncHttpEnv`), `ADR-018`.
- Khoản nợ kỹ thuật được ghi nhận: `ST-843b` (HTTP/2 async có thân yêu cầu).
- Thành phần hiện hữu được nhắc đến trong quyết định: `vis-http/src/async_http.rs`, `dispatch.rs`, `request::yeu_cau_http_than`, `vis_http::http_request`, `Scheduler::frame_reactor_sleep`, `time_sleep.rs`, `frame_idle`, `frame_idle_real`, `frame_cancel_one`, `st420a_tests.rs`.
- Chỉ dấu lịch sử liên quan đến kỳ vọng kiểm thử cũ: `ST-420a` (được nhắc trong bối cảnh cập nhật kỳ vọng kiểm thử).