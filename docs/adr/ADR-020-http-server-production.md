<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-020 — HTTP server sản xuất: `http.resp_bytes` + phục vụ nhiều kết nối

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-875`; thi công `ST-842` |
| **Căn cứ** | `VD-875` §1; `ADR-018` (PA-A đã giao); kinh nghiệm dogfood `web/server/main.vis` (ảnh/font/wasm phải base64) |
| **Phạm vi** | **Additive**: `API-STD` `419 → 420` (`http.resp_bytes`), module giữ **27**; **0** dep; **0** `unsafe`; **0** đổi `VBC1 = 2`, `Value = 32B`, `API-CODES = 57`, `Ty` |

---

## 1. Vấn đề

`http.serve` bản `ADR-018` chỉ nhận **một** kết nối một lúc và `HttpResp.body` chỉ là `str`.
Máy chủ web thật (`web/server/main.vis`) phải mã hoá ảnh/font/wasm sang base64, tăng 33% băng thông
và thêm một lần giải mã; một client chậm giữ kết nối làm mọi client khác chờ. `ST-842` đóng hai nợ
này mà không mở lại quyết định nền tảng "closure `Value` chứa `Rc` nên không gửi xuyên luồng".

## 2. Hợp đồng `http.resp_bytes`

| `StdId` | Tên & chữ ký | Ngữ nghĩa |
|---|---|---|
| `HttpRespBytes` | `http.resp_bytes(status: int, headers: map[str, str], body: bytes) -> HttpResp` | Như `http.resp` nhưng thân là **byte thô**. Runtime tự tính `Content-Length = body.len()`, bỏ `Content-Length`/`Transfer-Encoding`/`Connection` do handler đặt (chống response splitting), ghi nguyên byte. `status` ngoài `100..=599` ⇒ `500`. |

- Biểu diễn: `HttpResp` vẫn là map `{status: int, headers: map[str,str], body: str|bytes}`; không
  thêm `Ty`, không đổi `Type::Map(Str, Error)` của `Ty::HttpResp`, không đổi `Value`.
- `http.resp` giữ nguyên chữ ký `str`; handler cũ không phải sửa.
- `X-Vis-Body-Encoding: base64` **giữ tương thích** (legacy): thân `str` + header này vẫn được
  giải mã; thân `bytes` + header này thì header bị bỏ và **byte được dùng trực tiếp** (không giải
  mã lần hai). Đường mới là `http.resp_bytes`; xoá hẳn legacy cần ADR riêng.
- `http.json`/`http.resp` không đổi.

## 3. Phục vụ nhiều kết nối: PA-B2 event loop hợp tác một luồng

### 3.1 Ràng buộc

Handler là `Value` (`Rc<Closure>`/`Rc<VmFunc>`), `Host` là `&mut dyn Host` không `Send`; `NetHost`
cũng `&mut`. Vì vậy **không** thể thread-per-connection, không thể pool worker. Phương án duy nhất
trong bất biến là **một luồng, nhiều kết nối, máy trạng thái hợp tác**; handler vẫn gọi tuần tự khi
một request đã đủ.

### 3.2 Mở rộng `NetHost` (ẩn, có default)

Thêm ba phương thức mặc định vào `vis-core::host::NetHost` (không phải API ngôn ngữ):

```rust
pub enum KetQuaThuDoc { DuLieu(Vec<u8>), ChuaCo, Eof, Loi(String) }

fn thu_accept(&mut self, tay: &str) -> Result<Option<String>, String>;
fn thu_doc(&mut self, tay: &str, toi_da: usize) -> KetQuaThuDoc;
fn thu_ghi(&mut self, tay: &str, du_lieu: &[u8]) -> Result<usize, String>;
```

- Default: `accept(·,1)`/`read(·,·,1)`/`write_all` để host mock cũ vẫn biên dịch; native `Net`
  override bằng non-blocking thật (set/restore `O_NONBLOCK`, `WouldBlock` ⇒ `ChuaCo`/`Ok(0)`).
- `NetGuard`, `AsyncNetHost`, `AsyncNet` forward/override theo cùng nghĩa.

### 3.3 Vòng lặp

- `MAX_CONN = 64`; đầy thì ngừng accept, backlog của listener giữ phần còn lại.
- Mỗi kết nối có trạng thái `DocDau` → `DocThan` → `GhiDap`; mỗi turn đọc/ghi tối đa một lát,
  round-robin theo thứ tự accept.
- Hạn **tuyệt đối**: header 5 s từ accept, thân 5 s từ khi đủ header, ghi 30 s. Quá hạn ⇒ `408`
  (đọc) hoặc đóng (ghi). Đây là thay đổi có chủ ý so với ADR-018 ("5 s mỗi lần read") để chặn
  slowloris nhỏ giọt.
- Trần sẵn có giữ nguyên: header 64 KiB, 100 header, thân 8 MiB; từ 0.8 (ADR-034/ST-972) có chunked
  đứng một mình + keep-alive nhiều yêu cầu + pipelining có trần (trước đó không chunked, không keep-alive),
  không TLS, `Connection: close`.
- Turn không có tiến triển ⇒ `sleep 1 ms` (không quay nóng). `serve_once` trả `Ok` sau khi kết nối
  duy nhất đóng; `serve` chỉ trả `Err` khi listener/accept lỗi thật.
- Handler chạy tuần tự. **Giới hạn thật**: handler CPU-heavy (SSR nặng, `sqlite` lâu) vẫn chặn mọi
  kết nối khác; event loop chỉ cứu thời gian **chờ I/O**. Muốn cứu cả CPU cần closure `Send`, tức
  ADR-012/W1..W4, ngoài phạm vi ST-842.

## 4. Router, query, body limit, CORS

- **Query parser**: đã có (`doc_dau` trả `query: Vec<(String,String)>`, percent-decode, `+` thành
  space). Giữ nguyên.
- **Body limit**: đã có 8 MiB + `413` trước khi đọc thân. Giữ nguyên.
- **Router param `/users/:id`** và **CORS**: tầng ViScript thuần (`web/server/lib/util.vis`,
  `headers.vis`), **không** thêm API runtime. Router là helper so khớp đoạn `:ten` và trả map tham
  số; CORS là helper trả header. Lý do: hình dạng route/CORS khác nhau theo ứng dụng, nhét vào
  `http.serve` sẽ khoá chính sách sớm.

## 5. Graceful shutdown `SIGINT`/`SIGTERM`: **KHÔNG** trong bất biến

- `std` không có API đăng ký signal an toàn.
- `rustix 1.1.6`: `signalfd` là `not_implemented!`; `kernel_sigaction` là `unsafe fn` (R2 cấm).
- `mio 1.2.5`: không có signal; `signal-hook`/`signal-hook-mio` là dependency mới (cấm).
- Vì vậy **không** hứa graceful drain khi nhận signal trong ST-842. Cách dừng có kiểm soát hiện có:
  `http.serve_once` cho test/one-shot; tiến trình production dừng bằng SIGTERM của process manager
  (đóng ngay, không drain). Nếu chủ dự án muốn drain thật, cần ADR mở ngoại lệ `unsafe` **hoặc**
  dependency signal; ghi thành nợ rõ, không giả vờ đã có.

## 6. Ảnh hưởng freeze

- `agent/API-STD.txt`: **420** hàm, 27 module (`http.resp_bytes`).
- `API-CODES`: **57** (không thêm mã; lỗi giao thức là status HTTP).
- `API-VBC1`: không đổi (builtin gọi theo tên như mọi `std.*`).
- Cache label đổi khi `VBC1`/artifact đổi; `PHIEN_BAN` của loader cập nhật nếu cần.

## 7. Test đỏ-trước

1. Unit `http_server.rs`: `resp_bytes` trả `Value::Bytes`; `doc_dap` nhận byte, giữ `Content-Type`,
   tự tính `Content-Length`; thân `bytes` + header legacy ⇒ dùng byte trực tiếp, bỏ header.
2. E2E `net_pkg_it/http_server.rs`: `serve_once` + `resp_bytes` ảnh nhị phân (byte `0x89 0x50 ...`)
   qua loopback, parity interp ≡ VM; client đọc đúng byte.
3. Đồng thời: client A gửi nửa header rồi ngủ 500 ms; client B gửi request đầy đủ phải nhận `200`
   trong < 300 ms; sau đó A hoàn tất vẫn nhận đáp đúng. Test này **đỏ** trên vòng lặp tuần tự cũ.
4. Slowloris: header nhỏ giọt quá 5 s ⇒ `408`; server còn sống.
5. Trần cũ: 431/413/501/400 giữ nguyên; handler trap ⇒ 500 rồi request sau 200.
6. E2E `web/server/main.vis`: `/healthz` 200; tệp png/wasm trả `application/octet-stream`/
   `application/wasm` với byte gốc (không base64).
7. `http.resp` cũ và `X-Vis-Body-Encoding` legacy vẫn xanh.

## 8. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Non-blocking trên Windows khác Unix | `set_nonblocking` của `std::net` portable; test 3 OS ở cổng cuối sóng |
| Ghi chậm giữ slot | hạn ghi 30 s + `MAX_CONN` |
| Handler CPU-heavy | ghi rõ giới hạn; không quảng cáo "song song thật" |
| Signal không drain | ghi nợ rõ; `serve_once` cho test |
| Base64 legacy bị bỏ sót | giữ nhánh cũ + test hồi quy |
