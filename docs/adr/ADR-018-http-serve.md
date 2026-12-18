<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-018 — Máy chủ HTTP trong `std/http`: `http.serve` và `http.serve_once`

## Tóm tắt

Văn bản này ghi nhận quyết định bổ sung năng lực máy chủ HTTP tối giản vào mô-đun `std/http` của ViScript thông qua hai hàm `http.serve` và `http.serve_once`. Quyết định được chấp thuận theo phương án PA-A (xử lý tuần tự, một kết nối tại một thời điểm) và đã được triển khai. Phạm vi thay đổi là bổ sung (additive), không đưa thêm phụ thuộc, không dùng `unsafe`, không làm thay đổi `VBC1`/`Value`/`API-CODES`, và chỉ bổ sung hai biến thể `Ty` là `HttpReq` và `FnHttpReqResp`.

## Bối cảnh

Trước quyết định này, `std/http` đã cung cấp 15 hàm phía máy khách (`get`, `get_resp`, `request`, `post_json`, …) nhưng chưa có khả năng đóng vai trò máy chủ. Do đó, các kịch bản như webhook, điểm kiểm tra sức khỏe (healthcheck) hoặc phục vụ phản hồi JSON buộc người dùng phải tự dựng bằng `std.net.listen/accept/read/write` (tự phân tích cú pháp HTTP, dễ sai; xem [`web/server/static/content/examples/http-server-thu-cong.vis`](../../web/server/static/content/examples/http-server-thu-cong.vis)) hoặc gọi tiến trình bên ngoài. Nhu cầu này đã được xác định trong `KE-HOACH` mục B1.

Phạm vi của bản quyết định này cố ý không bao gồm TLS, HTTP/2 và keep-alive. TLS đòi hỏi phụ thuộc bên ngoài hoặc một ADR riêng; mô hình HTTP/1.1 với một yêu cầu trên một kết nối được đánh giá là đủ cho webhook/healthcheck và giúp giữ bề mặt tấn công ở mức nhỏ.

Các căn cứ liên quan: `VD-764` §Pha B (B1: `std.http.serve` + `serve_once`, `HttpReq`, dùng lại `HttpResp`); `agent/archive/proposals/KE-HOACH-v0.5-v1.0.md:58,116`; bài học `#25` (trần header); `ADR-008` (dải UTC chỉ liên quan ví dụ).

## Quyết định

### 1. Hợp đồng API được chấp thuận

| `StdId` | Tên & chữ ký | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `HttpServe` | `http.serve(addr: str, xu_ly: fn(HttpReq) -> HttpResp) -> Result[(), Error]` | Thực hiện `net.listen(addr)` rồi vào vòng lặp vô hạn: với mỗi kết nối, đọc **một** yêu cầu, gọi `xu_ly`, ghi đáp ứng, rồi đóng kết nối. Chỉ trả `Err` khi bind/listen thất bại; lỗi ở từng kết nối được xử lý bằng đáp ứng 4xx/5xx rồi tiếp tục phục vụ. Cần `cap[Net]`; trên WASI trả `VS0604`. |
| `HttpServeOnce` | `http.serve_once(addr: str, xu_ly: fn(HttpReq) -> HttpResp) -> Result[(), Error]` | Tương tự `serve` nhưng chỉ xử lý **đúng một** kết nối rồi trả `Ok(())` — phục vụ kiểm thử/E2E và cho phép người dùng tự viết vòng lặp `while` kiểm soát riêng. |
| `HttpReq` (kiểu) | map `{method: str, path: str, query: map[str, str], headers: map[str, str], body: str}` | `path` đã tách query và đã percent-decode; `method` giữ nguyên chữ hoa như trong yêu cầu; `headers` dùng khóa chữ thường; `body` là UTF-8 lossy (byte sai được thay bằng `U+FFFD`) — dữ liệu nhị phân phải mã hóa base64. |
| `HttpResp` (tái dùng) | map `{status: int, headers: map[str, str], body: str}` | Tương tự `get_resp`; runtime tự tính `Content-Length` từ `body` và bỏ các trường `Content-Length`/`Transfer-Encoding` do handler đặt (chống response splitting). |

Lý do có hai hàm: `serve` là đường chạy thực tế; `serve_once` giúp kiểm thử không cần kết thúc tiến trình và cho phép người dùng tự kiểm soát vòng lặp (kết nối luân phiên, giới hạn số yêu cầu). `serve` không có tham số “dừng” vì chưa cần thiết: việc dừng được thực hiện bằng tín hiệu HĐH (Ctrl-C) hoặc `proc.exit` (ADR-016, đã có từ `VD-765`).

Lý do `HttpReq` là map, không phải `RecId`: cùng lập luận với `HttpResp` (`crates/vis-hir/src/stdlib/ty.rs:54`), nhằm không tác động bảng record dựng sẵn / `Value` 32 B; `Ty::HttpReq => Type::Map(Str, Error)` và `Ty::FnHttpReqResp => Type::Error` (kiểm tra số đối số ở tầng chạy như `list.sort_by`/`map`).

### 2. Giới hạn an toàn (fail-closed)

| Hạng mục | Trần | Khi vượt |
|---|---|---|
| Dòng yêu cầu + toàn bộ header | **64 KiB** | Đáp `431 Request Header Fields Too Large`, đóng kết nối |
| Thân yêu cầu (`Content-Length`) | **8 MiB** | Đáp `413 Payload Too Large`, đóng kết nối, **không** đọc tiếp |
| Thời gian đọc header/thân | **5 000 ms** mỗi lần `read` | Đáp `408 Request Timeout`, đóng kết nối (chống Slowloris) |
| Số header | **100** | `431` |
| `Content-Length` | Chỉ chữ số, khớp `body.len()`; **cấm** đồng thời `Transfer-Encoding` | `400` (chống request smuggling) |
| `Transfer-Encoding: chunked` | **Chưa hỗ trợ** | `501 Not Implemented`, đóng kết nối |
| Kết nối đồng thời | **1** (tuần tự, PA-A) | Backlog của `listen` giữ phần còn lại; PA-B mới mở pool |

Quy ước xử lý header: header lạ/trùng được chuẩn hóa khóa về chữ thường; khi trùng khóa thì nối giá trị bằng `", "` theo RFC 9110 §5.3; header không có `:` ⇒ `400`. `Connection: keep-alive` bị bỏ qua ở bản PA-A; từ 0.8 xem [ADR-034](ADR-034-http-keep-alive-chunked.md) (keep-alive + chunked thay thế các dòng §3/§4 liên quan).

### 3. Xử lý lỗi và trap

- Handler trả `HttpResp` bất kỳ; nếu `status` nằm ngoài `100..=599` thì runtime chuẩn hóa về `500`.
- Nếu handler gây trap (`assert`, chia 0, `VS05xx`): runtime bắt `Abort`, ghi log một dòng ra `stderr`, đáp `500 text/plain`, và **tiếp tục** vòng lặp — một yêu cầu lỗi không làm chết máy chủ.
- Handler không trả `Err` vì chữ ký trả `HttpResp`; khi cần báo lỗi nghiệp vụ, handler đặt `status` + `body` tương ứng.
- Lỗi `accept` tạm thời (`EINTR`) được thử lại; lỗi listener chết dẫn đến trả `Err`.

## Lý do và phương án thay thế

### PA-A (được khuyến nghị và chấp thuận) — tuần tự, một kết nối một lúc

Phương án này tái sử dụng `NetHost` (`listen/accept_timeout/read/write/close_listen`) trong `vis-host-native`; phần phân tích yêu cầu đặt trong `crates/vis-runtime/src/stdlib/dispatch/`; việc gọi handler thực hiện qua `Host::call`. Phương án không cần phụ thuộc mới, không cần `unsafe`, không đụng `Value`/`Abort`. Ước lượng công sức ban đầu là 3–4 ngày (parse + giới hạn + 12 ca + tài liệu).

- Phù hợp trực tiếp với nhu cầu webhook/healthcheck; hiệu năng đủ cho tải nhẹ (mỗi kết nối chỉ tốn khoảng vài chục micro-giây để parse).
- Đánh đổi: một máy khách chậm có thể giữ kết nối tới 5 giây (đã có timeout) và chặn máy khách kế tiếp trong khoảng thời gian đó.

### PA-B — pool `StealPool` + N worker

Mở nhiều kết nối song song; đòi hỏi `Value`/closure `Send` hoặc đóng gói handler thành `Arc` + khóa. Do `Value` chứa `Rc`, phương án này buộc thay đổi sâu trong `vis-core`/worker (tương tự `W1..W4`). Vì vậy, không thực hiện trong sóng này; nếu cần, xem xét ADR riêng sau khi PA-A ổn định. (Backlog của `listen` vẫn giữ kết nối chờ.)

### PA-C — chỉ tài liệu mẫu

Giữ `web/server/static/content/examples/http-server-thu-cong.vis`, không thêm API. Phương án rẻ nhưng không đáp ứng mục tiêu B1 và vẫn buộc người dùng tự phân tích/sinh lỗi HTTP.

**Kết luận lựa chọn**: chọn **PA-A** cho `v0.5.0`; để PA-B cho sóng sau.

## Hệ quả

### Ảnh hưởng đến bề mặt API và tương thích

- `agent/API-STD.txt`: **401 → 404** (`http.serve`, `http.serve_once`; `HttpReq` là kiểu, không phải dòng hàm — nếu A0 muốn đếm cả kiểu thì 405); `MODULES` giữ **27**. (Ghi chú trạng thái triển khai trong bản gốc cũng nêu cập nhật `API-STD` `409 → 412` khi thêm `http.resp` theo `VD-766`.)
- `Ty`: bổ sung `HttpReq`, `FnHttpReqResp`; `stdid_tests.rs`/`stdlib_ty.rs` cập nhật cùng commit mã.
- `API-CODES` **không đổi** (400/413/431/501 là mã trạng thái HTTP, không phải mã chẩn đoán ViScript).
- Việc sinh lại `API-STD.txt` vẫn chỉ do Agent 0 thực hiện (`VD-129`).

### Kế hoạch kiểm chứng (đỏ-trước)

1. **E2E loopback**: `spawn http.serve_once(...)` + client `net.connect` gửi `GET /a?x=1`; xác nhận method/path/query/header/body trong handler; client đọc đúng status + body; đóng sạch.
2. **Parity interp ≡ VM**: cùng chương trình, cùng stdout trên hai engine (`web/server/static/content/examples/http-server.vis`).
3. **Giới hạn**: header 64 KiB + 1 ⇒ `431`; `Content-Length: 8388609` ⇒ `413` (không đọc thân); thiếu dòng trống quá 5 s ⇒ `408`; `Transfer-Encoding: chunked` ⇒ `501`; `Content-Length` + `Transfer-Encoding` cùng lúc ⇒ `400`.
4. **Parse**: query percent-decode (`%20` ⇒ space, `+` ⇒ space), header trùng nối `", "`, khóa header hoa ⇒ hạ chữ thường, body UTF-8 lossy.
5. **Handler trap** ⇒ `500`, server còn sống (yêu cầu thứ hai vẫn `200`).
6. **Response splitting**: handler đặt `Content-Length: 999`/`Transfer-Encoding` ⇒ runtime ghi đè/bỏ.
7. **Nền tảng thiếu**: WASI ⇒ `VS0604`; thiếu `cap[Net]` ⇒ lỗi quyền như `net.listen`.
8. **Tài liệu**: `docs/xu-ly-http.md` §8 server; `web/server/static/content/examples/http-server.vis` + smoke 2 engine; `docs/thu-vien-chuan.md` bảng http.

### Rủi ro và biện pháp giảm thiểu

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| Request smuggling (CL+TE, TE lạ) | Từ chối khi có cả hai; chỉ nhận `Content-Length` số; kiểm thử 3 ca |
| Slowloris giữ kết nối | Timeout 5 s mỗi lần đọc + trần header; PA-B mới cần thêm cơ chế mở rộng |
| Handler trap làm chết server | Bắt `Abort`, đáp 500, ghi log stderr, tiếp tục vòng lặp |
| `Content-Length` sai do handler | Runtime tự tính từ `body`, bỏ header do handler đặt |
| Người dùng kỳ vọng có HTTPS/HTTP2 | Tài liệu ghi rõ “HTTP/1.1, không TLS, một request/kết nối” |
| Tuần tự chậm với nhiều client | Ghi rõ giới hạn; PA-B để sóng sau; backlog vẫn nhận kết nối |

### Ghi chú triển khai theo bản gốc

Bản gốc ghi lại trình tự công việc sau khi A0 duyệt: `[ST-726a]` `Ty::HttpReq`/`FnHttpReqResp` + registry + parse/limit trong dispatch + `stdid_tests`; `[ST-726b]` E2E loopback + 7 ca giới hạn/trap/response-splitting + parity hai engine; `[ST-726c]` `web/server/static/content/examples/http-server.vis` + `docs/xu-ly-http.md` §8 + `thu-vien-chuan`; smoke 2 engine; `[ST-00]` API-STD regen (A0), QUEUE/R151, `gate --fast` + `vis-diff lech=0`.

## Trạng thái

**`ACCEPTED` + đã triển khai**. Quyết định PA-A được duyệt qua **`VD-765`**; thi công ở **`ST-732a/b`** theo **`VD-766`** (thêm `http.resp`; `API-STD` `409 → 412`).

## Tham chiếu

- `VD-764` §Pha B (B1: `std.http.serve` + `serve_once`, `HttpReq`, dùng lại `HttpResp`)
- `VD-765` (duyệt PA-A; cơ sở dừng bằng tín hiệu HĐH / `proc.exit` theo ADR-016)
- `VD-766` (thi công `ST-732a/b`, thêm `http.resp`, cập nhật `API-STD` `409 → 412`)
- `agent/archive/proposals/KE-HOACH-v0.5-v1.0.md:58,116`
- Bài học `#25` (trần header)
- [ADR-008](ADR-008-stdlib-v13-time-crypto.md) (dải UTC chỉ liên quan ví dụ)
- [ADR-016](ADR-016-proc-pid-exit.md) (`proc.exit`)
- [ADR-034](ADR-034-http-keep-alive-chunked.md) (keep-alive + chunked từ 0.8)
- [`web/server/static/content/examples/http-server-thu-cong.vis`](../../web/server/static/content/examples/http-server-thu-cong.vis)
- [`web/server/static/content/examples/http-server.vis`](../../web/server/static/content/examples/http-server.vis)
- `crates/vis-hir/src/stdlib/ty.rs:54` (lập luận kiểu map cho `HttpResp`/`HttpReq`)
- `docs/xu-ly-http.md` §8
- `docs/thu-vien-chuan.md`
- `agent/API-STD.txt`, `VD-129` (quyền sinh lại API-STD)
