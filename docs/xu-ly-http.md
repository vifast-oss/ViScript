<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý HTTP thực hành

`std.http` là HTTP client đồng bộ: `get` lấy **thân** khi 2xx, `get_resp` trả `HttpResp`
cho **mọi** mã, `get_json` = `get` + `json.decode`. Trang này phân biệt ba nhóm hàm, cách gửi
dữ liệu, timeout và các bẫy về status/header/cap. Ví dụ dùng mock loopback
[`../vi-du/http-mock.py`](../vi-du/http-mock.py) (chạy `python3 vi-du/http-mock.py` trước).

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

Mọi hàm nhận URL `str` và trả `Result[_, Error]`; timeout tính bằng **ms** (mặc định 5000).

## 2. `get`: thân khi 2xx

```python
use std.http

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
use std.http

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
use std.http
use std.json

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

## 5. Gửi dữ liệu: `post_json`, `request`

- `post_json(url, body)` gửi body JSON (chuỗi) và tự đặt `Content-Type: application/json`.
- `request(method, url, body, headers)` nhận method `str` (ASCII, tự upper) và
  `map[str, str]`; helper `post/put/patch` nhận body `str`.
- Header `host`/`content-length`/`connection`/`transfer-encoding` do client tự đặt, không ghi đè.

```python
use std.http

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
use std.http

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

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Thân text khi 2xx | `http.get` |
| Status/header/body mọi mã | `http.get_resp` |
| JSON đã decode | `http.get_json` |
| Method/body/header tuỳ ý | `http.request` |
| Chỉ kiểm tra tồn tại/header | `http.head` |

Bẫy thường gặp:

- **404 không phải lỗi mạng**: `get` trả `Err`, `get_resp` trả `Ok(status: 404)`.
- **Redirect**: chỉ `get`/`get_json` tự theo (GET, tối đa 5); `get_resp`/`request` trả nguyên 3xx.
- **Header key hạ chữ thường**: dùng `r["headers"]["content-type"]`; map thiếu khoá thì **trap**
  khi `[]`, nên dùng `?? "?"` hoặc `map.get`.
- **Body là `str` lossy**, không có API bytes; dữ liệu nhị phân cần `base64`/`bytes` riêng.
- **`http://` chỉ loopback**; muốn gọi host khác phải `https://` + `cap[Net]`.
- **Quên mock server**: ví dụ trong trang cần `python3 vi-du/http-mock.py`; doc-smoke chỉ
  `vis check` nên không tự chạy mạng.
- **Timeout tính bằng ms**, không phải giây; mặc định 5000 ms.

## 8. Server hiện tại: tự dựng bằng `std.net`

`std.http` **chưa có** `http.serve`/`http.serve_once` — đề xuất
[`ADR-018`](adr/ADR-018-http-serve.md) đang chờ Agent 0 duyệt. Hôm nay muốn nhận **một** yêu cầu
(webhook, healthcheck, test E2E) thì dựng bằng `std.net`; ví dụ chạy được:
[`vi-du/http-server-thu-cong.vis`](../vi-du/http-server-thu-cong.vis).

```text
listen("127.0.0.1:0") → local_addr → (client connect) → accept_timeout
→ read tới khi thấy "\r\n\r\n" (giới hạn số vòng + timeout)
→ tách dòng đầu: METHOD target HTTP/1.1; target.split("?")[0] là path
→ write("HTTP/1.1 200 OK\r\nContent-Length: N\r\nConnection: close\r\n\r\n" + body)
→ close
```

Chạy: `./vis run --no-strict-caps vi-du/http-server-thu-cong.vis` (cần `cap[Net]`, chỉ loopback).

Tự dựng thì **bạn** phải tự chặn, đừng bỏ qua:

- **Trần header 64 KiB** và **trần body** (đọc `Content-Length`, từ chối số âm/quá lớn) — không có
  trần là bom bộ nhớ.
- **Timeout mỗi lần đọc** (ví dụ 2 000 ms) — không có là Slowloris giữ kết nối.
- **Chỉ một yêu cầu mỗi kết nối** (`Connection: close`) — không tự viết keep-alive nếu chưa xử lý
  pipelining.
- **Không dùng cho Internet công khai**: chưa có TLS, chưa lọc header độc hại, chưa giới hạn kết nối
  đồng thời. Sau khi ADR-018 được duyệt, thay bằng `http.serve_once`/`http.serve` để có các trần này
  sẵn.
