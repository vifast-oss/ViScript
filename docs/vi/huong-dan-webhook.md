<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Xây dựng webhook nhận JSON và kiểm tra dấu thời gian

## Mục tiêu

Tài liệu này trình bày cách xây dựng một dịch vụ webhook tối thiểu nhưng đầy đủ về mặt kỹ thuật trên ViScript `v0.20.0`. Dịch vụ cung cấp hai tuyến xử lý: `GET /health` để kiểm tra tình trạng hoạt động, và `POST /hook` để nhận thân yêu cầu JSON có trường `ts` theo định dạng `YYYY-MM-DD HH:MM:SS` (UTC), sau đó trả về JSON chứa giá trị mili-giây tương ứng.

## Phạm vi

- Ví dụ sử dụng `http.serve_once` để phục vụ một kết nối rồi kết thúc tiến trình, phù hợp cho mục đích thử nghiệm cục bộ. Khi cần phục vụ liên tục, có thể thay bằng `http.serve`.
- Dữ liệu đầu vào được kiểm tra ở mức cú pháp JSON, kiểu dữ liệu và định dạng thời gian. Các cơ chế xác thực chữ ký HMAC và đảm bảo tính lũy đẳng (idempotency) không nằm trong phạm vi triển khai trực tiếp của tài liệu này; xem các hướng dẫn liên quan.
- Môi trường mục tiêu: ViScript `v0.20.0` với các mô-đun `std/http`, `std/json`, `std/time`, `std/str`, `std/map`.
- Tài liệu không mô tả TLS, cân bằng tải, hay xử lý đồng thời; các vấn đề này thuộc lớp triển khai hạ tầng phía trước.

## Điều kiện tiên quyết

- Đã cài đặt `vis`/`visup` (xem [getting-started](guide/getting-started.md)).
- Có công cụ `curl` để gửi yêu cầu thử nghiệm.
- Có quyền chạy tiến trình lắng nghe trên cổng cục bộ (ví dụ `127.0.0.1:8080`).

## Thiết kế endpoint/quy trình xử lý

### Thiết kế endpoint

| Phương thức | Đường dẫn | Điều kiện đầu vào | Phản hồi |
|---|---|---|---|
| `GET` | `/health` | Không yêu cầu thân | `200` với JSON `{"ok":true}` |
| `POST` | `/hook` | Thân là JSON có trường `ts` dạng `YYYY-MM-DD HH:MM:SS` (UTC) | `200` với JSON `{"ok":true,"ms":...}` khi hợp lệ |
| `POST` | `/hook` | Thiếu `ts`, sai kiểu, sai định dạng thời gian, hoặc thân không phải JSON | `400` với thông điệp lỗi tương ứng |
| (khác) | (khác) | Đường dẫn không được hỗ trợ | `404` với thông điệp `không thấy <path>` |

Quy ước phản hồi trong ví dụ này: yêu cầu hợp lệ trả `200`; lỗi dữ liệu đầu vào trả `400`; đường dẫn không tồn tại trả `404`. Ví dụ không triển khai xác thực, do đó không phát sinh phản hồi `401`; ví dụ cũng không phân nhánh theo phương thức HTTP ngoài logic tuyến đường, do đó không phát sinh phản hồi `405`.

### Quy trình xử lý

1. Máy chủ nhận một kết nối HTTP và dựng đối tượng yêu cầu `req` dưới dạng map có các khóa `method`, `path`, `query`, `headers`, `body`.
2. Bộ định tuyến đọc `path` từ `req` (mặc định `/` nếu thiếu).
3. Với `/health`, trả JSON xác nhận trạng thái.
4. Với `/hook`, hàm `tra_hook` giải mã JSON từ `body`:
   - nếu giải mã thất bại, trả `400` với thông điệp `body không phải JSON`;
   - nếu thiếu trường `ts` hoặc `ts` không phải chuỗi, trả `400` với thông điệp `thiếu ts`;
   - nếu `ts` không khớp định dạng `%Y-%m-%d %H:%M:%S`, trả `400` với thông điệp `ts sai định dạng`;
   - nếu hợp lệ, chuyển dấu thời gian bằng `time.parse_with` và trả `200` với JSON chứa `ok` và `ms`.
5. Với đường dẫn khác, trả `404`.

### Mã nguồn tham chiếu (`src/main.vis`)

```python
use std/http
use std/json
use std/map
use std/str
use std/time

type KQ derives Json:
    ok: bool
    ms: int

fn tra_hook(body: str) -> map[str, Error]:
    match json.decode(body):
        Ok(v):
            let ts = match json.get_path_str(v, "ts"):
                Some(s): s
                None: return http.resp(400, {}, "thiếu ts")
            match time.parse_with(ts, "%Y-%m-%d %H:%M:%S"):
                Ok(ms): http.json(200, KQ(ok: true, ms: ms))
                Err(_): http.resp(400, {}, "ts sai định dạng")
        Err(_): http.resp(400, {}, "body không phải JSON")

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "/")
        if p == "/health":
            http.json(200, {"ok": true})
        elif p == "/hook":
            tra_hook(map.get_or(req, "body", ""))
        else:
            http.resp(404, {}, "không thấy " + p)
    match http.serve_once("127.0.0.1:8080", xu_ly):
        Ok(_): print("xong")
        Err(e): print("lỗi: " + e.message)
```

### Ghi chú thiết kế

- **Hàm xử lý là biểu thức lambda** `fn(req):`; không cần khai báo kiểu người dùng cho yêu cầu. `req` là map `{method, path, query, headers, body}` do runtime dựng.
- **`tra_hook` trả `HttpResp`** (bản ghi phản hồi HTTP do `http.json`/`http.resp` dựng); cách viết `return http.resp(...)` ở nhánh lỗi giúp tránh lồng `match` sâu.
- **`time.parse_with`** là phép phân tích ngược của `time.format`: `%Y` gồm 4 chữ số, `%m/%d/%H/%M/%S` gồm 2 chữ số, `%f` gồm 3 chữ số; chuỗi đầu vào phải khớp toàn bộ mẫu và không mang thông tin múi giờ (được hiểu là UTC).
- **`http.json(status, value)`** mã hóa JSON dạng compact và tự đặt `Content-Type: application/json`; `KQ derives Json` cho phép trả về cấu trúc có cả `bool` và `int` (map literal phải đồng nhất kiểu). Không nên ghép chuỗi dữ liệu người dùng trực tiếp vào JSON; cần dùng bộ mã hóa.

## Triển khai

### 1. Khởi tạo dự án

```bash
vis new webhook --template http
cd webhook
vis check src/main.vis
vis test
```

Template `http` đã có sẵn `http.serve_once` và tuyến `/health`; hướng dẫn này thay bằng bộ định tuyến hai tuyến như ở trên.

### 2. Chạy cục bộ

```bash
vis run --no-strict-caps src/main.vis
```

Lưu ý về chế độ năng lực (capability): khi bật `--strict-caps`, cần khai báo `cap[Net]` (ví dụ `fn main(p: cap[Net]):`); nếu thiếu, trình biên dịch/bộ kiểm tra sẽ báo lỗi `VS0604`.

### 3. Gửi yêu cầu thử nghiệm

Từ một terminal khác:

```bash
curl -i http://127.0.0.1:8080/health
# HTTP/1.1 200 OK ... {"ok":true}

curl -i -X POST --data '{"ts":"2026-12-13 09:30:00"}' http://127.0.0.1:8080/hook
# HTTP/1.1 200 OK ... {"ok":true,"ms":1797154200000}

curl -i -X POST --data '{"ts":"13/12/2026"}' http://127.0.0.1:8080/hook
# HTTP/1.1 400 Bad Request ... ts sai định dạng

curl -i -X POST --data 'khong phai json' http://127.0.0.1:8080/hook
# HTTP/1.1 400 Bad Request ... body không phải JSON
```

`serve_once` chỉ phục vụ **một** kết nối rồi thoát. Để thử nhiều yêu cầu liên tiếp, đổi `serve_once` thành `serve` (dùng Ctrl-C để dừng). Ví dụ tham chiếu: [`../web/server/static/content/examples/webhook-don-gian.vis`](../../web/server/static/content/examples/webhook-don-gian.vis).

### 4. Sinh tài liệu dự án (tùy chọn)

```bash
vis doc .                                  # Markdown từ chú thích ##
vis doc . --format html --out site/        # bộ trang tĩnh: index.html + mỗi tệp
vis doc --std --format html --out api/     # tra cứu 502 hàm std/<module>
```

Có thể mở `site/index.html` hoặc `api/index.html` bằng trình duyệt; các trang được sinh tự chứa CSS, không cần kết nối mạng.

## Kiểm thử/kiểm chứng

### Kiểm thử đơn vị ở mức dự án

`vis test` chạy các kiểm thử trong `tests/**` (bao gồm `tests/smoke.vis`) và không khởi động máy chủ HTTP.

### Kiểm chứng tích hợp tối thiểu

Với webhook, nên bổ sung một bước trong CI khởi động tiến trình nền và kiểm tra phản hồi `/health`:

```bash
vis run --no-strict-caps src/main.vis &
PID=$!
sleep 0.5
curl -fsS http://127.0.0.1:8080/health > /dev/null
kill $PID
```

### Tiêu chí quan sát

- `/health` trả `200` và thân JSON hợp lệ.
- `/hook` với `ts` hợp lệ trả `200` và trường `ms` đúng ngữ nghĩa.
- `/hook` với JSON sai cú pháp hoặc `ts` sai định dạng trả `400`.
- Đường dẫn không hỗ trợ trả `404`.

## Triển khai vận hành

Không nên mở trực tiếp cổng ViScript ra Internet: dịch vụ mẫu không có TLS và xử lý tuần tự. Kiến trúc khuyến nghị là đặt Caddy/nginx phía trước để kết thúc TLS, sau đó `reverse_proxy` về `127.0.0.1:8080`.

Khi vận hành bằng systemd, cần cấu hình unit phù hợp, giới hạn kích thước thân yêu cầu ở lớp proxy, thu thập nhật ký và thiết lập healthcheck. Tham khảo chi tiết tại mục “Triển khai webhook trên máy chủ” trong [`xu-ly-http.md`](xu-ly-http.md).

Khi bật `--strict-caps`, cần khai báo `cap[Net]` cho điểm vào chương trình (ví dụ `fn main(p: cap[Net]):`); thiếu khai báo sẽ phát sinh lỗi `VS0604`.

## Giới hạn và lưu ý an toàn

### Giới hạn của runtime và giao thức

- `serve_once` phục vụ một kết nối rồi thoát; `serve` phục vụ liên tục cho đến khi bị dừng.
- Máy chủ mẫu xử lý tuần tự; không phù hợp để mở trực tiếp ra Internet khi chưa có lớp bảo vệ hạ tầng.
- Các ngưỡng/trần được runtime chặn sẵn: header 64 KiB ⇒ `431`, body 8 MiB ⇒ `413`, `Content-Length` và `Transfer-Encoding` cùng xuất hiện ⇒ `400`, `Transfer-Encoding: chunked` đứng một mình được hỗ trợ (Transfer-Encoding khác ⇒ `501`), quá thời gian đọc 5 giây ⇒ `408`, idle keep-alive 20 giây, tối đa 1000 yêu cầu/kết nối.

### Lưu ý về tính đúng đắn dữ liệu

- **Múi giờ**: `time.parse_with` không nhận múi giờ; chuỗi đầu vào được hiểu là UTC. Nếu dữ liệu nguồn là giờ địa phương (ví dụ giờ Việt Nam), cần quy đổi trước khi so sánh/lưu trữ.
- **Trường `ts` thiếu hoặc sai kiểu**: `json.get_path_str` trả `None` khi thiếu khóa hoặc sai kiểu; chương trình nên trả `400` có kiểm soát thay vì gây `panic`.
- **Ghép chuỗi JSON thủ công**: không nối dữ liệu người dùng vào chuỗi JSON vì ký tự `"` hoặc `\` có thể làm hỏng cấu trúc; dùng bộ mã hóa (`json.encode`/`http.json`).
- **Thân yêu cầu nhị phân**: `body` được xử lý theo UTF-8 lossy; nếu cần nhận dữ liệu nhị phân, nên mã hóa base64 trong JSON.

### Lưu ý vận hành

- **Handler gây trap** (ví dụ `assert`, chia cho 0): runtime trả `500` cho yêu cầu đó và tiếp tục phục vụ (đối với `serve`); khi chạy dưới systemd cần kiểm tra `journalctl`.
- **Bề mặt tấn công**: cần đặt giới hạn kích thước và tốc độ ở reverse proxy, ghi nhật ký có chọn lọc, và bổ sung xác thực (ví dụ HMAC) khi đưa webhook vào môi trường thực.

## Tài liệu liên quan

- [`xu-ly-http.md`](xu-ly-http.md) (máy chủ HTTP và các giới hạn/trần).
- [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) (mục “Định dạng/parse/biến đổi”, `time.parse_with`).
- [`xu-ly-du-an.md`](xu-ly-du-an.md) (khởi tạo dự án với `vis new`).
- [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md) (kiểm thử với `vis test`).
- [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md) (chống xử lý trùng khi có retry).
- [`huong-dan-webhook-hmac.md`](huong-dan-webhook-hmac.md) (xác thực chữ ký HMAC).
- [`../web/server/static/content/examples/webhook-don-gian.vis`](../../web/server/static/content/examples/webhook-don-gian.vis) (ví dụ webhook dùng `serve`).
