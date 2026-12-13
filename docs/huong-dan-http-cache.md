<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: cache HTTP bằng ETag + 304

Trả `304 Not Modified` khi client đã có bản mới giúp tiết kiệm băng thông và thời gian parse. Bài
này dựng ETag **mạnh** từ nội dung bằng `crypto.sha256`, so `If-None-Match` (kể cả danh sách và
`*`), đặt `Cache-Control`, và chỉ rõ các bẫy. Liên quan:
[`xu-ly-http.md`](xu-ly-http.md) §8 (server), [`huong-dan-http-router.md`](huong-dan-http-router.md)
(nhiều tuyến), [`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md) (`crypto.sha256`).

## 1. ETag từ nội dung

ETag mạnh là chuỗi trong ngoặc kép; cùng nội dung ⇒ cùng ETag, khác nội dung ⇒ khác ETag. Dùng
SHA-256 hex của **đúng byte** sẽ gửi cho client, không phải của bản nháp trước khi format.

```python
use std.crypto

fn etag(body: str) -> str:
    "\"" + crypto.sha256(body) + "\""
```

- Không băm kèm thời gian/ngẫu nhiên: ETag phải **ổn định** giữa hai lần đọc cùng nội dung.
- ETag yếu (`W/"…"`) cho phép khác biệt không đáng kể (nén, định dạng); ví dụ này dùng ETag mạnh
  nên `W/"…"` **không** khớp — client nhận `200` và bản mới.

## 2. So `If-None-Match`

Header có thể là một tag, danh sách cách nhau dấu phẩy, hoặc `*` (khớp mọi bản hiện có). So **sau
khi trim** từng phần tử; so tuyệt đối, không phân biệt hoa/thường cho phần `W/`.

```python
use std.map
use std.str

fn khop(inm: str, tag: str) -> bool:
    if inm == "*":
        return true
    for p in str.split(inm, ","):
        if str.trim(p) == tag:
            return true
    false
```

## 3. Handler trả 200 hoặc 304

```python
use std.crypto
use std.http
use std.map
use std.str

fn etag(body: str) -> str:
    "\"" + crypto.sha256(body) + "\""

fn khop(inm: str, tag: str) -> bool:
    if inm == "*":
        return true
    for p in str.split(inm, ","):
        if str.trim(p) == tag:
            return true
    false

fn main():
    let xu_ly = fn(req):
        let hs = map.get_or(req, "headers", {})
        let inm = map.get_or(hs, str.lower("If-None-Match"), "")
        let duong = map.get_or(req, "path", "/")
        let body = "nội dung của " + duong
        let tag = etag(body)
        let hd = {"ETag": tag, "Cache-Control": "public, max-age=60"}
        if khop(inm, tag):
            http.resp(304, hd, "")
        else:
            http.resp(200, hd, body)
    match http.serve("127.0.0.1:18091", xu_ly):
        Ok(_): print("kết thúc")
        Err(e): print("server: " + e.message)
```

`304` **không có body**; vẫn gửi `ETag`/`Cache-Control` để client cập nhật metadata. Runtime tự
tính `Content-Length: 0`, handler không đặt tay.

## 4. Chạy thử

```bash
vis run --no-strict-caps main.vis > /tmp/cache.log 2>&1 &
SRV=$!
sleep 1
curl -sS -D - -o /dev/null http://127.0.0.1:18091/a | grep -i 'etag\|cache-control'
TAG=$(curl -sS -D - -o /dev/null http://127.0.0.1:18091/a | awk -F': ' 'tolower($1)=="etag"{print $2}' | tr -d '\r')
curl -sS -o /dev/null -w '%{http_code}\n' -H "If-None-Match: $TAG" http://127.0.0.1:18091/a   # 304
curl -sS -o /dev/null -w '%{http_code}\n' -H 'If-None-Match: *' http://127.0.0.1:18091/a       # 304
curl -sS -o /dev/null -w '%{http_code}\n' -H 'If-None-Match: "khac"' http://127.0.0.1:18091/a  # 200
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:18091/b                                # 200
kill $SRV
```

## 5. Cache-Control và Vary

- `public, max-age=60`: cache dùng chung được giữ 60 s; nội dung riêng tư dùng `private`.
- `no-cache`: vẫn lưu nhưng **phải** xác nhận lại bằng ETag (không phải "không lưu").
- `no-store`: không lưu (dữ liệu nhạy cảm); đừng trả ETag cho loại này.
- `Vary: Accept-Encoding`: nếu proxy nén theo `Accept-Encoding`, thêm `Vary` để cache không trộn
  bản nén/bản thường. `http.serve` không tự nén response, nhưng proxy phía trước có thể nén.
- `Vary: Authorization`/`Cookie`: nội dung phụ thuộc phiên thì cache riêng hoặc `private`.

## 6. Bẫy

- **Băm bản nháp, gửi bản đã sửa**: ETag phải tính trên **đúng** chuỗi trả về; format/escape sau
  khi băm làm client tưởng còn mới.
- **304 nhưng vẫn gửi body**: vi phạm giao thức; dùng `http.resp(304, hd, "")`.
- **304 thiếu ETag**: client không cập nhật được; luôn kèm ETag (và `Cache-Control`).
- **So `W/"…"` với ETag mạnh**: không khớp; muốn chấp nhận yếu phải bỏ tiền tố `W/` khi so và ghi
  rõ ngữ nghĩa.
- **Không trim danh sách**: `If-None-Match: "a", "b"` có khoảng trắng sau dấu phẩy; trim từng phần.
- **ETag không phải bảo mật**: nó lộ rằng nội dung không đổi, không che dữ liệu; đừng dùng làm token.
- **POST/PUT không cache theo ETag**: chỉ áp cho `GET`/`HEAD`; method khác trả như bình thường.
- **Đồng hồ/nội dung thay đổi liên tục**: ETag đổi mỗi request ⇒ cache vô dụng; chỉ dùng cho tài
  nguyên ổn định (tệp, cấu hình, trang tổng hợp theo ngày).
- **Nhiều tiến trình/instance**: cùng nội dung phải cho cùng ETag (hash nội dung đã đúng); đừng
  thêm PID/thời gian khởi động.

## 7. Bài tập

1. Thêm `Last-Modified` từ `fs.modified` và trả `304` khi `If-Modified-Since` mới hơn.
2. Chỉ trả ETag khi `method` là `GET`/`HEAD`; `HEAD` không body nhưng vẫn có header.
3. Đặt `Cache-Control: private, max-age=0, must-revalidate` cho trang có cookie phiên.
4. Đo: 100 request lặp lại với `If-None-Match` tiết kiệm bao nhiêu byte so với 200 (dùng `curl -w`).
