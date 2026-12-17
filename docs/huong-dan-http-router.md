<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: HTTP server nhiều tuyến và middleware

## Mục tiêu

Tài liệu này mô tả cách xây dựng router tối thiểu cho `http.serve(addr, xu_ly)`: khớp `method` + `path`, trích tham số đường dẫn `/users/:id`, trả `405` kèm `Allow`, trả `404` JSON nhất quán, và bọc middleware đo thời gian/ghi log.

## Phạm vi

- Định tuyến thủ công trong mã nguồn (không dùng framework ngoài stdlib).
- Handler thực thi tuần tự; server hỗ trợ nhiều kết nối bằng event loop hợp tác (HTTP/1.1).

## Điều kiện tiên quyết

- ViScript `v0.8.0`, các module `std/http`, `std/map`, `std/str`, `std/list`, `std/time`.

## Tài liệu liên quan

[`xu-ly-http.md`](xu-ly-http.md) §8, [`huong-dan-api-validate.md`](huong-dan-api-validate.md), [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md).

## 1. Tách path và khớp mẫu `:id`

`path` trong `HttpReq` đã tách query và **percent-decode**. Tách theo `/`, bỏ `/` thừa ở hai đầu;
mẫu `:ten` khớp **một** đoạn bất kỳ và trả tham số trong map.

```python
use std/map
use std/str

fn tach(p: str) -> list[str]:
    let s = str.trim_start_matches(str.trim_end_matches(p, "/"), "/")
    if s == "":
        return []
    str.split(s, "/")

# Khớp `mau` với `path`; `None` nếu số đoạn khác hoặc đoạn tĩnh khác.
fn khop(mau: str, path: str) -> map[str, str]?:
    let a = tach(mau)
    let b = tach(path)
    if a.len() != b.len():
        return None
    var ps = {}
    var i = 0
    while i < a.len():
        let x = a[i]
        if str.starts_with(x, ":") and x.len() > 1:
            ps = map.insert(ps, str.slice(x, 1, x.len()), b[i])
        else:
            if x != b[i]:
                return None
        i = i + 1
    Some(ps)
```

`str.slice(x, 1, x.len())` cắt theo **byte**; tên tham số trong mẫu là ASCII nên an toàn, còn giá
trị lấy nguyên đoạn (không cắt) nên tiếng Việt/emoji không bị vỡ.

## 2. Handler và bảng tuyến

`HttpResp` là map `{status, headers, body}`; `http.json` mã hoá compact + đặt `Content-Type`.
Handler viết dạng lambda trong `main` để suy kiểu `HttpReq`/`HttpResp` tự động.

```python
use std/http
use std/json
use std/map
use std/str

type Loi derives Json:
    error: str
    field: str

type TraLoi derives Json:
    ok: bool
    id: str

fn tach(p: str) -> list[str]:
    let s = str.trim_start_matches(str.trim_end_matches(p, "/"), "/")
    if s == "":
        return []
    str.split(s, "/")

fn khop(mau: str, path: str) -> map[str, str]?:
    let a = tach(mau)
    let b = tach(path)
    if a.len() != b.len():
        return None
    var ps = {}
    var i = 0
    while i < a.len():
        let x = a[i]
        if str.starts_with(x, ":") and x.len() > 1:
            ps = map.insert(ps, str.slice(x, 1, x.len()), b[i])
        else:
            if x != b[i]:
                return None
        i = i + 1
    Some(ps)

fn main():
    let xu_ly = fn(req):
        let m = map.get_or(req, "method", "GET")
        let p = map.get_or(req, "path", "/")
        if p == "/health":
            if m != "GET":
                return http.resp(405, {"Allow": "GET"}, "method không hỗ trợ")
            return http.json(200, TraLoi(ok: true, id: ""))
        match khop("/users/:id", p):
            Some(ps):
                if m != "GET":
                    return http.resp(405, {"Allow": "GET"}, "method không hỗ trợ")
                let id = map.get_or(ps, "id", "")
                http.json(200, TraLoi(ok: true, id: id))
            None:
                http.json(404, Loi(error: "không thấy tuyến", field: ""))
    match http.serve("127.0.0.1:18090", xu_ly):
        Ok(_): print("kết thúc")
        Err(e): print("server: " + e.message)
```

Muốn chạy đúng **một** request khi test: đổi `http.serve` thành `http.serve_once`.

- Nhánh **405** chỉ dành cho path **đã biết**; path lạ vẫn 404 để không lộ bảng tuyến.
- `Allow` liệt kê method hợp lệ của path đó (`GET`, hoặc `GET, POST`).
- Trả record `derives Json` thay vì ghép chuỗi: body luôn đúng JSON, tránh lỗi thoát ký tự.

## 3. Middleware: một dòng log, một số đo

Bọc handler gốc; `http.serve` tuần tự nên log ra đúng thứ tự request. Không log body/header thô.

```python
use std/http
use std/io
use std/map
use std/time

fn main():
    let goc = fn(req): http.json(200, {"ok": true})
    let boc = fn(req):
        let t0 = time.monotonic_ms()
        let dap = goc(req)
        let ms = time.monotonic_ms() - t0
        let m = map.get_or(req, "method", "?")
        let p = map.get_or(req, "path", "/")
        let st = map.get_or(dap, "status", 0)
        io.eprintln("{m} {p} -> {st} {ms}ms")
        dap
    match http.serve_once("127.0.0.1:18090", boc):
        Ok(_): print("xong")
        Err(e): print("server: " + e.message)
```

`io.eprintln` trả `Result`; gọi ở **vị trí câu lệnh** thì giá trị bị bỏ (không cần `match`). Muốn
dừng khi log lỗi thì bọc `match` và trả 500. Chạy `serve_once` rồi `curl /health` ⇒ stderr
`GET /health -> 200 0ms`; đổi `serve_once` thành `serve` cho server dài.

## 4. Chạy thử

```bash
vis run --no-strict-caps main.vis > /tmp/router.log 2>&1 &
SRV=$!
sleep 1
curl -sS -w '\n' http://127.0.0.1:18090/health
curl -sS -w '\n' http://127.0.0.1:18090/users/42
curl -sS -w '\n' -X POST http://127.0.0.1:18090/users/42
curl -sS -w '\n' http://127.0.0.1:18090/khong-co
kill $SRV
```

Kỳ vọng: `{"ok":true,"id":""}`; `{"ok":true,"id":"42"}`; `405` + `Allow: GET`;
`{"error":"không thấy tuyến","field":""}` với `404`. Log stderr chỉ có khi bọc middleware §3.

## 5. Thêm tuyến `POST /users` có body

```python
use std/http
use std/json
use std/map
use std/str

type Loi derives Json:
    error: str
    field: str

type TraLoi derives Json:
    ok: bool
    id: str

fn main():
    let xu_ly = fn(req):
        let m = map.get_or(req, "method", "GET")
        let p = map.get_or(req, "path", "/")
        if p == "/users":
            if m == "POST":
                let body = map.get_or(req, "body", "")
                let j = match json.decode(body):
                    Ok(v): v
                    Err(_): return http.json(400, Loi(error: "body phải là JSON", field: ""))
                let ten = json.get_path_str(j, "ten") ?? ""
                if str.trim(ten) == "":
                    return http.json(422, Loi(error: "ten không được rỗng", field: "ten"))
                return http.json(201, TraLoi(ok: true, id: str.trim(ten)))
            return http.resp(405, {"Allow": "POST"}, "method không hỗ trợ")
        http.json(404, Loi(error: "không thấy tuyến", field: ""))
    match http.serve_once("127.0.0.1:18090", xu_ly):
        Ok(_): print("xong")
        Err(e): print("server: " + e.message)
```

Đổi `serve_once` thành `serve` khi muốn thử nhiều request. Đặt nhánh này **trước** `match khop(...)` trong §2: `/users` (một đoạn) không khớp
`/users/:id` (hai đoạn) nên thứ tự không bắt buộc, nhưng đặt tuyến tĩnh trước giúp dễ đọc.

## 6. Bẫy

- **Dấu `/` cuối**: `trim_*_matches` bỏ mọi `/` ở hai đầu nên `/health/` khớp `/health`; nếu muốn
  phân biệt, bỏ trim và tự quyết định. Ghi rõ quy ước trong README API.
- **`path` đã percent-decode**: đừng decode lần nữa (`%2520` sẽ thành space sai).
- **Tham số chứa `/`**: `:id` chỉ khớp một đoạn; id có `/` phải encode (`%2F`) hoặc dùng query.
- **Không dùng regex cho mỗi request**: router thủ công ở đây O(số đoạn); regex chỉ khi mẫu phức tạp.
- **Method hoa/thường**: so với chuỗi hoa (`GET`/`POST`); runtime chuẩn hoá method ASCII.
- **405 thiếu `Allow`**: client không biết cách sửa; luôn kèm danh sách method.
- **Lộ bảng tuyến**: 404 cho path lạ, 405 chỉ cho path đã biết; đừng trả 405 + `Allow` cho mọi path.
- **Body quá lớn**: runtime chặn 8 MiB (`413`); đừng đọc thêm bản sao.
- **Mô hình đồng thời của handler**: `http.serve` phục vụ nhiều kết nối bằng event loop hợp tác và hỗ trợ keep-alive/chunked (HTTP/1.1), nhưng handler vẫn được thực thi tuần tự; không có TLS tích hợp. Với triển khai công khai, nên đặt reverse proxy (Caddy/nginx) để kết thúc TLS và healthcheck như [`xu-ly-http.md`](xu-ly-http.md) §8.2.
- **Log chứa PII**: chỉ log method/path/status/ms; query có thể chứa token — cắt hoặc bỏ.

## 7. Bài tập

1. Thêm `DELETE /users/:id` trả `204` (body rỗng) và `405` cho `PUT`.
2. Thêm query `?limit=` (`url.parse_query`) và trả `400` khi không phải số.
3. Gom bảng tuyến thành `list[Tuyen]` (`method`, `mau`) và một vòng khớp; đo xem dễ đọc hơn không.
4. Thêm header `x-request-id` (nếu client gửi thì giữ, không thì sinh `rand.uuid`) vào log.
