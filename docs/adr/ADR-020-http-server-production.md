<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-020 — Máy chủ HTTP ở mức sản xuất: `http.resp_bytes` và phục vụ nhiều kết nối

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — đã được chốt bởi `VD-875`; phạm vi thi công thuộc `ST-842` |
| **Căn cứ quyết định** | `VD-875` §1; `ADR-018` (phương án PA-A đã được bàn giao); kinh nghiệm vận hành thử `web/server/main.vis` (tệp ảnh/phông chữ/wasm buộc phải mã hóa base64) |
| **Phạm vi thay đổi** | **Bổ sung (additive)**: `API-STD` tăng `419 → 420` (`http.resp_bytes`), số mô-đun giữ nguyên **27**; **0** phụ thuộc mới; **0** `unsafe`; **0** thay đổi đối với `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`, `Ty` |

## Tóm tắt

Văn bản này ghi nhận quyết định mở rộng lớp máy chủ HTTP của ViScript theo hướng phù hợp hơn với vận hành thực tế. Quyết định gồm hai thành phần bổ sung: (i) bổ sung `http.resp_bytes` để trả thân phản hồi dạng byte thô, loại bỏ nhu cầu mã hóa base64 cho tài nguyên nhị phân; và (ii) chuyển vòng lặp phục vụ từ mô hình một kết nối tại một thời điểm sang mô hình một luồng, nhiều kết nối, điều phối hợp tác bằng máy trạng thái. Quyết định này không làm thay đổi bất biến nền tảng rằng giá trị closure (`Value` chứa `Rc`) không được gửi xuyên luồng.

## Bối cảnh

Triển khai `http.serve` theo `ADR-018` chỉ tiếp nhận **một** kết nối tại một thời điểm, đồng thời `HttpResp.body` chỉ biểu diễn thân phản hồi dưới dạng `str`. Trong bối cảnh máy chủ web thực tế (`web/server/main.vis`), hạn chế này tạo ra hai hệ quả kỹ thuật:

1. Tài nguyên nhị phân như ảnh, phông chữ hoặc wasm phải được mã hóa base64 trước khi trả về, làm tăng khoảng 33% băng thông và phát sinh thêm một bước giải mã ở phía nhận.
2. Một kết nối khách chậm có thể chiếm giữ tiến trình phục vụ, khiến các kết nối khác phải chờ, qua đó làm suy giảm khả năng đáp ứng của máy chủ.

`ST-842` được xác định là phạm vi thi công nhằm xử lý hai khoản nợ kỹ thuật nêu trên, với ràng buộc không mở lại quyết định nền tảng về mô hình sở hữu/đồng thời: closure `Value` chứa `Rc` và do đó không thể gửi xuyên luồng.

## Quyết định

### 1. Bổ sung hợp đồng `http.resp_bytes`

| `StdId` | Tên và chữ ký | Ngữ nghĩa |
|---|---|---|
| `HttpRespBytes` | `http.resp_bytes(status: int, headers: map[str, str], body: bytes) -> HttpResp` | Tương tự `http.resp` nhưng thân phản hồi là **byte thô**. Runtime tự tính `Content-Length = body.len()`, loại bỏ các trường `Content-Length`/`Transfer-Encoding`/`Connection` do handler đặt (nhằm chống response splitting), và ghi trực tiếp các byte của thân phản hồi. Nếu `status` nằm ngoài `100..=599` thì chuẩn hóa về `500`. |

Các quy ước kèm theo:

- Biểu diễn `HttpResp` vẫn là map `{status: int, headers: map[str,str], body: str|bytes}`; không thêm `Ty`, không đổi `Type::Map(Str, Error)` của `Ty::HttpResp`, không đổi `Value`.
- `http.resp` giữ nguyên chữ ký nhận thân `str`; handler hiện có không bắt buộc chỉnh sửa.
- Cơ chế `X-Vis-Body-Encoding: base64` được **giữ tương thích** ở mức kế thừa (legacy): thân `str` kèm header này vẫn được giải mã; thân `bytes` kèm header này thì header bị loại bỏ và **byte được dùng trực tiếp** (không giải mã lần hai). Đường dùng mới là `http.resp_bytes`; việc loại bỏ hoàn toàn cơ chế legacy cần một ADR riêng.
- `http.json` và `http.resp` không thay đổi hành vi.

### 2. Phục vụ nhiều kết nối theo mô hình vòng lặp sự kiện hợp tác một luồng (PA-B2)

#### 2.1. Ràng buộc thiết kế

Handler có kiểu `Value` (`Rc<Closure>`/`Rc<VmFunc>`), `Host` là `&mut dyn Host` và không có ràng buộc `Send`; `NetHost` cũng được truy cập qua `&mut`. Do các ràng buộc này, mô hình thread-per-connection hoặc pool worker không khả thi trong bất biến hiện hành. Phương án phù hợp là **một luồng, nhiều kết nối, máy trạng thái hợp tác**; handler vẫn được gọi tuần tự khi một yêu cầu đã được đọc đủ.

#### 2.2. Mở rộng `NetHost` (nội bộ, có giá trị mặc định)

Bổ sung ba phương thức mặc định vào `vis-core::host::NetHost` (đây là mở rộng nội bộ, không phải API ngôn ngữ):

```rust
pub enum KetQuaThuDoc { DuLieu(Vec<u8>), ChuaCo, Eof, Loi(String) }

fn thu_accept(&mut self, tay: &str) -> Result<Option<String>, String>;
fn thu_doc(&mut self, tay: &str, toi_da: usize) -> KetQuaThuDoc;
fn thu_ghi(&mut self, tay: &str, du_lieu: &[u8]) -> Result<usize, String>;
```

Quy ước triển khai:

- Giá trị mặc định: `accept(·,1)`/`read(·,·,1)`/`write_all`, bảo đảm host mock hiện có vẫn biên dịch được; native `Net` override bằng hành vi non-blocking thật (set/restore `O_NONBLOCK`, `WouldBlock` ⇒ `ChuaCo`/`Ok(0)`).
- `NetGuard`, `AsyncNetHost`, `AsyncNet` chuyển tiếp/override theo cùng ngữ nghĩa.

#### 2.3. Quy tắc vận hành vòng lặp

- `MAX_CONN = 64`; khi đầy, máy chủ ngừng accept và để backlog của listener giữ phần kết nối còn lại.
- Mỗi kết nối có trạng thái `DocDau` → `DocThan` → `GhiDap`; mỗi lượt chỉ đọc/ghi một phần nhỏ và điều phối theo round-robin theo thứ tự accept.
- Hạn mức thời gian **tuyệt đối**: header 5 giây kể từ lúc accept, thân 5 giây kể từ khi đọc đủ header, ghi 30 giây. Quá hạn dẫn đến `408` (pha đọc) hoặc đóng kết nối (pha ghi). Đây là thay đổi có chủ đích so với ADR-018 ("5 giây cho mỗi lần read") nhằm hạn chế slowloris kiểu nhỏ giọt.
- Các trần sẵn có được giữ nguyên: header 64 KiB, 100 header, thân 8 MiB. Từ 0.8 (ADR-034/ST-972) có chunked đứng một mình, keep-alive nhiều yêu cầu và pipelining có trần (trước đó không chunked, không keep-alive); không TLS; `Connection: close`.
- Khi một lượt không có tiến triển, vòng lặp ngủ `1 ms` (không quay nóng). `serve_once` trả `Ok` sau khi kết nối duy nhất đóng; `serve` chỉ trả `Err` khi listener/accept gặp lỗi thật.
- Handler được thực thi tuần tự. **Giới hạn thực tế**: handler nặng CPU (SSR nặng, `sqlite` lâu) vẫn chặn các kết nối khác; vòng lặp sự kiện chỉ giảm thời gian **chờ I/O**. Muốn giảm cả tắc nghẽn CPU cần closure `Send`, tức liên quan ADR-012/W1..W4, nằm ngoài phạm vi ST-842.

### 3. Router, tham số truy vấn, giới hạn thân và CORS

- **Bộ phân tích truy vấn (query parser)**: đã có (`doc_dau` trả `query: Vec<(String,String)>`, percent-decode, `+` thành khoảng trắng). Giữ nguyên.
- **Giới hạn thân (body limit)**: đã có 8 MiB và trả `413` trước khi đọc thân. Giữ nguyên.
- **Router tham số dạng `/users/:id`** và **CORS**: được đặt ở tầng ViScript thuần (`web/server/lib/util.vis`, `headers.vis`), **không** thêm API runtime. Router là hàm tiện ích so khớp đoạn `:ten` và trả map tham số; CORS là hàm tiện ích trả header. Lý do: hình dạng route/CORS khác nhau theo ứng dụng, việc đưa vào `http.serve` sẽ cố định chính sách quá sớm.

### 4. Dừng phục vụ an toàn theo `SIGINT`/`SIGTERM`

Quyết định của văn bản này là **không** cam kết cơ chế graceful drain khi nhận tín hiệu trong phạm vi bất biến hiện tại.

- `std` không cung cấp API đăng ký signal an toàn.
- `rustix 1.1.6`: `signalfd` là `not_implemented!`; `kernel_sigaction` là `unsafe fn` (R2 cấm).
- `mio 1.2.5`: không có hỗ trợ signal; `signal-hook`/`signal-hook-mio` là phụ thuộc mới (bị cấm).

Vì vậy, ST-842 không đưa ra cam kết graceful drain khi nhận signal. Cách dừng có kiểm soát hiện có là: `http.serve_once` cho kiểm thử/one-shot; tiến trình production dừng bằng SIGTERM của process manager (đóng ngay, không drain). Nếu chủ dự án yêu cầu drain thực sự, cần một ADR mở ngoại lệ `unsafe` **hoặc** cho phép phụ thuộc signal; khoản này được ghi nhận là nợ kỹ thuật rõ ràng, không được mô tả như một khả năng đã có.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **`http.resp_bytes` là mở rộng tối thiểu và tương thích ngược**: giải quyết trực tiếp chi phí base64 cho dữ liệu nhị phân, đồng thời giữ nguyên `http.resp` và đường legacy để không phá vỡ handler hiện có.
2. **PA-B2 phù hợp với bất biến runtime hiện tại**: khi `Value` chứa `Rc` và `Host`/`NetHost` không `Send`, vòng lặp hợp tác một luồng là phương án duy nhất không mâu thuẫn với mô hình hiện có.
3. **Giữ router/CORS ở tầng ViScript thuần**: tránh khóa sớm chính sách ứng dụng vào runtime và giữ bề mặt API runtime nhỏ.
4. **Không cam kết signal drain**: tránh đưa vào `unsafe` hoặc phụ thuộc mới trái với ràng buộc hiện hành; đồng thời phản ánh trung thực trạng thái khả năng của hệ thống.

### Phương án thay thế đã xem xét/loại trừ

| Phương án | Đánh giá |
|---|---|
| Thread-per-connection hoặc worker pool | Không khả thi vì handler/`Host`/`NetHost` không `Send` và closure `Value` chứa `Rc`; mâu thuẫn bất biến nền tảng. |
| Giữ mô hình một kết nối + base64 cho nhị phân | Không giải quyết được chi phí băng thông/giải mã và nút thắt chặn do kết nối chậm. |
| Đưa router param/CORS vào `http.serve` runtime | Bị loại vì làm cứng chính sách theo ứng dụng và mở rộng API runtime không cần thiết. |
| Graceful drain bằng `unsafe` hoặc phụ thuộc signal mới | Bị loại trong phạm vi ST-842 do vi phạm ràng buộc hiện hành (`R2` cấm `unsafe` trong bối cảnh nêu ra, và phụ thuộc mới bị cấm). |

## Hệ quả

### Tác động đến hợp đồng và freeze

- `agent/API-STD.txt`: **420** hàm, 27 mô-đun (bổ sung `http.resp_bytes`).
- `API-CODES`: **57** (không thêm mã; lỗi giao thức được biểu diễn bằng status HTTP).
- `API-VBC1`: không đổi (builtin gọi theo tên như mọi `std.*`).
- Nhãn cache thay đổi khi `VBC1`/artifact thay đổi; `PHIEN_BAN` của loader được cập nhật nếu cần.

### Hệ quả vận hành

- Máy chủ có thể phục vụ nhiều kết nối chờ I/O đồng thời tốt hơn trong cùng một luồng, giảm ảnh hưởng của kết nối chậm.
- Dữ liệu nhị phân được truyền trực tiếp qua `http.resp_bytes`, giảm chi phí mã hóa/giải mã và dung lượng truyền tải so với base64.
- Handler vẫn chạy tuần tự; do đó khối lượng CPU nặng trong handler vẫn có thể chặn các kết nối khác. Đây là giới hạn đã biết, không phải cam kết song song thực sự.

### Tiêu chí nghiệm thu (theo phạm vi đã ghi nhận)

1. Unit `http_server.rs`: `resp_bytes` trả `Value::Bytes`; `doc_dap` nhận byte, giữ `Content-Type`, tự tính `Content-Length`; thân `bytes` + header legacy ⇒ dùng byte trực tiếp, bỏ header.
2. E2E `net_pkg_it/http_server.rs`: `serve_once` + `resp_bytes` với ảnh nhị phân (byte `0x89 0x50 ...`) qua loopback, parity interp ≡ VM; client đọc đúng byte.
3. Đồng thời: client A gửi nửa header rồi ngủ 500 ms; client B gửi request đầy đủ phải nhận `200` trong < 300 ms; sau đó A hoàn tất vẫn nhận đáp đúng. Trường hợp này phải đỏ trên vòng lặp tuần tự cũ.
4. Slowloris: header nhỏ giọt quá 5 giây ⇒ `408`; server còn sống.
5. Trần cũ: 431/413/501/400 giữ nguyên; handler trap ⇒ 500 rồi request sau 200.
6. E2E `web/server/main.vis`: `/healthz` 200; tệp png/wasm trả `application/octet-stream`/`application/wasm` với byte gốc (không base64).
7. `http.resp` cũ và `X-Vis-Body-Encoding` legacy vẫn xanh.

### Rủi ro và biện pháp giảm thiểu

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| Hành vi non-blocking trên Windows khác Unix | `set_nonblocking` của `std::net` là portable; kiểm thử 3 OS ở cổng cuối sóng. |
| Ghi chậm giữ slot kết nối | Hạn ghi 30 giây + `MAX_CONN`. |
| Handler nặng CPU gây chặn | Ghi rõ giới hạn; không quảng cáo là "song song thật". |
| Signal không drain | Ghi nhận nợ rõ; dùng `serve_once` cho kiểm thử. |
| Bỏ sót tương thích base64 legacy | Giữ nhánh xử lý cũ + kiểm thử hồi quy. |

## Trạng thái

Quyết định này ở trạng thái **`ACCEPTED`**. Cơ sở chốt là `VD-875` §1; phạm vi thi công tương ứng là `ST-842`. Nội dung quyết định là bổ sung và tương thích ngược trong các ràng buộc đã nêu, không thay đổi các bất biến freeze đã liệt kê.

## Tham chiếu

- `ADR-018` — quyết định nền về HTTP server (PA-A đã giao).
- `ADR-012` / `W1..W4` — các ràng buộc liên quan đến mô hình thực thi/closure và hướng mở rộng vượt phạm vi ST-842.
- `ADR-034` / `ST-972` — các mở rộng HTTP sau đó (chunked đứng một mình, keep-alive nhiều yêu cầu, pipelining có trần).
- `VD-875` — quyết định chốt ADR-020.
- `ST-842` — phạm vi thi công.
- `web/server/main.vis` — bối cảnh dogfood.
- `web/server/lib/util.vis`, `web/server/lib/headers.vis` — vị trí dự kiến cho router/CORS ở tầng ViScript thuần.
- `agent/API-STD.txt` — hợp đồng bề mặt API chuẩn bị cập nhật khi triển khai.

## Cập nhật `ST-1433` (2026-12-20; `VD-1029`)

- **Bổ sung**: `http.sse(events: stream[str]) -> HttpResp` (`API-STD` 593→594, vẫn 35 module; `HttpResp` không đổi; 0 dependency/0 unsafe). `dung_dau_sse(status, headers, chunked)` bỏ `Content-Length`/`Transfer-Encoding`/`Connection` do handler đặt và kiểm/tách trùng header như đáp thường; HTTP/1.1 gửi `Transfer-Encoding: chunked`, HTTP/1.0 gửi thô; cả hai luôn `Connection: close`.
- **Vòng sự kiện**: `TrangThai::GhiSse` + `http_sse::{TienSse,moi,buoc}` kéo **đúng một** sự kiện `Str` mỗi lượt, đóng gói `data: <dòng>\n…\n\n` (chuẩn hoá CRLF/CR→LF, chunk hex theo byte UTF-8) rồi ghi không chờ (`thu_ghi`) — chỉ một sự kiện nằm trong bộ nhớ, xong stream ghi chunk `0` (HTTP/1.1) hoặc đóng (HTTP/1.0). Stream trap/phần tử không phải `str` ⇒ log stderr, ghi chunk kết thúc rồi đóng; không tái dùng kết nối. `HEAD` trả `Content-Length: 0` và **không kéo** stream.
- **Giới hạn trung thực**: vẫn một luồng, callback stream chạy trên event loop nên không được chặn lâu; không hỗ trợ `Last-Event-ID`/resume, không TLS server, không SIGTERM drain. `http.sse` có test unit định dạng + E2E loopback thật (chunked/HTTP/1.0/HEAD/parity interp≡VM/tyck) trong `net_pkg_it/http_sse.rs`.

## Cập nhật `ST-1440` (2026-12-20; `VD-1036`)

- **Nhịp nghỉ thích nghi**: khi một lượt không có tiến triển, nếu `lan_tien.elapsed() < CUA_SOM` (20 ms kể từ accept/đọc/ghi/xử lý gần nhất) thì `sleep(NHIP_SOM = 100 µs)`, quá cửa sổ thì về `NHIP_IDLE = 1 ms`. Nhờ đó keep-alive tuần tự không cộng ~1 ms mỗi vòng chờ trong lúc client gửi request kế tiếp, còn server nhàn rỗi lâu vẫn chỉ thức 1000 lần/s như cũ.
- **Đo debug** (`cargo build -p vis-cli --bin vis`, 200 request keep-alive `/ok` tuần tự trên một socket, warm 5, median 3 mẫu): trước `244.9 ms` (`1224,5 µs/req`), sau `48.4 ms` (`241,8 µs/req`) — khoảng **−80%** độ trễ/request. Không đổi API/`API-STD` 594/35/cache/`Value` 32B.

## Cập nhật `ST-1435` (2026-12-20; `VD-1031`)

- **Hiệu năng vòng lặp sự kiện**: `xu_ly_lat` trả `(Option<TrangThai>, bool có_tiến_triển)`; `vong` chỉ `sleep(NHIP_IDLE=1ms)` khi không accept/đóng/đọc/ghi/xử lý nào tiến triển. Trước đây mọi bước trạng thái (`DocDau → GhiDap → DocDau`) đều ngủ 1 ms vì `tien_tri` chỉ bật lúc accept/đóng. Các bước đọc/ghi được byte hoặc xử lý xong header/thân/handler/hủy kết nối được tính tiến triển; `thu_doc` `ChuaCo`/`thu_ghi` `Ok(0)` vẫn ngủ 1 ms (không quay nóng). `http_sse::buoc` trả `Buoc::Tiep(st, tien_tri)` (chỉ bước ghi được byte là tiến triển).
- **Đo debug (`cargo build -p vis-cli --bin vis`, 200 request keep-alive `/ok` tuần tự)**: trước `550.7 ms` (`2753 µs/req`), sau median 3 mẫu `287.8 ms` (`1439 µs/req`) — khoảng **−48%** độ trễ/request. Không đổi API/`API-STD` 594/35/cache/`Value` 32B.
- **Tách test**: unit test `http_server` chuyển sang `crates/vis-runtime/src/stdlib/http_server_tests.rs` (124 dòng) để `http_server.rs` còn 858 dòng (< 975).

## Cập nhật `ST-1434` (2026-12-20; `VD-1030`)

- **Graceful drain theo handler** (không đổi API/`VBC1`/cache/`API-STD` 594/35): handler trả header nội bộ `X-Vis-Shutdown: 1` ⇒ runtime **strip** mọi header `X-Vis-Shutdown` khỏi đáp (giá trị khác `"1"` chỉ bị strip, không dừng), đặt cờ dừng trong `BoiCanh`; `http.serve` ngừng accept kết nối mới, đóng kết nối `DocDau` nhàn rỗi (buf rỗng) ngay thay vì chờ idle 20 s, ép `Connection: close` cho mọi đáp trong lúc drain để request đang xử lý/ghi hoàn tất, trả `Ok(())` khi `conns` rỗng; quá hạn **5 s** (`HAN_DRAIN`) đóng cưỡng bức kết nối còn lại rồi `Ok(())`.
- **Giới hạn trung thực**: đây là graceful drain theo yêu cầu handler (ví dụ endpoint admin có kiểm soát); chưa cài hook tín hiệu OS `SIGINT`/`SIGTERM` (vẫn là hạng mục riêng), không drain SSE đang mở quá hạn 5 s (bị đóng cưỡng bức như mọi kết nối còn lại).
- **Test**: `net_pkg_it/http_shutdown.rs` 2 test (giữ request `/slow` đang xử lý + strip header + `X-Vis-Shutdown: 0` không dừng + parity interp≡VM; đóng keep-alive nhàn rỗi ngay < 2 s).
