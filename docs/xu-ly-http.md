<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý HTTP thực hành

`std.http` là HTTP client đồng bộ: `get` lấy **thân** khi 2xx, `get_resp` trả `HttpResp`
cho **mọi** mã, `get_json` = `get` + `json.decode`; từ `VD-766` có thêm **server**
`http.serve`/`serve_once`. Trang này phân biệt các nhóm hàm, cách gửi dữ liệu, timeout, server và
các bẫy về status/header/cap. Ví dụ dùng mock loopback
[`../web/server/static/content/examples/http-mock.py`](../web/server/static/content/examples/http-mock.py) (chạy `python3 web/server/static/content/examples/http-mock.py` trước).

## 1. Chọn hàm theo nhu cầu

| Nhu cầu | Hàm | Status 4xx/5xx | Redirect |
|---|---|---|---|
| Lấy thân khi thành công | `http.get`/`get_timeout` | `Err` | theo (GET, ≤ 5) |
| Đọc status/header/body mọi mã | `http.get_resp`/`get_resp_timeout` | `Ok` | **không** theo |
| Lấy JSON đã decode | `http.get_json`/`get_json_timeout` | `Err` | theo (GET, ≤ 5) |
| Gửi method/body/header tuỳ ý | `http.request`/`request_timeout` | `Ok` | không |
| POST form/JSON | `http.post`/`post_json` | `Ok` | không |
| PUT/PATCH/DELETE | `http.put`/`patch`/`delete` | `Ok` | không |
| Chỉ header | `http.head`/`head_timeout` | `Ok` | không |
| Nhận một yêu cầu | `http.serve_once` | — | — |
| Nhận yêu cầu liên tục | `http.serve` | — | — |
| Dựng đáp cho handler | `http.resp(status, headers, body)` | — | — |
| Dựng đáp nhị phân | `http.resp_bytes(status, headers, body: bytes)` | — | — |

Mọi hàm nhận URL `str` và trả `Result[_, Error]`; timeout tính bằng **ms** (mặc định 5000).

## 2. `get`: thân khi 2xx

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

## 3. `get_resp`: status, header, body — không theo redirect

`HttpResp` là bản ghi `{status: int, headers: map[str, str], body: str}`. Tên header đã hạ
chữ thường; body là UTF-8 (byte không hợp lệ được thay, không phải `bytes`).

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

## 4. `get_json` và timeout

`get_json(url)` = `get` + `json.decode` strict; body không phải JSON ⇒ `Err`. Có thể tự
`get` rồi `json.decode` khi cần xử lý body thô trước.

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

Bài phân trang (`next`/cursor, trần trang, lỗi giữa chừng):
[`huong-dan-phan-trang-api.md`](huong-dan-phan-trang-api.md).

## 5. Gửi dữ liệu: `post_json`, `request`

- `post_json(url, body)` gửi body JSON (chuỗi) và tự đặt `Content-Type: application/json`.
- `request(method, url, body, headers)` nhận method `str` (ASCII, tự upper) và
  `map[str, str]`; helper `post/put/patch` nhận body `str`.
- Header `host`/`content-length`/`connection`/`transfer-encoding` do client tự đặt, không ghi đè.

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

## 6. Timeout, lỗi và giới hạn

- `get`/`get_json` coi **mọi** status ngoài 2xx là `Err`; `get_resp`/`request` trả `Ok` kèm
  `status` để bạn tự quyết định.
- Lỗi mạng/timeout/JSON là `Err` dữ liệu; thiếu `cap[Net]` là trap `VS0604`; sai kiểu tham số
  là lỗi tĩnh `VS0501`/`VS0412`.
- `http://` **chỉ** tới loopback (`localhost`, `127.0.0.0/8`, `::1`); `https://` cần `cap[Net]`
  đúng host. URL chứa CR/LF bị từ chối.
- Giới hạn: body phản hồi 8 MiB, header 64 KiB; timeout là deadline chung của lời gọi.
- Trong frame `async`, `get`/`head`/`get_json` được hỗ trợ; `get_resp`/`request` và các hàm có
  thân chưa hỗ trợ (trả `Err`, không fallback blocking).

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

### 6.1 Thử lại (retry) và backoff cho GET

Chỉ thử lại khi **an toàn**: `GET`/`HEAD` là idempotent; thử lại lỗi mạng/timeout, `429`, và
`502`/`503`/`504`. **Không** thử lại `400`/`401`/`403`/`404`/`422` (lỗi phía gọi, gọi lại vô ích) và
không thử lại `POST`/`PATCH` khi chưa có khoá idempotency — có thể tạo bản ghi hai lần. Gặp
`Retry-After` (giây) ở `429`/`503` thì ưu tiên giá trị đó; ví dụ dưới dùng backoff
`[0, 200, 500, 1000, 2000]` ms.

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

Với server luôn `503` (hoặc cổng chưa mở), chương trình in `ERR hết 5 lần: HTTP 503` sau 5 lượt;
server trả `200` thì in `OK <body>`. Lưu ý:

- **`get_resp_timeout` trả `Ok` cho cả 4xx/5xx**, nên phải tự xét `status`; `get`/`get_timeout`
  thì coi mọi mã ngoài 2xx là `Err` và **không** cho biết mã.
- **Timeout là deadline của từng lượt**, không phải tổng; tổng xấu nhất ≈ `số lượt × timeout +
  backoff`. Đặt trần riêng nếu API chậm.
- **Frame async**: `get_resp`/`request` chưa hỗ trợ (trả `Err`), nên retry kiểu này chỉ dùng ngoài
  async hoặc dùng `get_timeout`; đừng `sleep_ms` để chờ trong worker (nó trả `Err`).
- **Không retry mù** khi handler có side effect (thanh toán, gửi mail); idempotency key ở header
  `Idempotency-Key` phải do phía server hỗ trợ, không tự suy ra từ URL. Mẫu đầy đủ:
  [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md).

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Thân text khi 2xx | `http.get` |
| Status/header/body mọi mã | `http.get_resp` |
| JSON đã decode | `http.get_json` |
| Method/body/header tuỳ ý | `http.request` |
| Chỉ kiểm tra tồn tại/header | `http.head` |
| Server webhook/healthcheck | `http.serve` / `serve_once` + `http.resp` / `http.json` |

Bẫy thường gặp:

- **404 không phải lỗi mạng**: `get` trả `Err`, `get_resp` trả `Ok(status: 404)`.
- **Redirect**: chỉ `get`/`get_json` tự theo (GET, tối đa 5); `get_resp`/`request` trả nguyên 3xx.
- **Header key hạ chữ thường**: dùng `r["headers"]["content-type"]`; map thiếu khoá thì **trap**
  khi `[]`, nên dùng `?? "?"` hoặc `map.get`.
- **Body là `str` lossy**, không có API bytes; dữ liệu nhị phân cần `base64`/`bytes` riêng.
- **`http://` chỉ loopback**; muốn gọi host khác phải `https://` + `cap[Net]`.
- **Quên mock server**: ví dụ trong trang cần `python3 web/server/static/content/examples/http-mock.py`; doc-smoke chỉ
  `vis check` nên không tự chạy mạng.
- **Timeout tính bằng ms**, không phải giây; mặc định 5000 ms.

## 8. Server: `http.serve` / `http.serve_once`

Từ `VD-766` (ADR-018), `std.http` có server HTTP/1.1; từ 0.8 (ST-972/ADR-034) hỗ trợ **keep-alive** nhiều yêu cầu tuần tự trên một kết nối, **chunked** request đứng một mình và **pipelining có trần**; vẫn không TLS. Nhiều kết nối bằng event loop một luồng (ST-842/ADR-020: client chậm gửi header không chặn client khác; handler vẫn chạy tuần tự). Cần `cap[Net]` như `net.listen`;
WASI/không host ⇒ trap `VS0604`; lỗi bind ⇒ `Err` dữ liệu.

| Hàm | Việc |
|---|---|
| `http.serve(addr, xu_ly)` | `net.listen(addr)` rồi vòng lặp vô hạn; mỗi kết nối một yêu cầu |
| `http.serve_once(addr, xu_ly)` | như `serve` nhưng đúng một kết nối rồi `Ok(())` (test/E2E) |
| `http.resp(status, headers, body)` | dựng `HttpResp` — map literal trộn `int`/map/str không viết trực tiếp được |
| `http.resp_bytes(status, headers, body)` | như `resp` nhưng thân `bytes` ghi trực tiếp (ảnh/font/wasm; ST-842) |
| `http.json(status, value)` | như `resp` nhưng `body = json.encode` compact + `Content-Type: application/json` |

Handler nhận map `{method, path, query, headers, body}`: `path` đã tách query + percent-decode,
`query`/`headers` là `map[str, str]` (header khoá **chữ thường**, trùng thì nối `", "`), `body`
UTF-8 lossy. Handler trả `HttpResp` (`http.resp`/`http.resp_bytes`/`http.json`); status ngoài `100..=599` ⇒ 500.
`http.resp_bytes` (ST-842) nhận `bytes` (từ `fs.read_bytes` + `bytes.from_list`) và ghi nguyên byte, không base64; header `X-Vis-Body-Encoding: base64` chỉ còn là legacy cho `http.resp` cũ.
`http.json(status, value)` (`VD-779`) mã hoá **compact**, tự đặt `Content-Type: application/json`;
muốn nhiều trường khác kiểu (`bool` + `int`), dựng bản ghi `type KQ derives Json` rồi truyền vào —
map literal của ViScript phải đồng nhất kiểu.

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

Chạy rồi `curl -i http://127.0.0.1:8080/health`. Ví dụ đầy đủ:
[`../web/server/static/content/examples/http-server.vis`](../web/server/static/content/examples/http-server.vis); API CRUD + SQLite:
[`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md).

Trần fail-closed (ADR-018 §3): header + dòng yêu cầu **64 KiB** (431), body **8 MiB** (413),
`Content-Length` + `Transfer-Encoding` cùng lúc ⇒ 400, `Transfer-Encoding: chunked` đứng một mình được giải mã
(các TE khác ⇒ 501), mỗi lần đọc chờ **5 000 ms** (408 chống Slowloris), idle keep-alive **20 s**, tối đa **100** header
và **1000** yêu cầu/kết nối. Handler trap ⇒ log stderr + đáp 500 rồi **tiếp tục**
(riêng `serve_once` kết thúc sau kết nối đó và luôn ép `Connection: close`). `Content-Length`/`Transfer-Encoding` do handler đặt bị
bỏ; runtime tự tính từ `body` (chống response splitting).

### 8.1 Tự dựng bằng `std.net` (khi cần kiểm soát khác)

Vẫn dùng được `net.listen/accept/read/write`; ví dụ
[`../web/server/static/content/examples/http-server-thu-cong.vis`](../web/server/static/content/examples/http-server-thu-cong.vis). Khi tự dựng, **bạn** phải
tự chặn trần header/body, timeout đọc và một yêu cầu mỗi kết nối; đừng mở Internet công khai
(chưa TLS).

### 8.2 Triển khai webhook trên máy chủ

`http.serve` bind được `127.0.0.1:8080`, `0.0.0.0:8080`, `[::]:8080` hoặc IP LAN (VD-867). Nó vẫn
không TLS, không chống DDoS và xử lý tuần tự, nên production nên đặt sau reverse proxy TLS/giới hạn
truy cập; chỉ mở thẳng ra Internet khi đã chấp nhận rủi ro. Bài đầu-cuối (webhook JSON + `time.parse_with` + sinh docs): [`huong-dan-webhook.md`](huong-dan-webhook.md). Đặt reverse proxy làm TLS/giới hạn phía trước, systemd giữ tiến trình sống. Router nhiều tuyến + middleware:
[`huong-dan-http-router.md`](huong-dan-http-router.md). Cache ETag/304:
[`huong-dan-http-cache.md`](huong-dan-http-cache.md). Ví dụ ngắn:
[`../web/server/static/content/examples/webhook-don-gian.vis`](../web/server/static/content/examples/webhook-don-gian.vis).

Caddy (tự động chứng chỉ):

```text
example.com {
    reverse_proxy 127.0.0.1:8080
    request_body {
        max_size 8MB
    }
}
```

nginx:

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
        proxy_read_timeout 10s;        # handler đồng bộ, đừng treo lâu
        proxy_http_version 1.1;
        proxy_set_header Connection close;
    }
}
```

systemd (user riêng, hệ tệp chỉ đọc, chỉ mở đúng thư mục ghi):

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

Vận hành:

- **Log**: handler trap in một dòng ra stderr → `journalctl -u viscript-webhook -f`.
- **Dừng**: `systemctl stop` gửi SIGTERM; `serve` chưa có shutdown mềm — request đang đọc bị cắt và
  proxy trả 502, nên stop lúc rảnh hoặc sau healthcheck.
- **Giới hạn đồng thời**: event loop phục vụ nhiều kết nối, nhưng handler thực thi tuần tự; proxy nên đặt `proxy_read_timeout` ngắn và `limit_conn`/rate-limit. Body/header vượt trần đã bị 413/431 (proxy nên chặn sớm cùng ngưỡng).
- **Không** mở cổng ViScript trực tiếp ra Internet: không TLS và không có cơ chế chống slowloris phân tán đầy đủ (dù có timeout đọc từng giai đoạn và idle keep-alive).
- **Kiểm tra sức khoẻ**: `curl -fsS https://example.com/health` trong cron/uptime check.

### 8.3 Log và đo độ trễ: bọc handler

`http.serve` không tự log. Cách sạch nhất là **bọc handler**: một hàm nhận `HttpReq`, gọi handler
thật, đo thời gian rồi in **một dòng** ra stderr (stdout để dành cho dữ liệu). Vì `serve` tuần tự,
log ra theo đúng thứ tự request; dưới systemd/proxy chúng vào `journalctl`.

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

Chạy và `curl -sS http://127.0.0.1:18080/health`, stderr nhận:

```text
GET /health -> 200 0ms
```

Đổi `serve_once` thành `http.serve` cho server chạy dài; phần bọc giữ nguyên. Lưu ý:

- **Đo bằng `time.monotonic_ms`** (không phải đồng hồ treo tường) để miễn nhiễm chỉnh giờ NTP;
  đơn vị mili giây đủ cho ngưỡng cảnh báo `> 1000`.
- **`status` lấy từ map đáp** (`HttpResp` là map có `status`/`headers`/`body`); handler trap thì
  runtime đáp 500 **sau khi** wrapper của bạn đã thoát — muốn log cả trap, đặt `match`/`Err` bên
  trong handler thay vì bọc ngoài.
- **Đừng log body/header thô**: có thể chứa token, cookie, PII. Log `method`, `path`, `status`, `ms`
  là đủ cho hầu hết sự cố; cần tương quan thì thêm một id ngắn do proxy sinh.
- **Một dòng một request** giữ log dễ parse (`awk '{print $NF}'`); log nhiều dòng làm hỏng các bộ
  đếm đơn giản.
- **`io.eprintln` khoá ghi theo tiến trình**, nhưng `serve` vốn tuần tự nên không có chen dòng.

### 8.4 Trả HTML: thoát dữ liệu bằng `str.escape_html`

`http.resp` trả được HTML (`Content-Type: text/html; charset=utf-8`), nhưng mọi chuỗi do người
dùng gửi lên phải được **thoát** trước khi ghép vào thẻ, nếu không sẽ dính XSS.
`str.escape_html` thoát đúng 5 ký tự `& < > " '` — dùng được cho cả nội dung lẫn giá trị thuộc tính:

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

`curl -sS http://127.0.0.1:18081/` nhận
`<h1>Chào</h1><p>Chào &lt;script&gt;alert(1)&lt;/script&gt;</p>` — thẻ `script` thành chữ.

- Gọi **một lần trên văn bản gốc**: `escape_html("&amp;")` là `&amp;amp;` (hiển thị đúng chữ
  `&amp;`), nên đừng thoát lại HTML đã ghép.
- **Không** dùng cho JSON (`json.encode`), URL (`url.encode`) hay trong `<script>`/`<style>` —
  ngữ cảnh JS/CSS cần quy tắc riêng; hãy trả JSON rồi gán bằng `textContent`.
- Đây **không** phải sanitizer: muốn cho phép một số thẻ thì dùng bộ render Markdown/allow-list.
