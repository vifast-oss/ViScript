<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: webhook nhận JSON và kiểm tra dấu thời gian

## Mục tiêu

Tài liệu này hướng dẫn xây dựng một webhook tối thiểu nhưng đầy đủ về mặt kỹ thuật: `GET /health` cho healthcheck, `POST /hook` nhận JSON có trường `ts` dạng `YYYY-MM-DD HH:MM:SS` (UTC), và trả JSON kèm giá trị mili-giây đã chuyển đổi.

## Phạm vi và giả định

- Ví dụ dùng `http.serve_once` để phục vụ một kết nối rồi thoát (phù hợp thử nghiệm); khi triển khai có thể chuyển sang `http.serve`.
- Dữ liệu đầu vào được kiểm tra ở mức cú pháp/kiểu và định dạng thời gian; xác thực chữ ký HMAC và idempotency được trình bày ở các hướng dẫn liên quan.
- Môi trường mục tiêu: ViScript `v0.8.0` (`std/http`, `std/json`, `std/time`, `std/str`, `std/map`).

## Điều kiện tiên quyết

- Đã cài `vis`/`visup` (xem [getting-started](getting-started.md)).
- Có công cụ `curl` để gửi yêu cầu thử nghiệm.

## Tài liệu liên quan

[`xu-ly-http.md`](xu-ly-http.md) §8 (server + giới hạn), [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) §2 (`time.parse_with`), [`xu-ly-du-an.md`](xu-ly-du-an.md) (`vis new`), [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md), [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md), [`huong-dan-webhook-hmac.md`](huong-dan-webhook-hmac.md).

Liên quan: [`xu-ly-http.md`](xu-ly-http.md) §8 (server + trần), [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md)
§2 (`time.parse_with`), [`xu-ly-du-an.md`](xu-ly-du-an.md) (`vis new`), [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md),
[`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md) (chống xử lý trùng khi retry),
[`huong-dan-webhook-hmac.md`](huong-dan-webhook-hmac.md) (xác thực chữ ký HMAC).

## 1. Tạo dự án

```bash
vis new webhook --template http
cd webhook
vis check src/main.vis
vis test
```

Template `http` (`VD-767`) đã có `http.serve_once` + `/health`; bài này thay bằng handler 2 tuyến.

## 2. `src/main.vis` hoàn chỉnh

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

Vì sao viết như vậy:

- **Handler là lambda** `fn(req):` — không cần khai kiểu `HttpReq` (ngôn ngữ chưa có tên kiểu đó cho
  người dùng); `req` là map `{method, path, query, headers, body}` do runtime dựng.
- **`tra_hook` trả `map[str, Error]`** — cùng biểu diễn với `HttpResp`; `return http.resp(...)` ở
  nhánh lỗi giúp hàm không phải lồng thêm `match`.
- **`time.parse_with`** là nghịch đảo của `time.format` (`VD-768`): `%Y` 4 chữ số, `%m/%d/%H/%M/%S`
  2, `%f` 3; chuỗi phải khớp hết, không có múi giờ (UTC).
- **`http.json(status, value)`** (`VD-779`) mã hoá JSON compact và tự đặt `Content-Type:
  application/json`; `KQ derives Json` cho phép một đáp trộn `bool` + `int` (map literal phải đồng
  nhất kiểu). Tuyệt đối không nối chuỗi dữ liệu người dùng vào JSON — dùng encoder.

## 3. Chạy thử

```bash
vis run --no-strict-caps src/main.vis
```

Terminal khác:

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

`serve_once` phục vụ **một** kết nối rồi thoát; muốn thử nhiều lần, đổi `serve_once` thành
`serve` (Ctrl-C để dừng) — xem [`../web/server/static/content/examples/webhook-don-gian.vis`](../web/server/static/content/examples/webhook-don-gian.vis).

## 4. Kiểm thử tự động

`vis test` chạy `tests/**` (gồm `tests/smoke.vis`, không khởi động server). Với webhook, thêm vào CI một bước
khởi động tiến trình nền + `curl --fail`:

```bash
vis run --no-strict-caps src/main.vis &
PID=$!
sleep 0.5
curl -fsS http://127.0.0.1:8080/health > /dev/null
kill $PID
```

Các trần đã được runtime chặn sẵn (không cần tự viết): header 64 KiB ⇒ 431, body 8 MiB ⇒ 413,
`Content-Length` + `Transfer-Encoding` cùng lúc ⇒ 400, `Transfer-Encoding: chunked` đứng một mình được
hỗ trợ (TE khác ⇒ 501), đọc quá 5 s ⇒ 408, idle keep-alive 20 s, tối đa 1000 yêu cầu/kết nối.

## 5. Sinh tài liệu cho dự án

```bash
vis doc .                                  # Markdown từ chú thích ##
vis doc . --format html --out site/        # bộ trang tĩnh: index.html + mỗi tệp
vis doc --std --format html --out api/     # tra cứu 461 hàm std.*
```

Mở `site/index.html` hoặc `api/index.html` bằng trình duyệt; cả hai tự chứa CSS, không cần mạng.

## 6. Triển khai

Đừng mở trực tiếp cổng ViScript ra Internet: không TLS và xử lý tuần tự. Đặt Caddy/nginx làm TLS
rồi `reverse_proxy` về `127.0.0.1:8080`; unit systemd mẫu, giới hạn body, log và healthcheck ở
[`xu-ly-http.md` §8.2](xu-ly-http.md#82-triển-khai-webhook-trên-máy-chủ).

Khi bật `--strict-caps`, nhớ khai `cap[Net]` (ví dụ `fn main(p: cap[Net]):`) — thiếu ⇒ `VS0604`.

## 7. Bẫy thường gặp

- **Quên UTC**: `time.parse_with` không có múi giờ; log giờ Việt Nam phải trừ `7 * 3_600_000` trước
  khi so sánh/lưu.
- **`json.get_path_str` trả `None`** khi thiếu khoá hoặc sai kiểu — đừng `panic`, trả 400 như trên.
- **Ghép chuỗi vào JSON**: dữ liệu người dùng có `"`/`\` sẽ làm hỏng JSON; dùng `json.encode`.
- **Handler trap** (assert, chia 0): runtime trả 500 cho request đó và **tiếp tục** (với `serve`);
  xem `journalctl` nếu chạy systemd.
- **Body nhị phân**: `body` là UTF-8 lossy; nhận file phải dùng base64 trong JSON.

## 8. Bài tập

1. Thêm `GET /version` trả `{"version": "0.1.0"}`.
2. Nhận thêm trường `level` (`info`/`warn`/`error`); thiếu/sai ⇒ 400 kèm thông điệp.
3. Đổi `serve_once` thành `serve`, gọi 3 request liên tiếp, xác nhận cả 3 đều đáp.
4. Sinh `site/` và `api/` rồi mở bằng trình duyệt; thử `--public-only`.
