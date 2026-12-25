<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Định tuyến HTTP nhiều tuyến và middleware

## Mục tiêu

Tài liệu này trình bày một cách tiếp cận tối thiểu để xây dựng bộ định tuyến (router) cho `http.serve(addr, xu_ly)` trong ViScript. Nội dung trọng tâm gồm: khớp cặp `method` + `path`, trích xuất tham số đường dẫn dạng `/users/:id`, trả về mã trạng thái `405` kèm tiêu đề `Allow` cho đường dẫn đã biết nhưng sai phương thức, trả về `404` với thân JSON nhất quán cho tuyến không tồn tại, và bọc middleware để đo thời gian xử lý/ghi nhật ký.

## Phạm vi

- Định tuyến được thực hiện thủ công trong mã nguồn, không phụ thuộc framework ngoài thư viện chuẩn.
- Hàm xử lý (handler) được thực thi tuần tự. Máy chủ hỗ trợ nhiều kết nối đồng thời bằng vòng lặp sự kiện hợp tác (event loop hợp tác), có hỗ trợ keep-alive/chunked theo HTTP/1.1.
- Tài liệu minh họa mẫu triển khai ở mức ứng dụng; không bao phủ cân bằng tải, xác thực, hay kết thúc TLS.

## Điều kiện tiên quyết

- ViScript `v0.36.0`.
- Các module thư viện chuẩn: `std/http`, `std/map`, `std/str`, `std/list`, `std/time` (và `std/json`, `std/io` trong các ví dụ tương ứng).

## Thiết kế định tuyến/quy trình

### 1. Chuẩn hóa đường dẫn và khớp mẫu tham số

Trường `path` trong `HttpReq` đã được tách phần truy vấn (query) và đã được percent-decode. Do đó, bộ định tuyến chỉ cần tách đường dẫn theo dấu `/`, bỏ các dấu `/` thừa ở hai đầu, rồi so khớp theo từng đoạn.

Quy ước khớp mẫu:

- Một đoạn tĩnh (ví dụ `users`) chỉ khớp khi hai chuỗi bằng nhau.
- Một đoạn mẫu có dạng `:ten` (ví dụ `:id`) khớp **một** đoạn bất kỳ và ghi nhận giá trị vào map tham số.
- Nếu số đoạn khác nhau, hoặc một đoạn tĩnh không trùng, kết quả khớp là `None`.

Cách thiết kế này cho độ phức tạp tuyến tính theo số đoạn của đường dẫn, phù hợp với router tối thiểu.

### 2. Quy ước phản hồi trạng thái

Để tránh làm lộ bảng tuyến, cần phân biệt rõ hai tình huống:

- **Đường dẫn đã biết nhưng phương thức không hợp lệ**: trả `405 Method Not Allowed` và kèm tiêu đề `Allow` liệt kê các phương thức hợp lệ của đường dẫn đó (ví dụ `GET` hoặc `GET, POST`).
- **Đường dẫn không khớp bất kỳ tuyến nào**: trả `404 Not Found` với thân JSON có cấu trúc nhất quán.

`HttpResp` là map có dạng `{status, headers, body}`. Hàm `http.json` mã hóa giá trị theo JSON compact và tự đặt `Content-Type` phù hợp. Khuyến nghị trả về record có `derives Json` thay vì ghép chuỗi thủ công, nhằm đảm bảo thân phản hồi luôn là JSON hợp lệ và giảm rủi ro lỗi thoát ký tự.

### 3. Middleware bao bọc

Middleware được thiết kế như một hàm bọc handler gốc: nhận yêu cầu, ghi nhận mốc thời gian, gọi handler gốc, tính thời lượng, ghi nhật ký, rồi trả lại phản hồi nguyên vẹn.

Vì `http.serve` thực thi handler tuần tự, thứ tự nhật ký tương ứng trực tiếp với thứ tự xử lý yêu cầu. Nhật ký chỉ nên ghi các trường tối thiểu như `method`, `path`, `status`, `ms`; không ghi body hoặc header thô để hạn chế rò rỉ dữ liệu nhạy cảm.

### 4. Thứ tự đánh giá tuyến

Với mẫu `/users` (một đoạn) và `/users/:id` (hai đoạn), số đoạn khác nhau nên thứ tự đánh giá không bắt buộc. Tuy nhiên, nên đặt tuyến tĩnh trước tuyến có tham số để mã nguồn dễ đọc và dễ kiểm chứng.

## Triển khai

### 1. Hàm tách đoạn và khớp mẫu

Ví dụ dưới đây triển khai hàm `tach` để chuẩn hóa đường dẫn và hàm `khop` để so khớp mẫu `:ten`:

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

Lưu ý: `str.slice(x, 1, x.len())` cắt theo **byte**. Tên tham số trong mẫu nên dùng ASCII, do đó thao tác này an toàn; giá trị tham số được lấy nguyên đoạn (không cắt thêm) nên không làm hỏng ký tự tiếng Việt hoặc emoji.

### 2. Bộ xử lý và bảng tuyến tối thiểu

Ví dụ sau xây dựng một handler định tuyến cho `/health` và `/users/:id`, đồng thời thể hiện quy ước `405`/`404`:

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

Ghi chú triển khai:

- Nhánh `405` chỉ áp dụng cho đường dẫn **đã biết**; đường dẫn lạ vẫn trả `404` để không làm lộ bảng tuyến.
- Tiêu đề `Allow` phải liệt kê phương thức hợp lệ của đường dẫn đó.
- Khi cần xử lý đúng **một** yêu cầu trong kiểm thử, có thể thay `http.serve` bằng `http.serve_once`.

### 3. Middleware ghi nhật ký và đo thời gian

Ví dụ sau bọc handler gốc bằng middleware đo thời gian bằng `time.monotonic_ms()` và ghi log ra stderr:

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

`io.eprintln` trả về `Result`; khi được gọi ở vị trí câu lệnh, giá trị trả về có thể bị bỏ qua (không bắt buộc `match`). Nếu cần dừng xử lý khi ghi log thất bại, có thể bọc bằng `match` và trả về phản hồi `500`. Khi chạy `serve_once` rồi gửi `curl /health`, stderr kỳ vọng có dạng `GET /health -> 200 0ms`; đổi `serve_once` thành `serve` cho kịch bản máy chủ chạy dài.

### 4. Bổ sung tuyến `POST /users` có thân yêu cầu

Ví dụ sau minh họa tuyến `POST /users` có kiểm tra JSON và kiểm tra trường `ten`:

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

Có thể đổi `serve_once` thành `serve` khi cần thử nhiều yêu cầu. Trong một bộ định tuyến kết hợp với mẫu `/users/:id` ở mục 2, nhánh này nên đặt **trước** `match khop(...)`: dù `/users` (một đoạn) không khớp `/users/:id` (hai đoạn) nên thứ tự không bắt buộc, việc đặt tuyến tĩnh trước vẫn giúp mã dễ đọc.

## Kiểm thử/kiểm chứng

### 1. Chạy thử thủ công

Ví dụ chạy máy chủ ở nền và kiểm tra bằng `curl`:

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

Kết quả kỳ vọng:

- `GET /health` → `{"ok":true,"id":""}`
- `GET /users/42` → `{"ok":true,"id":"42"}`
- `POST /users/42` → `405` và có tiêu đề `Allow: GET`
- `GET /khong-co` → `{"error":"không thấy tuyến","field":""}` với mã `404`

Nhật ký stderr chỉ xuất hiện khi handler được bọc middleware như ở mục 3.

### 2. Bài tập mở rộng

1. Thêm `DELETE /users/:id` trả `204` (thân rỗng) và trả `405` cho `PUT`.
2. Thêm tham số truy vấn `?limit=` (dùng `url.parse_query`) và trả `400` khi giá trị không phải số.
3. Gom bảng tuyến thành `list[Tuyen]` (`method`, `mau`) và duyệt bằng một vòng khớp; đánh giá mức độ dễ đọc so với cách viết trực tiếp.
4. Thêm tiêu đề `x-request-id` (nếu client gửi thì giữ nguyên, nếu không thì sinh bằng `rand.uuid`) vào nhật ký.

## Giới hạn và lưu ý an toàn

- **Dấu `/` ở cuối đường dẫn**: `trim_*_matches` loại bỏ mọi dấu `/` ở hai đầu, nên `/health/` sẽ khớp `/health`. Nếu cần phân biệt, không nên dùng cách cắt này mà cần quy ước rõ ràng và tự kiểm soát.
- **`path` đã được percent-decode**: không giải mã lần thứ hai, vì chuỗi như `%2520` có thể bị diễn giải sai.
- **Tham số chứa dấu `/`**: mẫu `:id` chỉ khớp một đoạn; nếu định danh có dấu `/`, cần mã hóa (`%2F`) hoặc chuyển sang tham số truy vấn.
- **Tránh dùng regex cho mỗi yêu cầu khi không cần thiết**: router thủ công theo đoạn có chi phí tỉ lệ với số đoạn; chỉ cân nhắc regex khi mẫu thực sự phức tạp.
- **Chuẩn hóa phương thức**: nên so sánh với chuỗi chữ hoa (`GET`/`POST`); runtime đã chuẩn hóa method ASCII.
- **Phản hồi `405` thiếu `Allow`**: làm client không biết phương thức hợp lệ; luôn kèm danh sách phương thức.
- **Lộ bảng tuyến**: trả `404` cho đường dẫn lạ; chỉ trả `405` + `Allow` cho đường dẫn đã biết.
- **Thân yêu cầu quá lớn**: runtime chặn ở ngưỡng 8 MiB (`413`); không nên tự đọc thêm bản sao dữ liệu.
- **Mô hình đồng thời của handler**: `http.serve` phục vụ nhiều kết nối bằng event loop hợp tác và hỗ trợ keep-alive/chunked (HTTP/1.1), nhưng handler vẫn được thực thi tuần tự; không có TLS tích hợp. Với triển khai công khai, nên đặt reverse proxy (Caddy/nginx) để kết thúc TLS và thực hiện healthcheck như [`xu-ly-http.md`](xu-ly-http.md) §8.2.
- **Nhật ký chứa dữ liệu cá nhân (PII)**: chỉ ghi `method/path/status/ms`; phần query có thể chứa token, nên cắt bỏ hoặc không ghi.

## Tài liệu liên quan

- [`xu-ly-http.md`](xu-ly-http.md) §8
- [`huong-dan-api-validate.md`](huong-dan-api-validate.md)
- [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md)
