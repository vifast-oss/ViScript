<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý HTTP trong ViScript

## Mục tiêu

Tài liệu này mô tả cách sử dụng mô-đun `std/http` trong ViScript v0.91.0 cho hai nhóm tác vụ: gửi yêu cầu HTTP từ phía máy khách và phục vụ HTTP từ phía máy chủ. Nội dung tập trung vào mô hình gọi hàm, ngữ nghĩa kết quả, điều kiện bảo mật, các giới hạn vận hành và những điểm cần lưu ý khi triển khai.

## Phạm vi

Tài liệu áp dụng cho API `std/http` ở mức ngôn ngữ và thư viện chuẩn. Các ví dụ minh họa sử dụng máy chủ giả lập cục bộ [`../web/server/static/content/examples/http-mock.py`](../../web/server/static/content/examples/http-mock.py) (chạy `python3 web/server/static/content/examples/http-mock.py` trước khi thử các ví dụ máy khách).

Phạm vi bao gồm:

- máy khách HTTP đồng bộ: lấy thân phản hồi, lấy phản hồi đầy đủ, giải mã JSON, gửi yêu cầu với phương thức/tiêu đề/thân tùy biến;
- máy chủ HTTP/1.1: nhận một yêu cầu hoặc phục vụ liên tục, dựng phản hồi văn bản/nhị phân/JSON;
- kiểm thử cục bộ, triển khai sau reverse proxy và các giới hạn an toàn.

Ngoài phạm vi: TLS đầu cuối tại tiến trình ViScript, cân bằng tải, và các bảo đảm chống tấn công từ chối dịch vụ phân tán ở mức hạ tầng.

## Mô hình bảo mật và quyền truy cập

`std/http` tuân theo mô hình năng lực (capability) của ViScript.

- Khi chạy ở chế độ kiểm soát năng lực nghiêm ngặt, các thao tác mạng yêu cầu năng lực `cap[Net]` phù hợp với đích truy cập. Thiếu năng lực mạng sẽ gây lỗi trap `VS0604`.
- URL có lược đồ `http://` chỉ được phép trỏ tới loopback (`localhost`, `127.0.0.0/8`, `::1`).
- URL có lược đồ `https://` yêu cầu `cap[Net]` đúng host đích.
- URL chứa ký tự CR/LF bị từ chối.
- Trên môi trường không có host mạng tương ứng (ví dụ WASI hoặc cấu hình host không hỗ trợ), thao tác mạng bị chặn và phát sinh trap `VS0604`.
- Sai kiểu tham số là lỗi tĩnh (`VS0501`/`VS0412`); lỗi mạng, hết thời gian chờ hoặc lỗi phân tích dữ liệu được trả về dưới dạng `Err` dữ liệu.

## Client HTTP

### 1. Lựa chọn hàm theo nhu cầu

| Nhu cầu | Hàm | Hành vi với mã 4xx/5xx | Chuyển hướng |
|---|---|---|---|
| Lấy thân khi thành công | `http.get`/`get_timeout` | Trả `Err` | Theo chuyển hướng (GET, tối đa 5 lần) |
| Lấy thân nhị phân khi thành công (giữ nguyên byte) | `http.get_bytes`/`get_bytes_timeout` | Trả `Err` | Theo chuyển hướng (GET, tối đa 5 lần) |
| Đọc status/header/body với mọi mã | `http.get_resp`/`get_resp_timeout` | Trả `Ok` | Không theo chuyển hướng |
| Đọc status/header/body nhị phân với mọi mã | `http.get_resp_bytes`/`get_resp_bytes_timeout` | Trả `Ok` (map `status/headers/body bytes`) | Không theo chuyển hướng |
| Đọc status/header/body nhị phân theo redirect | `http.get_resp_bytes_redirect`/`get_resp_bytes_redirect_timeout` | Trả `Ok` (map `status/headers/body bytes`) mã cuối | Theo tối đa 5 redirect, gzip 2xx (`ST-1708`) |
| Lấy JSON đã giải mã | `http.get_json`/`get_json_timeout` | Trả `Err` | Theo chuyển hướng (GET, tối đa 5 lần) |
| Gửi method/body/header tùy ý | `http.request`/`request_timeout` | Trả `Ok` | Không |
| Gửi method/body nhị phân `bytes`, nhận `body: bytes` | `http.request_bytes`/`request_bytes_timeout` | Trả `Ok` (map `status/headers/body bytes`) | Không |
| POST form/JSON | `http.post`/`post_json` | Trả `Ok` | Không |
| PUT/PATCH/DELETE | `http.put`/`patch`/`delete` | Trả `Ok` | Không |
| Chỉ lấy header/phản hồi đầu | `http.head`/`head_timeout` | Trả `Ok` | Không |

Mọi hàm nhận URL kiểu `str` và trả `Result[_, Error]`; tham số timeout tính bằng mili giây (mặc định 5000 ms).

### 2. `get`: lấy thân phản hồi khi mã 2xx

```python
use std/http

fn main(net: cap[Net] @ "127.0.0.1"):
    match http.get("http://127.0.0.1:8765/x"):
        Ok(s): print("get: " + s)
        Err(e): print("lỗi get: " + e.message)
    match http.get_timeout("http://127.0.0.1:8765/x", 2000):
        Ok(s): print("timeout: " + s)
        Err(e): print("lỗi timeout: " + e.message)
```

### 3. `get_resp`: đọc status, header, body với mọi mã

`HttpResp` là bản ghi `{status: int, headers: map[str, str], body: str}`. Tên header được chuẩn hóa về chữ thường; `body` là chuỗi UTF-8 (byte không hợp lệ được thay thế theo cơ chế lossy, không phải `bytes`).

```python
use std/http

fn main(net: cap[Net] @ "127.0.0.1"):
    match http.get_resp("http://127.0.0.1:8765/x"):
        Ok(r):
            print(r["status"])
            print(r["body"])
            print(r["headers"]["content-type"] ?? "?")
        Err(e): print("lỗi: " + e.message)
    match http.get_resp("http://127.0.0.1:8765/redir"):
        Ok(r):
            print("redirect status:")
            print(r["status"])
        Err(e): print("lỗi redirect: " + e.message)
```

### 4. `get_json` và timeout

`get_json(url)` tương đương tổ hợp `get` rồi `json.decode` ở chế độ nghiêm ngặt; nếu thân phản hồi không phải JSON hợp lệ thì trả `Err`. Khi cần xử lý thân thô trước khi giải mã, có thể gọi `get` rồi tự dùng `json.decode`.

```python
use std/http
use std/json

fn main(net: cap[Net] @ "127.0.0.1"):
    match http.get_json("http://127.0.0.1:8765/data.json"):
        Ok(j):
            match json.get_path_int(j, "server.port"):
                Some(n): print("port={n}")
                None: print("port=?")
        Err(e): print("lỗi JSON: " + e.message)
    match http.get_json_timeout("http://127.0.0.1:8765/data.json", 2000):
        Ok(j):
            match json.encode(j):
                Ok(s): print(s)
                Err(e): print(e.message)
        Err(e): print("lỗi timeout: " + e.message)
```

Bài toán phân trang (`next`/cursor, trần số trang, lỗi giữa chừng) được trình bày tại [`huong-dan-phan-trang-api.md`](huong-dan-phan-trang-api.md).

### 5. Gửi dữ liệu: `post_json`, `request`

- `post_json(url, body)` gửi thân JSON (chuỗi) và tự đặt `Content-Type: application/json`.
- `request(method, url, body, headers)` nhận method kiểu `str` (ASCII, được chuẩn hóa về chữ hoa) và headers kiểu `map[str, str]`; các hàm tiện ích `post`/`put`/`patch` nhận thân kiểu `str`.
- Các header `host`, `content-length`, `connection`, `transfer-encoding` do máy khách tự thiết lập và không cho phép ghi đè từ tham số headers.

```python
use std/http

fn main(net: cap[Net] @ "127.0.0.1"):
    match http.post_json("http://127.0.0.1:8765/echo", r"""{"a":1}"""):
        Ok(r):
            print(r["status"])
            print(r["body"])
        Err(e): print("lỗi POST: " + e.message)
    match http.request("PUT", "http://127.0.0.1:8765/echo", "xin chao", {"X-Test": "1"}):
        Ok(r):
            print(r["status"])
            print(r["body"])
        Err(e): print("lỗi PUT: " + e.message)
    match http.delete("http://127.0.0.1:8765/echo"):
        Ok(r):
            print("DELETE")
            print(r["status"])
        Err(e): print(e.message)
```

### 6. Timeout, lỗi và giới hạn phía máy khách

- `get`/`get_json` coi mọi mã trạng thái ngoài 2xx là `Err`; `get_resp`/`request` trả `Ok` kèm `status` để bên gọi tự quyết định. `get_bytes`/`get_bytes_timeout` (từ `ST-1452`) trả `Ok(bytes)` giữ nguyên byte nhị phân (cùng quy tắc redirect/cookie/gzip/trần 8 MiB; chỉ 2xx; lỗi HTTP/mạng là `Err(Error)` `kind="network"`). `request_bytes`/`request_bytes_timeout` (`ST-1482`, `ADR-048`) gửi thân nhị phân `bytes` và trả `Ok(map {status, headers, body: bytes})` cho **mọi mã HTTP**, không tự theo redirect (giải nén `Content-Encoding` gzip cho 2xx); hạn chế 8 MiB thân request. `get_resp_bytes`/`get_resp_bytes_timeout` (`ST-1485`, `ADR-049`) là biến thể GET gọn của cùng đường này: trả `Ok(map {status, headers, body: bytes})` cho mọi mã HTTP, không tự theo redirect, gzip 2xx, cookie jar; tương đương `request_bytes("GET", url, b"", {})`. `get_resp_bytes_redirect`/`get_resp_bytes_redirect_timeout` (`ST-1708`, `ADR-124`, từ `v0.91.0`) là biến thể GET nhị phân **theo redirect tối đa 5** rồi trả phản hồi cuối (mọi mã, kể cả 4xx/5xx/304) cùng dạng map; thiếu `Location` trả mã gốc, quá 5 ⇒ `Err`, gzip chỉ 2xx, H1/H2 sync + async.
- Lỗi mạng/timeout/JSON là `Err` dữ liệu; thiếu `cap[Net]` là trap `VS0604`; sai kiểu tham số là lỗi tĩnh `VS0501`/`VS0412`.
- `http://` chỉ được dùng với loopback (`localhost`, `127.0.0.0/8`, `::1`); `https://` yêu cầu `cap[Net]` đúng host. URL chứa CR/LF bị từ chối.
- Giới hạn phản hồi: thân phản hồi tối đa 8 MiB, phần header tối đa 64 KiB; timeout là hạn thời gian chung của một lời gọi.
- Trong frame `async`, các lời gọi HTTP client (`get`/`head`/`get_json`/`get_resp`/`request` và các phương thức có thân) được thực thi hợp tác trên reactor; `time.sleep_ms` cũng nhường lịch hợp tác trong ngữ cảnh frame.

```python
use std/http

fn main(net: cap[Net] @ "127.0.0.1"):
    match http.head("http://127.0.0.1:8765/x"):
        Ok(h):
            print("HEAD status:")
            print(h["status"])
        Err(e): print(e.message)
    match http.get_timeout("http://127.0.0.1:8765/slow", 30):
        Ok(_): print("chậm: xong")
        Err(_): print("chậm: quá thời gian")
    match http.get("http://127.0.0.1:8765/missing"):
        Ok(_): print("404: lạ")
        Err(_): print("404: Err (get chỉ nhận 2xx)")
    match http.get_resp("http://127.0.0.1:8765/missing"):
        Ok(r):
            print("404 resp:")
            print(r["status"])
        Err(e): print(e.message)
```

### 7. Thử lại (retry) và backoff cho GET

Chỉ nên thử lại khi thao tác an toàn về mặt ngữ nghĩa: `GET`/`HEAD` là idempotent. Có thể thử lại với lỗi mạng/timeout, `429`, và `502`/`503`/`504`. Không nên thử lại `400`/`401`/`403`/`404`/`422` (lỗi phía gọi) và không thử lại `POST`/`PATCH` khi chưa có cơ chế khóa idempotency, vì có thể tạo tác dụng phụ lặp. Khi gặp `Retry-After` (giây) ở `429`/`503`, nên ưu tiên giá trị đó; ví dụ dưới dùng backoff `[0, 200, 500, 1000, 2000]` ms.

```python
use std/http
use std/map
use std/time

fn thu_lai(url: str) -> Result[str, str]:
    let cho = [0, 200, 500, 1000, 2000]
    var i = 0
    var loi = ""
    while i < cho.len():
        if i > 0:
            match time.sleep_ms(cho[i]):
                Ok(_): ()
                Err(e): loi = e.message
        match http.get_resp_timeout(url, 3000):
            Ok(r):
                let st = map.get_or(r, "status", 0)
                if st >= 200 and st < 300:
                    return Ok(map.get_or(r, "body", ""))
                if st < 500 and st != 429:
                    return Err("HTTP " + str(st) + ": lỗi 4xx, không thử lại")
                loi = "HTTP " + str(st)
            Err(e):
                loi = e.message
        i = i + 1
    Err("hết " + str(cho.len()) + " lần: " + loi)

fn main():
    match thu_lai("http://127.0.0.1:18082/"):
        Ok(s): print("OK " + s)
        Err(e): print("ERR " + e)
```

Với máy chủ luôn trả `503` (hoặc cổng chưa mở), chương trình in `ERR hết 5 lần: HTTP 503` sau 5 lượt; nếu máy chủ trả `200` thì in `OK <body>`. Cần lưu ý:

- **`get_resp_timeout` trả `Ok` cho cả 4xx/5xx**, nên cần tự kiểm tra `status`; trong khi `get`/`get_timeout` coi mọi mã ngoài 2xx là `Err` và không cho biết mã cụ thể.
- **Timeout là hạn của từng lượt**, không phải tổng thời gian; tổng xấu nhất xấp xỉ `số lượt × timeout + tổng backoff`. Nên đặt trần riêng nếu API chậm.
- **Trong frame async**: `get_resp`/`request` và `time.sleep_ms` đều được hỗ trợ theo cơ chế hợp tác (không chặn worker). Vẫn nên đặt timeout/trần tổng phù hợp vì đây là chờ mạng thực. `get_bytes`/`get_bytes_timeout` dùng chung state machine reactor với `get` (hình `ThanBytes`): chạy hợp tác trong frame async, kiểm `cap[Net]` fail-closed, không fallback blocking. `request_bytes`/`request_bytes_timeout` cũng chạy trong frame async (hình `DayDuBytes`, H1/H2) và trả `Err(Error)` `kind="network"`/`code` rõ khi thiếu `cap[Net]`; `get_resp_bytes`/`get_resp_bytes_timeout` dùng cùng đường đó.
- **Không thử lại mù quáng** khi handler có tác dụng phụ (thanh toán, gửi thư). Khóa idempotency ở header `Idempotency-Key` phải do phía máy chủ hỗ trợ, không tự suy ra từ URL. Mẫu đầy đủ: [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md).

## Server HTTP

### 1. Các hàm chính

`std/http` cung cấp máy chủ HTTP/1.1. Máy chủ hỗ trợ keep-alive cho nhiều yêu cầu tuần tự trên một kết nối, yêu cầu chunked đứng một mình, và pipelining có trần; không hỗ trợ TLS. Nhiều kết nối được phục vụ bằng vòng lặp sự kiện một luồng: máy khách chậm gửi header không chặn máy khách khác, nhưng handler vẫn chạy tuần tự. Máy chủ cần `cap[Net]` tương tự `net.listen`; trên WASI/không có host mạng sẽ trap `VS0604`; lỗi bind trả `Err` dữ liệu.

| Hàm | Chức năng |
|---|---|
| `http.serve(addr, xu_ly)` | Lắng nghe tại `addr` rồi phục vụ liên tục; mỗi kết nối có thể xử lý nhiều yêu cầu tuần tự theo giới hạn keep-alive |
| `http.serve_once(addr, xu_ly)` | Như `serve` nhưng chỉ phục vụ đúng một kết nối rồi trả `Ok(())` (phù hợp kiểm thử/E2E) |
| `http.resp(status, headers, body)` | Dựng `HttpResp` văn bản; hữu ích khi không thể viết trực tiếp map literal trộn kiểu |
| `http.resp_bytes(status, headers, body)` | Như `resp` nhưng thân là `bytes`, ghi trực tiếp (ảnh/font/wasm) |
| `http.json(status, value)` | Như `resp` nhưng thân là `json.encode` dạng compact và tự đặt `Content-Type: application/json` |
| `http.sse(events)` | Trả `text/event-stream` từ `stream[str]`: chunked, mỗi sự kiện thành `data: …` + dòng trống, kéo lười dần; hết stream ghi chunk `0` và đóng (không keep-alive). `HEAD` không kéo stream |
| `http.parse_multipart(content_type, body)` | Parse thân `multipart/form-data` (dùng `req["headers"]["content-type"]` + `req["body"]`) → `Result[list[map[str, str]], Error]`; mỗi phần `{name, filename, content_type, body}` (đều `str`), boundary RFC 2046, `Content-Disposition: form-data` (cần `name`), bỏ qua preamble/epilogue; trần 8 MiB body, 64 KiB/100 header mỗi phần, 1024 phần, 64 tham số mỗi header; chỉ phần UTF-8; **ST-1461** hỗ trợ `filename*` RFC 5987 UTF-8 (ưu tiên hơn `filename`) và gấp dòng header obs-fold (nối bằng khoảng trắng); chưa hỗ trợ nhị phân; từ `v0.91.0` dùng `http.parse_multipart_bytes(content_type, bytes)` cho phần `body: bytes` và `http.multipart_encode(list[MultipartPart], boundary)` (`ST-1707`, `ADR-123`) |

Ví dụ field văn bản gửi `curl -F "ten=ViScript"` được đọc bằng `http.parse_multipart` với `content-type` lấy từ `req["headers"]["content-type"]` và `body` từ `req["body"]`; kết quả `Ok(parts)` là `list[map[str, str]]` (mỗi phần có `name`, `filename`, `content_type`, `body`), lỗi dữ liệu trả `Err(e)` với `e.message`.

Handler nhận map yêu cầu `{method, path, query, headers, body}`:
- `path` đã tách query và giải mã percent-encoding;
- `query` và `headers` là `map[str, str]` (khóa header được chuẩn hóa về chữ thường; header trùng tên được nối bằng `", "`);
- `body` là chuỗi UTF-8 theo cơ chế lossy.

Handler trả `HttpResp` (được dựng bằng `http.resp`/`http.resp_bytes`/`http.json`/`http.sse`). Nếu status nằm ngoài khoảng `100..=599`, máy chủ trả 500.

`http.resp_bytes` nhận `bytes` (ví dụ từ `fs.read_bytes` + `bytes.from_list`) và ghi nguyên byte, không mã hóa base64. Header `X-Vis-Body-Encoding: base64` chỉ còn là cơ chế tương thích cũ cho `http.resp`.

`http.json(status, value)` mã hóa ở dạng compact và tự đặt `Content-Type: application/json`. Khi cần biểu diễn nhiều trường khác kiểu (ví dụ `bool` và `int`), nên dựng bản ghi có `derives Json` rồi truyền vào, vì map literal của ViScript yêu cầu các giá trị đồng nhất kiểu.

**SSE streaming (`ST-1433`)**: `http.sse(events)` nhận `stream[str]` (ví dụ `events.map(...)`/`fs.read_lines_stream(...)`), luôn trả `200`, `Content-Type: text/event-stream; charset=utf-8`, `Cache-Control: no-cache`, `X-Accel-Buffering: no`, `Transfer-Encoding: chunked`, `Connection: close`. Mỗi sự kiện được chuẩn hoá CRLF/CR→LF, xuất từng dòng `data: <dòng>` + dòng trống; HTTP/1.1 đóng gói HTTP chunk (`Transfer-Encoding: chunked`), HTTP/1.0 ghi thô và đóng sau sự kiện cuối, và **chỉ kéo sự kiện kế tiếp sau khi chunk trước ghi xong** (backpressure 1 sự kiện). Stream lỗi hoặc phần tử không phải `str` sẽ ghi chunk kết thúc `0` rồi đóng; `HEAD` trả header rỗng thân và không kéo stream. Stream callback vẫn chạy trên vòng lặp sự kiện một luồng nên không nên chặn lâu; chưa có `Last-Event-ID`/resume hay TLS server.

```python
use std/http
use std/map

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "/")
        if p == "/health":
            http.json(200, {"ok": true})
        else:
            http.resp(404, {}, "không thấy: " + p)
    match http.serve_once("127.0.0.1:8080", xu_ly):
        Ok(_): print("đã phục vụ 1 yêu cầu")
        Err(e): print("lỗi: " + e.message)
```

Chạy chương trình rồi gọi `curl -i http://127.0.0.1:8080/health`. Ví dụ đầy đủ: [`../web/server/static/content/examples/http-server.vis`](../../web/server/static/content/examples/http-server.vis). Ví dụ API CRUD + SQLite: [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md).

### 2. Giới hạn và hành vi của máy chủ

Máy chủ áp dụng các trần theo cơ chế fail-closed:

- **Vòng lặp không ngủ khi có tiến triển (`ST-1435`/`ST-1440`)**: `xu_ly_lat` trả cờ tiến triển (đọc/ghi được byte, xử lý xong header/thân/handler); khi không có tiến triển, trong **20 ms** sau hoạt động gần nhất nghỉ **100 µs** (keep-alive phản hồi nhanh), nhàn rỗi lâu hơn về **1 ms** để không quay nóng.
- **Graceful drain (`ST-1434`)**: handler trả header nội bộ `X-Vis-Shutdown: 1` (giá trị đúng `"1"`; mọi giá trị `X-Vis-Shutdown` khác cũng bị bỏ khỏi đáp) ⇒ `http.serve` **ngừng accept kết nối mới**, đóng ngay kết nối keep-alive nhàn rỗi (không chờ idle 20 s), để các request đang xử lý/ghi hoàn tất, ép `Connection: close` cho đáp còn lại rồi trả `Ok(())`; quá hạn drain **5 s** thì đóng cưỡng bức phần còn lại và trả `Ok(())`. Header `X-Vis-Shutdown` bị strip khỏi đáp client. `http.serve_once` không bị ảnh hưởng (vốn đã đóng sau đúng một kết nối). Từ `ST-1436`, `vis run` trên nền native (feature `http2`) cài hook `SIGINT`/`SIGTERM` (Unix: mã `130`/`143`) và Ctrl-C (Windows): khi `http.serve`/`serve_once` đang chạy, tín hiệu đầu đặt cờ dừng mềm đi vào đúng đường drain trên (server thoát `0`); tín hiệu lần hai thoát ngay theo mã tín hiệu. Từ `ST-1438`, interp/VM kiểm cờ tại safe point mỗi 1024 bước: handler lặp dài bị trap `t0558` (trả 500 cho request đang chạy) để server drain nhanh thay vì giữ event loop tới hết hạn drain hoặc safety fuel. Chương trình không có HTTP đang chạy thoát ngay `130`/`143`; core build không bật `http2` giữ hành vi tín hiệu mặc định của OS.

- dòng yêu cầu + header tối đa **64 KiB** (quá trần trả 431);
- thân yêu cầu tối đa **8 MiB** (quá trần trả 413);
- có đồng thời `Content-Length` và `Transfer-Encoding` ⇒ 400;
- chỉ chấp nhận `Transfer-Encoding: chunked` đứng một mình (các dạng khác ⇒ 501);
- mỗi lần đọc trong quá trình nhận yêu cầu chờ tối đa **5 000 ms** (408, nhằm hạn chế giữ kết nối chậm);
- thời gian chờ nhàn rỗi giữa các yêu cầu keep-alive là **20 s**;
- tối đa **100** header và **1000** yêu cầu trên một kết nối.

Khi handler gây trap, runtime ghi một dòng ra stderr, trả 500 và tiếp tục phục vụ (riêng `serve_once` kết thúc sau kết nối đó và luôn ép `Connection: close`). Các header `Content-Length`/`Transfer-Encoding` do handler đặt bị bỏ qua; runtime tự tính từ thân phản hồi để tránh lỗi chia tách phản hồi (response splitting).

### 3. Tự dựng máy chủ bằng `std/net` (khi cần kiểm soát thấp hơn)

Vẫn có thể dùng `net.listen/accept/read/write` để tự dựng. Ví dụ: [`../web/server/static/content/examples/http-server-thu-cong.vis`](../../web/server/static/content/examples/http-server-thu-cong.vis). Khi tự dựng, người triển khai phải tự kiểm soát trần header/body, timeout đọc và quy tắc một yêu cầu trên một kết nối; không nên mở trực tiếp ra Internet công khai vì không có TLS.

## Kiểm thử, triển khai và vận hành

### 1. Kiểm thử cục bộ

Các ví dụ máy khách trong tài liệu giả định đã chạy máy chủ giả lập:

```bash
python3 web/server/static/content/examples/http-mock.py
```

Lưu ý rằng kiểm thử tài liệu dạng doc-smoke thường chỉ thực hiện `vis check`, không tự chạy mạng.

### 2. Ghi log và đo độ trễ bằng cách bọc handler

`http.serve` không tự ghi log. Cách tiếp cận gọn là bọc handler: nhận `HttpReq`, gọi handler thật, đo thời gian rồi in một dòng ra stderr (stdout dành cho dữ liệu). Vì máy chủ thực thi handler tuần tự, log được ghi theo đúng thứ tự xử lý; dưới systemd hoặc reverse proxy, log sẽ được gom vào `journalctl`.

```python
use std/http
use std/io
use std/map
use std/time

fn main():
    let xu_ly = fn(req):
        http.json(200, {"ok": true})
    let co_log = fn(req):
        let t0 = time.monotonic_ms()
        let dap = xu_ly(req)
        let ms = time.monotonic_ms() - t0
        let m = map.get_or(req, "method", "?")
        let p = map.get_or(req, "path", "/")
        let st = map.get_or(dap, "status", 0)
        io.eprintln("{m} {p} -> {st} {ms}ms")
        dap
    match http.serve_once("127.0.0.1:18080", co_log):
        Ok(_): print("xong")
        Err(e): print("lỗi: " + e.message)
```

Chạy và gọi `curl -sS http://127.0.0.1:18080/health`, stderr nhận:

```text
GET /health -> 200 0ms
```

Đổi `serve_once` thành `http.serve` cho dịch vụ chạy dài; phần bọc handler giữ nguyên.

Lưu ý vận hành:

- Đo bằng `time.monotonic_ms` (không dùng đồng hồ tường) để tránh sai lệch khi hệ thống chỉnh giờ.
- `status` lấy từ map đáp (`HttpResp` là map có `status`/`headers`/`body`). Nếu handler trap, runtime trả 500 sau khi wrapper đã thoát; nếu cần ghi log cả trường hợp trap, phải xử lý `match`/`Err` bên trong handler.
- Không ghi body/header thô vào log vì có thể chứa token, cookie hoặc dữ liệu cá nhân. Thông tin tối thiểu nên gồm `method`, `path`, `status`, `ms`.
- Một dòng cho một request giúp việc phân tích log đơn giản hơn.
- `io.eprintln` ghi theo tiến trình; do handler chạy tuần tự nên không có hiện tượng xen dòng giữa các request.

### 3. Trả HTML và thoát dữ liệu

`http.resp` có thể trả HTML (`Content-Type: text/html; charset=utf-8`), nhưng mọi chuỗi do người dùng cung cấp phải được thoát trước khi ghép vào thẻ để tránh XSS. Hàm `str.escape_html` thoát đúng 5 ký tự `& < > " '` và dùng được cho cả nội dung lẫn giá trị thuộc tính.

```python
use std/http
use std/str

fn trang(tieu_de: str, ten: str) -> str:
    let d = "<h1>" + str.escape_html(tieu_de) + "</h1>"
    d + "<p>Chào " + str.escape_html(ten) + "</p>"

fn main():
    let xu_ly = fn(req):
        let ten = "<script>alert(1)</script>"
        http.resp(200, {"Content-Type": "text/html; charset=utf-8"}, trang("Chào", ten))
    match http.serve_once("127.0.0.1:18081", xu_ly):
        Ok(_): print("xong")
        Err(e): print("lỗi: " + e.message)
```

`curl -sS http://127.0.0.1:18081/` nhận:

```text
<h1>Chào</h1><p>Chào &lt;script&gt;alert(1)&lt;/script&gt;</p>
```

Lưu ý:

- Chỉ thoát một lần trên văn bản gốc; không thoát lại HTML đã được ghép.
- Không dùng `escape_html` cho JSON (`json.encode`), URL (`url.encode`) hay ngữ cảnh `<script>`/`<style>`.
- Đây không phải bộ làm sạch HTML (sanitizer). Nếu cần cho phép một tập thẻ hạn chế, hãy dùng bộ render Markdown hoặc cơ chế allow-list phù hợp.

### 4. Triển khai webhook trên máy chủ

`http.serve` có thể bind các địa chỉ như `127.0.0.1:8080`, `0.0.0.0:8080`, `[::]:8080` hoặc một IP LAN. Tuy nhiên, máy chủ ViScript không hỗ trợ TLS, không có cơ chế chống DDoS đầy đủ và xử lý handler tuần tự. Vì vậy, trong môi trường production nên đặt sau reverse proxy có TLS và giới hạn truy cập; chỉ mở thẳng ra Internet khi đã đánh giá và chấp nhận rủi ro.

Bài hướng dẫn đầu-cuối (webhook JSON + `time.parse_with` + sinh tài liệu): [`huong-dan-webhook.md`](huong-dan-webhook.md). Ví dụ ngắn: [`../web/server/static/content/examples/webhook-don-gian.vis`](../../web/server/static/content/examples/webhook-don-gian.vis). Router nhiều tuyến + middleware: [`huong-dan-http-router.md`](huong-dan-http-router.md). Cache ETag/304: [`huong-dan-http-cache.md`](huong-dan-http-cache.md).

Ví dụ cấu hình Caddy (tự động chứng chỉ):

```text
example.com {
    reverse_proxy 127.0.0.1:8080
    request_body {
        max_size 8MB
    }
}
```

Ví dụ cấu hình nginx:

```nginx
server {
    listen 443 ssl;
    http2 on;
    server_name example.com;
    ssl_certificate     /etc/letsencrypt/live/example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/example.com/privkey.pem;
    client_max_body_size 8m;          # khớp trần body của ViScript
    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_read_timeout 10s;        # handler đồng bộ, không nên treo lâu
        proxy_http_version 1.1;
        proxy_set_header Connection close;
    }
}
```

Ví dụ unit systemd (user riêng, hệ tệp chỉ đọc, chỉ mở đúng thư mục ghi):

```ini
[Unit]
Description=ViScript webhook
After=network.target

[Service]
Type=simple
User=visapp
Group=visapp
WorkingDirectory=/opt/webhook
ExecStart=/opt/webhook/vis run /opt/webhook/main.vis
Restart=on-failure
RestartSec=2
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/visapp
# Nếu bật strict-caps: mã phải khai cap[Net] cho đúng host:port.

[Install]
WantedBy=multi-user.target
```

Khuyến nghị vận hành:

- **Log**: handler trap in một dòng ra stderr, có thể theo dõi bằng `journalctl -u viscript-webhook -f`.
- **Dừng dịch vụ**: `systemctl stop` gửi SIGTERM; từ `ST-1436`, `vis run` (native, feature `http2`) bắt `SIGTERM` để `http.serve` drain mềm (ngừng accept, hoàn tất request đang xử lý tối đa 5 s rồi thoát `0`); tín hiệu lần hai vẫn buộc thoát `143`. Vẫn nên dừng khi hệ thống rảnh hoặc sau health-check để tránh request dài quá hạn drain.
- **Đồng thời**: vòng lặp sự kiện phục vụ nhiều kết nối, nhưng handler thực thi tuần tự; proxy nên đặt `proxy_read_timeout` ngắn và áp dụng `limit_conn`/rate-limit. Body/header vượt trần đã bị từ chối bởi 413/431 (proxy nên chặn sớm cùng ngưỡng).
- **Không** mở cổng ViScript trực tiếp ra Internet: không có TLS và không có cơ chế chống slowloris phân tán đầy đủ (dù đã có timeout đọc từng giai đoạn và timeout nhàn rỗi keep-alive).
- **Kiểm tra sức khỏe**: dùng `curl -fsS https://example.com/health` trong cron hoặc hệ thống giám sát uptime.

## Giới hạn và lưu ý an toàn

### Bảng chọn nhanh

| Nhu cầu | Lựa chọn |
|---|---|
| Thân text khi 2xx | `http.get` |
| Status/header/body với mọi mã | `http.get_resp` |
| JSON đã giải mã | `http.get_json` |
| Method/body/header tùy ý | `http.request` |
| Chỉ kiểm tra tồn tại/header | `http.head` |
| Server webhook/healthcheck | `http.serve` / `http.serve_once` + `http.resp` / `http.json` / `http.resp_bytes` |

### Các điểm cần chú ý

- **Mã 404 không đồng nghĩa lỗi mạng**: `get` trả `Err`, còn `get_resp` trả `Ok` với `status: 404`.
- **Chuyển hướng**: chỉ `get`/`get_json` tự theo chuyển hướng (GET, tối đa 5 lần); `get_resp`/`request` trả nguyên mã 3xx.
- **Khóa header viết thường**: dùng `r["headers"]["content-type"]`; truy cập khóa không tồn tại bằng `[]` có thể gây trap, nên dùng `?? "?"` hoặc `map.get`.
- **Body phía máy khách là `str` lossy**: không có API bytes cho phản hồi máy khách; dữ liệu nhị phân cần cơ chế mã hóa phù hợp (ví dụ base64) ở tầng ứng dụng.
- **`http://` chỉ dành cho loopback**; để gọi host khác cần `https://` và `cap[Net]` phù hợp.
- **Quên chạy mock server**: các ví dụ trong tài liệu cần `python3 web/server/static/content/examples/http-mock.py`; doc-smoke không tự chạy mạng.
- **Timeout tính bằng mili giây**, không phải giây; mặc định 5000 ms.
- **Máy chủ không có TLS**: cần đặt sau reverse proxy khi triển khai công khai.
- **Handler chạy tuần tự**: event loop có thể phục vụ nhiều kết nối, nhưng handler không chạy song song; cần thiết kế handler nhanh và đặt giới hạn ở proxy.
- **Giới hạn máy chủ**: header + dòng yêu cầu 64 KiB, body 8 MiB, timeout đọc 5 000 ms mỗi lần đọc, idle keep-alive 20 s, tối đa 100 header và 1000 yêu cầu/kết nối.

## Tham chiếu

- Ví dụ máy chủ HTTP tối giản: [`../web/server/static/content/examples/http-server.vis`](../../web/server/static/content/examples/http-server.vis)
- Ví dụ tự dựng bằng `std/net`: [`../web/server/static/content/examples/http-server-thu-cong.vis`](../../web/server/static/content/examples/http-server-thu-cong.vis)
- Ví dụ webhook đơn giản: [`../web/server/static/content/examples/webhook-don-gian.vis`](../../web/server/static/content/examples/webhook-don-gian.vis)
- Máy chủ giả lập cho ví dụ máy khách: [`../web/server/static/content/examples/http-mock.py`](../../web/server/static/content/examples/http-mock.py)
- Hướng dẫn phân trang API: [`huong-dan-phan-trang-api.md`](huong-dan-phan-trang-api.md)
- Hướng dẫn API CRUD + SQLite: [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md)
- Hướng dẫn webhook: [`huong-dan-webhook.md`](huong-dan-webhook.md)
- Hướng dẫn router HTTP: [`huong-dan-http-router.md`](huong-dan-http-router.md)
- Hướng dẫn cache HTTP (ETag/304): [`huong-dan-http-cache.md`](huong-dan-http-cache.md)
- Hướng dẫn idempotency cho webhook: [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md)
